// Uses a Mac's screen for tools/mac_check.py: finds words in a picture of it, clicks and types.

import AppKit
import Vision

func fail(_ why: String) -> Never {
    FileHandle.standardError.write(Data("mac_screen: \(why)\n".utf8))
    exit(2)
}

let usage = """
    allowed | find PICTURE WORDS | click X Y | scroll X Y PIXELS | type TEXT | key NAME [command]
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
default:
    fail(usage)
}
