// Uses a Mac's screen for tools/mac_check.py: finds words in a picture of it, clicks and types.

import AppKit
import Vision

func fail(_ why: String) -> Never {
    FileHandle.standardError.write(Data("mac_screen: \(why)\n".utf8))
    exit(2)
}

let usage = """
    allowed | find PICTURE WORDS | click X Y | scroll X Y PIXELS | type TEXT | key NAME [command]
    | watch PID SECONDS [KEY] | opening PID SECONDS
    """

/// The keys of a US keyboard, which GitHub's Macs have.
let keys: [String: CGKeyCode] = [
    "a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7, "c": 8, "v": 9, "b": 11,
    "q": 12, "w": 13, "e": 14, "r": 15, "y": 16, "t": 17, "1": 18, "o": 31, "u": 32, "i": 34,
    "p": 35, "return": 36, "l": 37, "j": 38, "k": 40, "n": 45, "m": 46, " ": 49, "escape": 53,
]
let commandKey: CGKeyCode = 55

func post(_ event: CGEvent?) {
    guard let event = event else { fail("macOS made no event") }
    event.post(tap: .cghidEventTap)
    usleep(40_000)
}

func press(_ name: String, command: Bool = false) {
    guard let code = keys[name] else { fail("no key for \"\(name)\"") }
    let flags: CGEventFlags = command ? .maskCommand : []
    func send(_ code: CGKeyCode, down: Bool, flags: CGEventFlags) {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)
        event?.flags = flags
        post(event)
    }
    if command { send(commandKey, down: true, flags: flags) }
    send(code, down: true, flags: flags)
    send(code, down: false, flags: flags)
    if command { send(commandKey, down: false, flags: []) }
}

func mouse(_ type: CGEventType, _ at: CGPoint) {
    post(CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: at, mouseButton: .left))
}

func point(_ x: String, _ y: String) -> CGPoint {
    guard let x = Double(x), let y = Double(y) else { fail("no such place: \(x) \(y)") }
    return CGPoint(x: x, y: y)
}

/// Prints where the middle of these words is on the screen. Nothing when they are not there.
func find(_ picture: String, _ words: String) {
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.usesLanguageCorrection = false
    do {
        try VNImageRequestHandler(url: URL(fileURLWithPath: picture)).perform([request])
    } catch {
        fail("cannot read \(picture): \(error)")
    }
    let screen = CGDisplayBounds(CGMainDisplayID())
    for line in request.results ?? [] {
        guard let text = line.topCandidates(1).first,
            let range = text.string.range(of: words, options: .caseInsensitive)
        else { continue }
        // Parts of the picture, counted from its bottom left.
        let found = try? text.boundingBox(for: range)
        let box = found?.boundingBox ?? line.boundingBox
        print(box.midX * screen.width, (1 - box.midY) * screen.height)
        return
    }
}

/// Presses the key, then asks this program for its windows without a pause, which it answers between two
/// frames. Prints its longest wait for an answer in ms, then each wait over 30 ms as "when:how long".
func watch(_ pid: String, _ seconds: String, _ name: String?) {
    guard let pid = pid_t(pid), let seconds = Double(seconds) else { fail(usage) }
    let app = AXUIElementCreateApplication(pid)
    AXUIElementSetMessagingTimeout(app, 60)
    func ask() {
        var windows: CFTypeRef?
        let answer = AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &windows)
        if answer != .success { fail("the program does not answer: error \(answer.rawValue)") }
    }
    ask()
    // Beside the asking: the wait may begin as the key goes down.
    if let name = name {
        DispatchQueue.global().asyncAfter(deadline: .now() + 0.2) { press(name) }
    }
    let clock = ProcessInfo.processInfo
    let start = clock.systemUptime
    var (longest, waits, asked) = (0.0, [String](), 0)
    while clock.systemUptime < start + seconds {
        let from = clock.systemUptime
        ask()
        let took = (clock.systemUptime - from) * 1000
        asked += 1
        longest = max(longest, took)
        if took > 30 { waits.append(String(format: "%.2fs:%.0f", from - start, took)) }
        usleep(1000)
    }
    print(String(format: "%.1f", longest), "asked:\(asked)", waits.joined(separator: " "))
}

/// Waits until this program has a window on the screen, then asks it for its windows without a pause.
/// Prints its longest wait for an answer in ms, when the window came, then each wait over 30 ms as
/// "seconds after the window came:how long". While it gives no answer or an error, it is waiting.
func opening(_ pid: String, _ seconds: String) {
    guard let pid = pid_t(pid), let seconds = Double(seconds) else { fail(usage) }
    let clock = ProcessInfo.processInfo
    let began = clock.systemUptime
    // macOS tells this by itself, also when the program is busy.
    func onScreen() -> Bool {
        let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID)
        return (all as? [[String: Any]] ?? []).contains { window in
            (window[kCGWindowOwnerPID as String] as? NSNumber)?.int32Value == pid
                && (window[kCGWindowLayer as String] as? NSNumber)?.intValue == 0
                && (window[kCGWindowAlpha as String] as? NSNumber)?.doubleValue ?? 1 > 0
        }
    }
    while !onScreen() {
        if clock.systemUptime > began + 60 { fail("no window after 60 seconds") }
        usleep(2000)
    }
    let app = AXUIElementCreateApplication(pid)
    AXUIElementSetMessagingTimeout(app, 60)
    let seen = clock.systemUptime
    var (longest, waits, asked, errors) = (0.0, [String](), 0, 0)
    while clock.systemUptime < seen + seconds {
        let from = clock.systemUptime
        var windows: CFTypeRef?
        while AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &windows) != .success {
            errors += 1
            if clock.systemUptime > from + 60 { fail("the program does not answer for 60 seconds") }
            usleep(1000)
        }
        let took = (clock.systemUptime - from) * 1000
        asked += 1
        longest = max(longest, took)
        if took > 30 { waits.append(String(format: "%.2fs:%.0f", from - seen, took)) }
        usleep(1000)
    }
    print(
        String(format: "%.1f", longest), String(format: "window-after:%.2fs", seen - began),
        "asked:\(asked)", "errors:\(errors)", waits.joined(separator: " "))
}

let given = Array(CommandLine.arguments.dropFirst())
switch (given.first, given.count) {
case ("allowed", 1):
    print(CGPreflightPostEventAccess() ? "yes" : "no")
case ("find", 3):
    find(given[1], given[2])
case ("click", 3):
    let at = point(given[1], given[2])
    mouse(.mouseMoved, at)
    mouse(.leftMouseDown, at)
    mouse(.leftMouseUp, at)
case ("scroll", 4):
    guard let pixels = Int32(given[3]) else { fail(usage) }
    mouse(.mouseMoved, point(given[1], given[2]))
    post(
        CGEvent(
            scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: -pixels, wheel2: 0,
            wheel3: 0))
case ("type", 2):
    for letter in given[1] { press(String(letter)) }
case ("key", 2):
    press(given[1])
case ("key", 3) where given[2] == "command":
    press(given[1], command: true)
case ("watch", 3):
    watch(given[1], given[2], nil)
case ("watch", 4):
    watch(given[1], given[2], given[3])
case ("opening", 3):
    opening(given[1], given[2])
default:
    fail(usage)
}
