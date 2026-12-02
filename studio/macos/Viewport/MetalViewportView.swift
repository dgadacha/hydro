import AppKit
import EngineBridge
import QuartzCore
import StudioKit

/// The 3D viewport: an AppKit view whose backing layer is the `CAMetalLayer`
/// the engine renders into. It owns the display link that ticks the engine
/// and forwards pointer input.
@MainActor
final class MetalViewportView: NSView {
    private let session: EngineSession
    private weak var model: StudioModel?
    private let commands: CommandRegistry?
    private var displayLink: CADisplayLink?
    private var attachedSize: ViewportSize?

    /// Called once when the engine reports an error it cannot recover from.
    var onFatalError: ((String) -> Void)?
    private(set) var lastError: String?

    /// `model` and `commands` are nil in tests that only draw.
    init(session: EngineSession, model: StudioModel? = nil, commands: CommandRegistry? = nil) {
        self.session = session
        self.model = model
        self.commands = commands
        super.init(frame: .zero)
        wantsLayer = true
        layerContentsRedrawPolicy = .duringViewResize
        observeFocusLoss()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("MetalViewportView is created in code")
    }

    // MARK: Layer

    override func makeBackingLayer() -> CALayer {
        let layer = CAMetalLayer()
        layer.isOpaque = true
        // The engine sets the drawable size; the layer must not stretch an old frame.
        layer.contentsGravity = .topLeft
        return layer
    }

    var metalLayer: CAMetalLayer? { layer as? CAMetalLayer }

    override var isFlipped: Bool { true }  // pointer positions from the top left
    override var isOpaque: Bool { true }
    override var acceptsFirstResponder: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    /// Drawable size the engine should render at, from the view's backing store.
    var backingSize: ViewportSize? {
        guard let window else { return nil }
        let pixels = convertToBacking(bounds).size
        let width = UInt32(max(0, pixels.width.rounded()))
        let height = UInt32(max(0, pixels.height.rounded()))
        guard width > 0, height > 0 else { return nil }
        return ViewportSize(widthPx: width, heightPx: height, scale: Float(window.backingScaleFactor))
    }

    var isAttached: Bool { attachedSize != nil }

    /// A frame in the accent color around the viewport while the game runs.
    var showsPlayFrame = false {
        didSet {
            guard showsPlayFrame != oldValue else { return }
            layer?.borderWidth = showsPlayFrame ? 2 : 0
            applyAccent()
        }
    }

