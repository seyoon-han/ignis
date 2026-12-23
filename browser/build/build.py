#!/usr/bin/env python3
"""Builds the Ignis runtime: Chromium at one fixed version, with the patches of ../patches.

    python3 build.py --work DIR all            everything below, one after the other
    python3 build.py --work DIR fetch          depot_tools and Chromium (about 100 GB with a build; hours)
    python3 build.py --work DIR vendor         Windows: the DLSS and FSR files, from NVIDIA's and AMD's own repositories
    python3 build.py --work DIR check          do all patches apply? changes nothing
    python3 build.py --work DIR patch          applies them; a file that is already right is not touched
    python3 build.py --work DIR args           args.gn and `gn gen`
    python3 build.py --work DIR build [-j N]   the browser
    python3 build.py --work DIR folder         DIR/Ignis: the browser as an installer lays it out, for `ignis build`

Every step can be run again: it goes on where it stopped. Options: --target mac|win (default: this computer),
--thin-lto (slower to link, faster to run: the way release builds are made), --no-upscalers (Windows: without
NVIDIA's and AMD's libraries). README.md beside ../patches says what has to be installed first.
"""
import argparse, hashlib, os, pathlib, shutil, subprocess, sys, tempfile, time, urllib.request

HERE = pathlib.Path(__file__).resolve().parent
PATCHES = HERE.parent / 'patches'
TAG = '159.0.8154.113'
# The browser's program on Windows and the one that shortcuts start; a patch gives them names of their own.
PROGRAM, PROXY = ('ignis.exe', 'ignis_proxy.exe') if 'program-name' in (PATCHES / 'chromium/series').read_text() else ('chrome.exe', 'chrome_proxy.exe')
# name of the patch folder: (folder in the checkout, the commit that the patches were made for)
REPOS = {
    'chromium': ('.', 'd5259508ce2741a8a95a777bc5322901f84ffbf2'),
    'dawn': ('third_party/dawn', '0538bada48babf48af3401c0a34706536fd46a3d'),
    'boringssl': ('third_party/boringssl/src', '7968531b8f882e3ab4c38fac8d8674231f40442e'),
}
GOOGLE = 'https://chromium.googlesource.com'
DEPOT_TOOLS = 'f16280dcfa3b87960a46ddd57f019f0f6a66c683'  # 22 December 2026: the state that we build with
# Who may read the installed browser on Windows: restricted app containers, and two capabilities that Chromium's sandbox uses.
CONTAINERS = ('S-1-15-2-2',
              'S-1-15-3-1024-3424233489-972189580-2057154623-747635277-1604371224-316187997-3786583170-1043257646',
              'S-1-15-3-1024-2302894289-466761758-1166120688-1039016420-2430351297-4240214049-4028510897-3317428798')


def fail(text):
    sys.exit(f'FAILED: {text}')


def run(*args, cwd=None, env=None, quiet=False, may_fail=False):
    # The tools of depot_tools are .bat files on Windows.
    args = [str(a) for a in args]
    if os.name == 'nt':
        args[0] = shutil.which(args[0], path=(env or os.environ).get('PATH')) or args[0]
    r = subprocess.run(args, cwd=cwd, env=env, text=True, encoding='utf-8', errors='surrogateescape',
                       stdout=subprocess.PIPE if quiet else None, stderr=subprocess.PIPE if quiet else None)
    if r.returncode and not may_fail:
        fail(f'{" ".join(args)[:300]}\n{(r.stderr or "")[-3000:]}')
    return r


