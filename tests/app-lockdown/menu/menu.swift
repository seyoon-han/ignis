// The menu bar, the windows and the keys of one program, through the accessibility interface of macOS. The program
// that starts it needs the right "Accessibility".  menu bar <pid> | menu windows <pid> | menu key <pid> <key code> [cmd shift alt ctrl]
// menu name <pid> (the name the Dock and Force Quit show) | menu shown <pid> (everything it has on the screen, menus too)
// menu title <pid> (of its first window)
// menu rightclick <pid> (in the middle of its window, only if nothing of another program is over that point)
// menu edges <pid> <screenshot.png> (whether the page's two border lines stand at the top and the bottom of the screen)
import Cocoa
import ApplicationServices

let a = Array(CommandLine.arguments.dropFirst()), pid = pid_t(a.count > 1 ? a[1] : "") ?? 0
func get(_ e: AXUIElement, _ name: String) -> CFTypeRef? { var v: CFTypeRef?; return AXUIElementCopyAttributeValue(e, name as CFString, &v) == .success ? v : nil }
func title(_ e: AXUIElement) -> String { (get(e, "AXTitle") as? String) ?? "" }
func children(_ e: AXUIElement) -> [AXUIElement] { (get(e, "AXChildren") as? [AXUIElement]) ?? [] }
// One line for each menu of the bar: its name, then the names of what is in it (a submenu with its own in brackets).
func items(_ menuOwner: AXUIElement, _ depth: Int) -> [String] {
  children(menuOwner).flatMap { children($0) }.compactMap { item in
    if title(item).isEmpty { return nil }
    let inner = depth > 0 ? items(item, depth - 1) : []
    return inner.isEmpty ? title(item) : "\(title(item)) [\(inner.joined(separator: ", "))]" } }

guard pid > 0, AXIsProcessTrusted() else { print(pid > 0 ? "no right to read windows (Accessibility)" : "usage"); exit(2) }
// Front to back.
func screen() -> [[String: Any]] { (CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]]) ?? [] }
func bounds(_ w: [String: Any]) -> CGRect { CGRect(dictionaryRepresentation: w["kCGWindowBounds"] as! CFDictionary) ?? .zero }
func owner(_ w: [String: Any]) -> pid_t { (w["kCGWindowOwnerPID"] as? pid_t) ?? 0 }
let app = AXUIElementCreateApplication(pid); AXUIElementSetMessagingTimeout(app, 5)
switch a[0] {
case "bar":
  guard let bar = get(app, "AXMenuBar") else { print("no menu bar"); exit(1) }
  for (i, top) in children(bar as! AXUIElement).enumerated() where i > 0 { print("\(title(top)): \(items(top, 1).joined(separator: " | "))") }   // 0 is Apple's own
case "windows":
  print(((get(app, "AXWindows") as? [AXUIElement]) ?? []).count)
case "key":
  NSRunningApplication(processIdentifier: pid)?.activate(options: []); usleep(400_000)
  var flags: CGEventFlags = []
  for f in a.dropFirst(3) { flags.insert(f == "cmd" ? .maskCommand : f == "shift" ? .maskShift : f == "alt" ? .maskAlternate : .maskControl) }
  for down in [true, false] { let e = CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(a[2])!, keyDown: down)!; e.flags = flags; e.postToPid(pid); usleep(50_000) }
case "name":
  print(NSRunningApplication(processIdentifier: pid)?.localizedName ?? "?")
case "title":
  print(((get(app, "AXWindows") as? [AXUIElement]) ?? []).first.map { title($0) } ?? "")
case "shown":
  for w in screen() where owner(w) == pid { print("layer \(w["kCGWindowLayer"] ?? "?") \(Int(bounds(w).width))x\(Int(bounds(w).height))") }
case "hold":   // hold <pid> <key> <seconds>
  NSRunningApplication(processIdentifier: pid)?.activate(options: []); usleep(400_000)
  CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(a[2])!, keyDown: true)!.postToPid(pid); usleep(useconds_t(Int(a[3])! * 1_000_000))
  CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(a[2])!, keyDown: false)!.postToPid(pid)
