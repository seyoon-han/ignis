//! Import maps are resolved when the game is built. A map is a script written inside the page, which a sealed game does not run, so every
//! address a script imports is rewritten to the path of the file it means, by the browser's own rules
//! (<https://html.spec.whatwg.org/multipage/webappapis.html#import-maps>), and the map leaves the page.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    ExportAllDeclaration, ExportFromDeclaration, Expression, Function, ImportDeclaration, ImportExpression,
    StringLiteral,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
use oxc_syntax::scope::ScopeFlags;

/// Names of modules that the program itself has, such as `ignis:shop`. On a website an import map gives such a name to a file that stands
/// in for it; a finished game must get the module itself, so the name stays as it is written, and what the map says of it is dropped.
pub const OWN: &str = "ignis:";

/// Where an address leads, as the browser sees it from `base`: a path from the game's root (`/dir/file`) or a full address. `None` for a
/// bare name such as `three`.
pub fn resolve_url(spec: &str, base: &str) -> Option<String> {
    let scheme = spec.split_once(':').is_some_and(|(s, _)| {
        s.starts_with(|c: char| c.is_ascii_alphabetic())
            && s.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    if scheme {
        return Some(spec.into());
    }
    if spec.starts_with("//") {
        return Some(format!("https:{spec}"));
    }
    if !(spec.starts_with('/') || spec.starts_with("./") || spec.starts_with("../")) {
        return None;
    }
    let (origin, path) = match base.find("://") {
        Some(i) => base.split_at(base[i + 3..].find('/').map_or(base.len(), |s| i + 3 + s)),
        None => ("", base),
    };
    let (spec, tail) = spec.split_at(spec.find(['?', '#']).unwrap_or(spec.len()));
    let path = &path[..path.find(['?', '#']).unwrap_or(path.len())];
    let joined = if spec.starts_with('/') {
        spec.to_string()
    } else {
        format!("{}{spec}", &path[..path.rfind('/').map_or(0, |i| i + 1)])
    };
    let parts: Vec<&str> = joined.split('/').collect();
    let mut out: Vec<&str> = vec![""];
    for (i, part) in parts.iter().enumerate().skip(1) {
        let last = i + 1 == parts.len();
        match *part {
            "." | ".." => {
                if *part == ".." && out.len() > 1 {
                    out.pop();
                }
                if last {
                    out.push("");
                }
            }
            p => out.push(p),
        }
    }
    Some(format!("{origin}{}{tail}", out.join("/")))
}

/// Keys, longest first, and where each leads; `None` blocks the name, as in the browser.
type Entries = Vec<(String, Option<String>)>;

#[derive(Debug, PartialEq)]
pub struct ImportMap {
    pub imports: Entries,
    pub scopes: Vec<(String, Entries)>,
}

fn entries(value: Option<&serde_json::Value>, base: &str, what: &str) -> Result<Entries, String> {
    let Some(value) = value else { return Ok(vec![]) };
    let map = value.as_object().ok_or_else(|| format!("\"{what}\" is not an object"))?;
    let mut out: Entries = map
        .iter()
        .filter(|(key, _)| !key.is_empty() && !key.starts_with(OWN))
        .map(|(key, to)| {
            let to = to
                .as_str()
                .and_then(|to| resolve_url(to, base))
                .filter(|to| !key.ends_with('/') || to.ends_with('/'));
            (resolve_url(key, base).unwrap_or_else(|| key.clone()), to)
        })
        .collect();
    out.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
    Ok(out)
}

impl ImportMap {
    /// The map written in a page at `base` (`/dir/page.html`).
    pub fn parse(json: &str, base: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("it is not valid JSON ({e})"))?;
        let imports = entries(value.get("imports"), base, "imports")?;
        let mut scopes = vec![];
        if let Some(all) = value.get("scopes") {
            for (prefix, map) in all.as_object().ok_or("\"scopes\" is not an object")? {
                let prefix = resolve_url(prefix, base)
                    .or_else(|| resolve_url(&format!("./{prefix}"), base))
                    .expect("a path");
                scopes.push((prefix, entries(Some(map), base, "scopes")?));
            }
        }
        scopes.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
        Ok(Self { imports, scopes })
    }

    /// The path or address that `spec` means in the script at `referrer`.
    pub fn resolve(&self, spec: &str, referrer: &str) -> Result<String, String> {
        let url = resolve_url(spec, referrer);
        let wanted = url.as_deref().unwrap_or(spec);
        let scoped = self
            .scopes
            .iter()
            .filter(|(prefix, _)| {
                prefix == referrer || prefix.ends_with('/') && referrer.starts_with(prefix.as_str())
            })
            .map(|(_, map)| map);
        for map in scoped.chain([&self.imports]) {
            for (key, to) in map {
                let rest = match wanted.strip_prefix(key.as_str()) {
                    Some(rest) if rest.is_empty() || key.ends_with('/') => rest,
                    _ => continue,
                };
                let to = to.as_deref().ok_or_else(|| format!("the import map blocks \"{spec}\""))?;
                if rest.is_empty() {
                    return Ok(to.into());
                }
                return resolve_url(&format!("./{rest}"), to)
                    .filter(|full| full.starts_with(to))
                    .ok_or_else(|| format!("\"{spec}\" leaves the folder that the import map gives it"));
            }
        }
        url.ok_or_else(|| format!("\"{spec}\" is a bare name that the import map does not have"))
    }
}

/// One address that a script imports: where it is written (with its quotes), and what it says. `name` is `None` when `import()` makes
/// the address while the game runs.
pub struct Import {
    pub at: Span,
    pub name: Option<String>,
    /// Written as `import()`: it fails when it is reached, not when the script loads.
    pub dynamic: bool,
}

#[derive(Default)]
struct Find {
    imports: Vec<Import>,
    functions: Vec<Span>,
}

impl Find {
    /// A name written out. One that is not good Unicode names no file and is left alone.
    fn literal(&mut self, it: &StringLiteral) {
        if let Some(name) = it.value.as_str() {
            self.imports.push(Import { at: it.span, name: Some(name.into()), dynamic: false });
        }
    }
}

impl<'a> Visit<'a> for Find {
    fn visit_import_declaration(&mut self, it: &ImportDeclaration<'a>) {
        self.literal(&it.source);
    }

    fn visit_export_from_declaration(&mut self, it: &ExportFromDeclaration<'a>) {
        self.literal(&it.source);
    }

    fn visit_export_all_declaration(&mut self, it: &ExportAllDeclaration<'a>) {
        self.literal(&it.source);
    }

    fn visit_import_expression(&mut self, it: &ImportExpression<'a>) {
        let name = match &it.source {
            Expression::StringLiteral(s) => s.value.as_str().map(String::from),
            Expression::TemplateLiteral(t) if t.expressions.is_empty() => {
                t.quasis.first().and_then(|q| q.value.cooked).and_then(|c| c.as_str()).map(String::from)
            }
            _ => None,
        };
        self.imports.push(Import { at: it.source.span(), name, dynamic: true });
        walk::walk_import_expression(self, it);
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        self.functions.push(it.span);
        walk::walk_function(self, it, flags);
    }
}

fn read(source: &str) -> Option<Find> {
    for kind in [SourceType::mjs(), SourceType::script()] {
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, kind).parse();
        if parsed.diagnostics.has_errors() {
            continue;
        }
        let mut find = Find::default();
        find.visit_program(&parsed.program);
        find.imports.sort_by_key(|i| i.at.start);
        return Some(find);
    }
    None
}

/// Every import of a script, in the order of the text; `None` when the text is not JavaScript.
pub fn imports(source: &str) -> Option<Vec<Import>> {
    read(source).map(|f| f.imports)
}

/// The functions of a script that hold every one of `marks`, the innermost ones: each as its `toString` gives it.
pub fn functions_holding<'s>(source: &'s str, marks: &[&str]) -> Vec<&'s str> {
    if !marks.iter().all(|m| source.contains(m)) {
        return vec![];
    }
    let mut found = read(source).map(|f| f.functions).unwrap_or_default();
    found.retain(|at| marks.iter().all(|m| source[at.start as usize..at.end as usize].contains(m)));
    found
        .iter()
        .filter(|at| {
            !found.iter().any(|other| other != *at && at.start <= other.start && other.end <= at.end)
        })
        .map(|at| &source[at.start as usize..at.end as usize])
        .collect()
}

#[cfg(test)]
mod tests;