class Build:
    def __init__(self, o):
        self.o, self.work = o, pathlib.Path(o.work).resolve()
        self.src, self.out = self.work / 'chromium/src', o.out
        self.depot = self.work / 'depot_tools'
        self.env = {**os.environ, 'DEPOT_TOOLS_UPDATE': '0', 'DEPOT_TOOLS_METRICS': '0', 'DEPOT_TOOLS_WIN_TOOLCHAIN': os.environ.get('DEPOT_TOOLS_WIN_TOOLCHAIN', '0'),
                    'PATH': f'{self.depot}{os.pathsep}{os.environ["PATH"]}'}
        if os.name == 'nt':  # what Chromium asks of Git on Windows, for these commands only
            wanted = [('core.longpaths', 'true'), ('core.autocrlf', 'false'), ('core.filemode', 'false'), ('core.fscache', 'true')]
            self.env['GIT_CONFIG_COUNT'] = str(len(wanted))
            for i, (k, v) in enumerate(wanted):
                self.env[f'GIT_CONFIG_KEY_{i}'], self.env[f'GIT_CONFIG_VALUE_{i}'] = k, v

    # ---- fetch
    def fetch(self):
        self.src.mkdir(parents=True, exist_ok=True)
        if self.head(self.depot) != DEPOT_TOOLS:
            self.depot.mkdir(parents=True, exist_ok=True)
            run('git', 'init', '-q', cwd=self.depot)
            run('git', 'fetch', '-q', '--depth', '1', '--no-tags', f'{GOOGLE}/chromium/tools/depot_tools.git', DEPOT_TOOLS, cwd=self.depot)
            run('git', 'checkout', '-q', '--detach', DEPOT_TOOLS, cwd=self.depot)
        if os.name == 'nt':
            run(self.depot / 'bootstrap/win_tools.bat', cwd=self.depot, env=self.env)  # its own Python and Git; no newer depot_tools
        else:
            run(self.depot / 'ensure_bootstrap', cwd=self.depot, env=self.env)
        (self.src.parent / '.gclient').write_text(
            f"solutions = [{{'name': 'src', 'url': '{GOOGLE}/chromium/src.git', 'managed': False, 'custom_deps': {{}},\n"
            "  'custom_vars': {'checkout_pgo_profiles': True}}]\n"
            # Only when it is built on another system (Windows on Linux): that system's files too.
            + (f"target_os = ['{self.o.target}']\n" if self.o.target != {'darwin': 'mac', 'win32': 'win'}.get(sys.platform) else ''))
        git = lambda *a, **k: run('git', *a, cwd=self.src, env=self.env, **k)
        if not (self.src / '.git').is_dir():
            git('init', '-q')
            git('remote', 'add', 'origin', f'{GOOGLE}/chromium/src.git')
        if self.head(self.src) != REPOS['chromium'][1]:
            git('fetch', '--depth', '1', '--no-tags', 'origin', f'refs/tags/{TAG}:refs/tags/{TAG}')
            git('checkout', '-q', '--detach', f'refs/tags/{TAG}')
        # Nothing of a checkout is run before it is the one that we know.
        self.known('chromium')
        run('gclient', 'sync', '--no-history', '--nohooks', '-D', cwd=self.src.parent, env=self.env)
        for name in REPOS:
            self.known(name)
        run('gclient', 'runhooks', cwd=self.src.parent, env=self.env)

    def head(self, at):
        if not (at / '.git').exists():
            return ''
        return run('git', 'rev-parse', '-q', '--verify', 'HEAD', cwd=at, env=self.env, quiet=True, may_fail=True).stdout.strip()

    def known(self, name):
        folder, want = REPOS[name]
        if self.head(self.src / folder) != want:
            fail(f'{self.src / folder} is not at commit {want}: run `fetch`')
        return self.src / folder

    # ---- vendor
    def vendor(self):
        if self.o.target != 'win' or self.o.no_upscalers:
            return
        for line in (HERE / 'upscaler-files.txt').read_text().splitlines():
            if not line or line.startswith('#'):
                continue
            digest, to, url = line.split()
            to = self.src / 'ignis-vendor' / to
            if to.is_file() and hashlib.sha256(to.read_bytes()).hexdigest() == digest:
                continue
            to.parent.mkdir(parents=True, exist_ok=True)
            print('loading', url)
            with urllib.request.urlopen(url, timeout=300) as r:
                data = r.read()
            if hashlib.sha256(data).hexdigest() != digest:
                fail(f'{url} is not the file we tested')
            to.write_bytes(data)

    # ---- patches
    def tree(self, name, tmp):
        """The git tree of one repository with all its patches, made in an index of its own."""
        at = self.known(name)
        env = {**self.env, 'GIT_INDEX_FILE': str(pathlib.Path(tmp) / name)}
        run('git', 'read-tree', 'HEAD', cwd=at, env=env)
        names = [l.strip() for l in (PATCHES / name / 'series').read_text().splitlines() if l.strip() and not l.startswith('#')]
        for n in names:
            run('git', '-c', 'core.autocrlf=false', 'apply', '--cached', '--whitespace=nowarn', PATCHES / name / n, cwd=at, env=env, quiet=True)
        tree = run('git', 'write-tree', cwd=at, env=env, quiet=True).stdout.strip()
        print(f'{name}: {len(names)} patches apply, tree {tree}')
        return at, env, tree

    def check(self):
        with tempfile.TemporaryDirectory() as tmp:
            return {n: self.tree(n, tmp)[2] for n in REPOS}

    def patch(self):
        with tempfile.TemporaryDirectory() as tmp:
            # All must apply before one file is written.
            for name, (at, env, tree) in {n: self.tree(n, tmp) for n in REPOS}.items():
                lines = lambda *a: run('git', '-c', 'core.quotepath=false', *a, cwd=at, env=self.env, quiet=True).stdout.splitlines()
                record = self.src.parent / f'patched-files-{name}.txt'
                before = record.read_text('utf-8').splitlines() if record.is_file() else []
                now = lines('diff-tree', '-r', '--no-renames', '--name-only', 'HEAD', tree)
                ours = sorted({*before, *now})
                foreign = {l[3:] for l in lines('status', '--porcelain', '--untracked-files=no', '--ignore-submodules=all')} - set(ours)
                if foreign:
                    fail(f'{at} has changes that are not from these patches: {sorted(foreign)[:10]}')
                record.write_text('\n'.join(ours) + '\n', 'utf-8')
                want = {l.split('\t', 1)[1]: l.split()[2] for l in lines('ls-tree', '-r', tree)}
                written = 0
                for f in ours:
                    p = at / f
                    if f not in want:
                        if p.is_file():
                            p.unlink()
                            written += 1
                        continue
                    # A file keeps its time when its contents are right already: it is not compiled again.
                    if p.is_file():
                        data = p.read_bytes()
                        if hashlib.sha1(b'blob %d\0' % len(data) + data).hexdigest() == want[f]:
                            continue
                    run('git', '-c', 'core.autocrlf=false', 'checkout-index', '-f', '--', f, cwd=at, env=env, quiet=True)
                    written += 1
                record.write_text('\n'.join(now) + '\n', 'utf-8')
                print(f'{name}: {written} of {len(now)} files written')

    # ---- args.gn
    def args(self):
        out = self.src / self.out
        out.mkdir(parents=True, exist_ok=True)
        key = self.trust(out)
        a = {'is_official_build': 'true', 'is_debug': 'false', 'symbol_level': '0', 'blink_symbol_level': '0', 'v8_symbol_level': '0',
             'is_cfi': 'false', 'use_thin_lto': 'true' if self.o.thin_lto else 'false', 'chrome_pgo_phase': '2',
             'target_os': f'"{self.o.target}"', 'target_cpu': '"arm64"' if self.o.target == 'mac' else '"x64"',
             'proprietary_codecs': 'true', 'ffmpeg_branding': '"Chrome"',
             # Our name, icon and profile folder (0014). The keys for updates are placeholders: such a build never updates itself.
             'is_ignis_branded': 'true', 'ignis_development_keys': 'true',
             # Whose list of blocked games this build believes (0005): yours, made by make-trust.py.
             'ignis_iwa_trust_public_key': f'"{key}"'}
        if self.o.target == 'mac':
            a['enable_dsyms'] = 'false'
        elif 'enable_separate_renderer_binary' in (self.src / 'content/public/common/features.gni').read_text():
            a['enable_separate_renderer_binary'] = 'false'  # one library less to load
        if self.o.target == 'win' and not self.o.no_upscalers:
            if not (self.src / 'ignis-vendor/ngx').is_dir():
                fail('no files of the upscalers: run `vendor`, or give --no-upscalers')
            a['dawn_upscale_ngx_dir'], a['dawn_upscale_ffx_dir'] = '"//ignis-vendor/ngx"', '"//ignis-vendor/ffx"'
            for f in ('ngx/nvngx_dlss.dll', 'ngx/nvngx_dlssd.dll', 'ffx/amd_fidelityfx_upscaler_dx12.dll'):
                shutil.copy2(self.src / 'ignis-vendor' / f, out)  # 0003 loads them from the browser's own folder
        text = ''.join(f'{k} = {v}\n' for k, v in a.items())
        if not (out / 'args.gn').is_file() or (out / 'args.gn').read_text() != text:
            (out / 'args.gn').write_text(text)
        run('gn', 'gen', self.out, cwd=self.src, env=self.env)

    def trust(self, out):
        run(sys.executable, HERE / 'make-trust.py', self.work / 'trust', quiet=True)
        shutil.copy2(self.work / 'trust/ignis-iwa-trust', out / 'ignis-iwa-trust')
        return (self.work / 'trust/public.hex').read_text().strip()

    # ---- build
    def build(self):
        start, jobs = time.time(), ['-j', self.o.jobs] if self.o.jobs else []
        run('autoninja', '-C', self.out, *jobs, *(self.o.targets or ['chrome']), cwd=self.src, env=self.env)
        out = self.src / self.out
        if self.o.target == 'mac' and (out / 'Ignis.app').is_dir():
            shutil.copy2(out / 'ignis-iwa-trust', out / 'Ignis.app/Contents/Resources/')
        print(f'done in {(time.time() - start) / 60:.0f} minutes: {out / ("Ignis.app" if self.o.target == "mac" else PROGRAM)}')


    # ---- the finished browser in a folder of its own
    def folder(self):
        out, to = self.src / self.out, self.work / 'Ignis'
        if to.exists():
            shutil.rmtree(to)
        to.mkdir(parents=True)
        if self.o.target == 'mac':
            if run('cp', '-Rc', out / 'Ignis.app', to, quiet=True, may_fail=True).returncode:  # -c: a clone, which takes no space
                run('cp', '-R', out / 'Ignis.app', to)
            print(f'{to / "Ignis.app"}: move it to /Applications, or set IGNIS_BROWSER to it')
            return
        # Beside the program one folder with the version as its name holds everything else (chrome/installer/mini_installer/chrome.release).
        needs = run('gn', 'desc', self.out, '//chrome:chrome', 'runtime_deps', cwd=self.src, env=self.env, quiet=True).stdout.split('\n')
        needs = {n.strip().replace('\\', '/').removeprefix('./') for n in needs} | {'chrome.dll', 'ignis-iwa-trust'}
        if not self.o.no_upscalers:
            needs |= {'nvngx_dlss.dll', 'nvngx_dlssd.dll', 'amd_fidelityfx_upscaler_dx12.dll'}
        skip = ('gen/', '../', 'initialexe/')
        count = 0
        for n in sorted(needs):
            source = out / n
            if not n or n.startswith(skip) or n.endswith(('.pdb', '.runtime_deps')) or not source.is_file():
                continue
            target = to / n if n in (PROGRAM, PROXY, 'ignis-iwa-trust') else to / TAG / n
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
            count += 1
        for must in (PROGRAM, 'ignis-iwa-trust', f'{TAG}/chrome.dll', f'{TAG}/icudtl.dat', f'{TAG}/locales/en-US.pak', f'{TAG}/resources.pak'):
            if not (to / must).is_file():
                fail(f'{must} is missing: run `build` first')
        if os.name == 'nt':
            # The browser's own processes run in containers that may read this folder only when it says so; the installer does the same.
            run('icacls', to, '/grant', *(f'*{sid}:(OI)(CI)(RX)' for sid in CONTAINERS), quiet=True)
        else:
            print('note: made on another system. On the Windows PC, give the containers of the sandbox the right to read it:\n'
                  f'  icacls Ignis /grant {" ".join(repr(f"*{sid}:(OI)(CI)(RX)") for sid in CONTAINERS)}')
        print(f'{to}: {count} files. Set IGNIS_BROWSER to {to / PROGRAM}')


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--work', required=True)
    p.add_argument('--target', choices=['mac', 'win'], default={'darwin': 'mac', 'win32': 'win'}.get(sys.platform))
    p.add_argument('--out', default='out/Ignis')
    p.add_argument('--thin-lto', action='store_true')
    p.add_argument('--no-upscalers', action='store_true')
    p.add_argument('-j', '--jobs')
    p.add_argument('step', choices=['all', 'fetch', 'vendor', 'check', 'patch', 'args', 'build', 'folder'])
    p.add_argument('targets', nargs='*', help='for `build`: other targets than chrome')
    o = p.parse_args()
    if not o.target:
        fail('this computer is neither a Mac nor a Windows PC: name one with --target')
    b = Build(o)
    for step in ['fetch', 'vendor', 'patch', 'args', 'build', 'folder'] if o.step == 'all' else [o.step]:
        print(f'>> {step}', flush=True)
        getattr(b, step)()


if __name__ == '__main__':
    main()