case "full":   // does a window of the program cover the whole display, or does the system call it full screen
  let d = CGDisplayBounds(CGMainDisplayID())
  let covers = screen().contains { owner($0) == pid && ($0["kCGWindowLayer"] as? Int) == 0 && bounds($0).width >= d.width && bounds($0).height >= d.height - 1 }
  let named = ((get(app, "AXWindows") as? [AXUIElement]) ?? []).contains { (get($0, "AXFullScreen") as? Bool) == true }
  print(covers || named ? "yes" : "no")
case "dismiss":   // message boxes of earlier runs with this text are answered with OK, one at a time (any pid above 0)
  func all(_ e: AXUIElement, _ depth: Int) -> [AXUIElement] { depth > 5 ? [e] : [e] + children(e).flatMap { all($0, depth + 1) } }
  var answered = 0
  for _ in 0..<10 {
    var found: AXUIElement? = nil
    for box in NSWorkspace.shared.runningApplications where box.bundleIdentifier == "com.apple.UserNotificationCenter" || box.localizedName == "UserNotificationCenter" {
      for w in (get(AXUIElementCreateApplication(box.processIdentifier), "AXWindows") as? [AXUIElement]) ?? [] {
        let inside = all(w, 0)
        if found == nil && inside.contains(where: { ((get($0, "AXValue") as? String) ?? "").contains("engine of a game") }) { found = inside.first(where: { title($0) == "OK" }) }
      }
    }
    guard let ok = found, AXUIElementPerformAction(ok, "AXPress" as CFString) == .success else { break }
    answered += 1; usleep(1_500_000)
  }
  print("answered \(answered)")
case "small":   // windows of the program narrower than the display: in full screen, only a notice is one
  let d = CGDisplayBounds(CGMainDisplayID())
  print(screen().filter { owner($0) == pid && bounds($0).width < d.width }.count)
case "edges":   // the test page has a magenta line at its top and a cyan one at its bottom: a page that fills the screen
  // shows them in the screen's first rows (below a camera notch) and in its last
  guard let picture = NSBitmapImageRep(data: FileManager.default.contents(atPath: a[2]) ?? Data()) else { print("no picture"); exit(1) }
  let scale = Double(picture.pixelsHigh) / Double(CGDisplayBounds(CGMainDisplayID()).height)
  let notch = Double(NSScreen.main?.safeAreaInsets.top ?? 0)
  func line(_ y: Int) -> String {
    guard let c = picture.colorAt(x: picture.pixelsWide / 2, y: y)?.usingColorSpace(.sRGB) else { return "nothing" }
    if c.redComponent > 0.6 && c.greenComponent < 0.4 && c.blueComponent > 0.6 { return "magenta" }
    if c.redComponent < 0.4 && c.greenComponent > 0.6 && c.blueComponent > 0.6 { return "cyan" }
    return String(format: "#%02x%02x%02x", Int(c.redComponent * 255), Int(c.greenComponent * 255), Int(c.blueComponent * 255))
  }
  let top = line(Int((notch + 3) * scale)), bottom = line(picture.pixelsHigh - 3)
  print(top == "magenta" && bottom == "cyan" ? "filled" : "not filled: top \(top), bottom \(bottom)")
case "rightclick", "click":
  let left = a[0] == "click"
  NSRunningApplication(processIdentifier: pid)?.activate(options: []); usleep(600_000)
  guard let mine = screen().first(where: { owner($0) == pid && ($0["kCGWindowLayer"] as? Int) == 0 }) else { print("no window"); exit(1) }
  let at = CGPoint(x: bounds(mine).midX, y: bounds(mine).midY)
  if let top = screen().first(where: { ($0["kCGWindowLayer"] as? Int) == 0 && bounds($0).contains(at) }), owner(top) != pid { print("covered by \(top["kCGWindowOwnerName"] ?? "?")"); exit(1) }
  for type in [CGEventType.mouseMoved, left ? .leftMouseDown : .rightMouseDown, left ? .leftMouseUp : .rightMouseUp] { CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: at, mouseButton: left ? .left : .right)!.post(tap: .cghidEventTap); usleep(150_000) }
  print("clicked at \(Int(at.x)),\(Int(at.y))")
default: exit(2)
}