    /// The accent the user chose in macOS, as it looks in this view now: for
    /// the frame shown while the game runs, and for the selection the engine
    /// draws. Resolved again whenever the appearance or the accent changes.
    private func applyAccent() {
        var accent = NSColor.controlAccentColor
        effectiveAppearance.performAsCurrentDrawingAppearance {
            accent = DS.Color.accent.nsColor.usingColorSpace(.sRGB) ?? .systemBlue
        }
        layer?.borderColor = showsPlayFrame ? accent.cgColor : nil
        send {
            try session.setAccentColor(
                red: accent.redComponent, green: accent.greenComponent, blue: accent.blueComponent)
        }
    }

    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        applyAccent()
    }

    @objc private func systemColorsChanged(_ note: Notification) {
        applyAccent()
    }
    /// How many times a surface was created for this view. Hiding a panel
    /// must not change it.
    private(set) var attachCount = 0

    // MARK: Lifecycle

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        if window == nil {
            detach()
        } else {
            syncWithWindow()
        }
    }

    override func viewDidChangeBackingProperties() {
        super.viewDidChangeBackingProperties()
        syncWithWindow()
    }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        syncWithWindow()
    }

    /// Attaches on first use, then keeps the engine's drawable in step with the view.
    private func syncWithWindow() {
        guard let window, session.isOpen, lastError == nil else { return }
        metalLayer?.contentsScale = window.backingScaleFactor
        guard let size = backingSize else { return }  // zero-sized while laying out
        do {
            if attachedSize == nil {
                try session.attachViewport(view: Unmanaged.passUnretained(self).toOpaque(), size: size)
                attachedSize = size
                attachCount += 1
                applyAccent()
                startDisplayLink()
            } else if attachedSize != size {
                try session.resizeViewport(size)
                attachedSize = size
            }
        } catch {
            report(error)
        }
    }

    /// Stops drawing. When this returns the engine no longer references the view.
    func detach() {
        releasePointer()
        displayLink?.invalidate()
        displayLink = nil
        guard attachedSize != nil else { return }
        attachedSize = nil
        do {
            try session.detachViewport()
        } catch {
            report(error)
        }
    }

    /// Attaches again after `detach()`, if the view is in a window.
    func reattach() {
        syncWithWindow()
    }

    // MARK: Frame loop

    private func startDisplayLink() {
        guard displayLink == nil else { return }
        // Follows the display the view is on, including its refresh rate.
        let link = displayLink(target: self, selector: #selector(step(_:)))
        link.add(to: .main, forMode: .common)  // keeps ticking during live resize and menus
        displayLink = link
    }

    @objc private func step(_ link: CADisplayLink) {
        guard attachedSize != nil else { return }
        do {
            try session.tick()
        } catch {
            report(error)
            return
        }
        // A click or a finished drag may have changed the selection or the scene.
        model?.poll()
        updateWallLabel()
        countFrame(at: link.timestamp)
    }

    // MARK: Frame rate

    /// Frames counted since `fpsStart`, for the label shown over the game.
    private var fpsFrames = 0
    private var fpsStart: CFTimeInterval?

    /// In the top right corner while the game runs: frames drawn per second,
    /// counted here, every half second.
    private lazy var fpsLabel: NSTextField = {
        let label = PassThroughLabel(labelWithString: "")
        label.font = .monospacedDigitSystemFont(ofSize: 11, weight: .semibold)
        label.textColor = .white
        label.drawsBackground = true
        label.backgroundColor = NSColor.black.withAlphaComponent(0.55)
        label.isHidden = true
        label.setAccessibilityLabel("Frames per second")
        addSubview(label)
        return label
    }()

    private func countFrame(at time: CFTimeInterval) {
        guard isPlaying, model?.showsFPS == true else {
            if !fpsLabel.isHidden { fpsLabel.isHidden = true }
            fpsStart = nil
            return
        }
        guard let start = fpsStart else {
            fpsStart = time
            fpsFrames = 0
            return
        }
        fpsFrames += 1
        let elapsed = time - start
        guard elapsed >= 0.5 else { return }
        fpsLabel.stringValue = " \(Int((Double(fpsFrames) / elapsed).rounded())) FPS "
        fpsLabel.sizeToFit()
        let size = fpsLabel.frame.size
        fpsLabel.setFrameOrigin(CGPoint(x: bounds.width - size.width - 8, y: 8))
        fpsLabel.isHidden = false
        fpsStart = time
        fpsFrames = 0
    }

    // MARK: Wall tool label

    /// Where the pointer is over the view, nil once it left.
    private var pointer: CGPoint?

    /// Next to the pointer while the wall tool is chosen: the point of the
    /// ground aimed at, and the length of the wall being drawn.
    private lazy var wallLabel: NSTextField = {
        let label = PassThroughLabel(labelWithString: "")
        label.font = .monospacedDigitSystemFont(ofSize: 11, weight: .medium)
        label.textColor = .white
        label.drawsBackground = true
        label.backgroundColor = NSColor.black.withAlphaComponent(0.7)
        label.isHidden = true
        label.setAccessibilityElement(false)
        addSubview(label)
        return label
    }()

    private func updateWallLabel() {
        guard !isPlaying, let pointer, let state = try? session.editorState(), let cursor = state.wallCursor else {
            if !wallLabel.isHidden { wallLabel.isHidden = true }
            return
        }
        var text = " X \(Self.meters(cursor.x))   Z \(Self.meters(cursor.y)) "
        if let length = state.wallLength { text += "  \(Self.meters(length)) m " }
        if wallLabel.stringValue != text {
            wallLabel.stringValue = text
            wallLabel.sizeToFit()
        }
        // Below and to the right of the pointer, kept inside the view.
        let size = wallLabel.frame.size
        let x = min(pointer.x + 16, bounds.width - size.width - 4)
        let y = min(pointer.y + 18, bounds.height - size.height - 4)
        wallLabel.setFrameOrigin(CGPoint(x: max(4, x), y: max(4, y)))
        wallLabel.isHidden = false
    }

    /// 6, 12.25, -3.5: as few digits as needed, to the centimeter.
    private static func meters(_ value: Float) -> String {
        let rounded = (Double(value) * 100).rounded() / 100
        return rounded == rounded.rounded() ? String(Int(rounded)) : String(format: "%g", rounded)
    }

    private func report(_ error: Error) {
        let message = String(describing: error)
        // The engine stopped: never leave the pointer hidden and locked.
        if isPointerCaptured {
            isPointerCaptured = false
            CGAssociateMouseAndMouseCursorPosition(1)
            NSCursor.unhide()
        }
        lastError = message
        displayLink?.invalidate()
        displayLink = nil
        onFatalError?(message)
    }

    // MARK: Input

    private func send(_ body: () throws -> Void) {
        guard attachedSize != nil else { return }
        do { try body() } catch { report(error) }
    }

    private func forwardPosition(_ event: NSEvent) {
        let point = convert(event.locationInWindow, from: nil)
        pointer = point
        send { try session.pointerMoved(x: Float(point.x), y: Float(point.y)) }
    }

    private func forwardButton(_ button: PointerButton, pressed: Bool, _ event: NSEvent) {
        // A captured pointer is frozen: its place means nothing to the game.
        if !isPointerCaptured { forwardPosition(event) }
        send { try session.pointerButton(button, pressed: pressed) }
    }

    // The engine needs the pointer position without a button down, to light
    // up the gizmo handle under it.
    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        trackingAreas.forEach(removeTrackingArea)
        addTrackingArea(
            NSTrackingArea(
                rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect],
                owner: self, userInfo: nil))
    }

    override func mouseExited(with event: NSEvent) {
        pointer = nil
        updateWallLabel()
    }

    override func mouseMoved(with event: NSEvent) {
        if isPointerCaptured {
            send { try session.gameMouseMotion(dx: Float(event.deltaX), dy: Float(event.deltaY)) }
        } else {
            forwardPosition(event)
        }
    }

    override func mouseDown(with event: NSEvent) {
        window?.makeFirstResponder(self)
        // A click in the game takes the pointer when the game wants it and
        // does not have it yet; that click is not passed on. Otherwise the
        // game gets the button: to fire, for example.
        if isPlaying, model?.edit.wantsPointer == true, !isPointerCaptured {
            capturePointer()
            return
        }
        forwardButton(.primary, pressed: true, event)
    }
    override func mouseUp(with event: NSEvent) { forwardButton(.primary, pressed: false, event) }
    override func mouseDragged(with event: NSEvent) {
        if isPointerCaptured {
            send { try session.gameMouseMotion(dx: Float(event.deltaX), dy: Float(event.deltaY)) }
        } else {
            forwardPosition(event)
        }
    }

    override func rightMouseDown(with event: NSEvent) { forwardButton(.secondary, pressed: true, event) }
    override func rightMouseUp(with event: NSEvent) { forwardButton(.secondary, pressed: false, event) }
    override func rightMouseDragged(with event: NSEvent) { forwardPosition(event) }

    override func otherMouseDown(with event: NSEvent) { forwardButton(.middle, pressed: true, event) }
    override func otherMouseUp(with event: NSEvent) { forwardButton(.middle, pressed: false, event) }
    override func otherMouseDragged(with event: NSEvent) { forwardPosition(event) }

    override func scrollWheel(with event: NSEvent) {
        // Trackpads report precise deltas in points; wheels report lines.
        let scale: CGFloat = event.hasPreciseScrollingDeltas ? 1 : 10
        send {
            try session.scroll(
                dx: Float(event.scrollingDeltaX * scale), dy: Float(event.scrollingDeltaY * scale))
        }
    }

    // MARK: Keyboard

    /// Single keys act only while the viewport has the keyboard: typing "w"
    /// in a text field never changes the tool.
    static let keyCommands: [String: String] = [
        "q": "tool.select", "w": "tool.move", "e": "tool.rotate", "r": "tool.scale", "f": "object.focus",
        "t": "view.topView", "b": "tool.wall",
        // End, like in other editors.
        String(UnicodeScalar(NSEndFunctionKey)!): "object.dropToGround",
    ]

    /// True while the game runs: keys and mouse go to it, not to the tools.
    private var isPlaying: Bool { model?.edit.isPlaying == true }

    /// The pointer is hidden and the game receives relative mouse movement.
    private(set) var isPointerCaptured = false

    /// Hides and locks the pointer for the game. Escape, Stop, Pause or
    /// leaving the viewport give it back: it is never kept.
    func capturePointer() {
        guard !isPointerCaptured, isPlaying else { return }
        isPointerCaptured = true
        CGAssociateMouseAndMouseCursorPosition(0)
        NSCursor.hide()
        try? session.setPointerCaptured(true)
    }

    /// Gives the pointer back and releases every key held in the game.
    func releasePointer() {
        if isPointerCaptured {
            isPointerCaptured = false
            CGAssociateMouseAndMouseCursorPosition(1)
            NSCursor.unhide()
        }
        heldModifiers = []
        guard session.isOpen else { return }
        try? session.releaseGameInput()
    }

    override func resignFirstResponder() -> Bool {
        releasePointer()
        return super.resignFirstResponder()
    }

    private func observeFocusLoss() {
        let center = NotificationCenter.default
        center.addObserver(
            self, selector: #selector(windowLostKeyboard(_:)), name: NSWindow.didResignKeyNotification, object: nil)
        center.addObserver(
            self, selector: #selector(studioWentToBackground(_:)), name: NSApplication.didResignActiveNotification,
            object: nil)
        // The accent changed in System Settings.
        center.addObserver(
            self, selector: #selector(systemColorsChanged(_:)), name: NSColor.systemColorsDidChangeNotification,
            object: nil)
    }

    @objc private func windowLostKeyboard(_ note: Notification) {
        // Only the window of this viewport: another window resigning does not concern the game.
        if (note.object as? NSWindow) === window { releasePointer() }
    }

    @objc private func studioWentToBackground(_ note: Notification) {
        releasePointer()
    }

    private var heldModifiers: Set<UInt16> = []

    /// Key codes of the modifier keys and the flag each one sets.
    private static let modifierKeys: [(code: UInt16, flag: NSEvent.ModifierFlags)] = [
        (56, .shift), (60, .shift), (59, .control), (62, .control), (58, .option), (61, .option),
    ]

    /// Shift and Control do not send key events: their state comes here.
    override func flagsChanged(with event: NSEvent) {
        guard isPlaying else {
            super.flagsChanged(with: event)
            return
        }
        guard let entry = Self.modifierKeys.first(where: { $0.code == event.keyCode }) else { return }
        // The flag tells whether a key of that kind is down; this key
        // changed, so it went down if it was not held, up otherwise.
        let pressed = event.modifierFlags.contains(entry.flag) && !heldModifiers.contains(entry.code)
        if pressed { heldModifiers.insert(entry.code) } else { heldModifiers.remove(entry.code) }
        send { try session.gameKey(entry.code, pressed: pressed) }
    }

    override func keyUp(with event: NSEvent) {
        guard isPlaying else {
            super.keyUp(with: event)
            return
        }
        send { try session.gameKey(event.keyCode, pressed: false) }
    }

    override func keyDown(with event: NSEvent) {
        if isPlaying {
            // Shortcuts with Command stay with the menus (Stop is ⌘.).
            if event.modifierFlags.contains(.command) {
                super.keyDown(with: event)
            } else if event.keyCode == 53 {
                releasePointer()  // Escape gives the pointer back
            } else if !event.isARepeat {
                send { try session.gameKey(event.keyCode, pressed: true) }
            }
            return
        }
        let modifiers = event.modifierFlags.intersection([.command, .option, .control])
        guard modifiers.isEmpty, let commands else {
            super.keyDown(with: event)
            return
        }
        switch event.keyCode {
        case 53:  // Escape: abandon the drag in progress
            model?.cancelInteraction()
            return
        case 51, 117:  // Delete, Forward Delete
            commands.perform("edit.delete")
            return
        default:
            break
        }
        if let key = event.charactersIgnoringModifiers?.lowercased(), let id = Self.keyCommands[key] {
            commands.perform(id)
            return
        }
        super.keyDown(with: event)
    }

    override func magnify(with event: NSEvent) {
        // Pinch: magnification is a fraction; map it to the same zoom as scrolling.
        send { try session.scroll(dx: 0, dy: Float(event.magnification * 400)) }
    }
}

/// A label that never takes a click: the view under it gets it.
private final class PassThroughLabel: NSTextField {
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
}
