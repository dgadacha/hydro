import AppKit
import StudioKit
import SwiftUI

/// One line of the palette: a command or a scene object.
struct PaletteItem: Identifiable {
    enum Kind: String {
        case action = "Actions"
        case object = "Objects"
    }

    let id: String
    let kind: Kind
    let title: String
    let detail: String
    let systemImage: String
    let shortcut: String?
    let run: @MainActor () -> Void
}

@MainActor
final class PaletteModel: ObservableObject {
    static let limit = 12

    @Published var query = "" {
        didSet { refresh() }
    }
    @Published private(set) var results: [PaletteItem] = []
    @Published var selectedIndex = 0

    private var source: [PaletteItem] = []

    /// Loads what can be run right now. Disabled commands are left out: the
    /// palette never offers an action that would do nothing.
    func load(_ items: [PaletteItem]) {
        source = items
        query = ""
        refresh()
    }

    private func refresh() {
        results = FuzzyMatch.rank(source, query: query, limit: Self.limit) { $0.title }
        selectedIndex = 0
    }

    func move(_ delta: Int) {
        guard !results.isEmpty else { return }
        selectedIndex = (selectedIndex + delta + results.count) % results.count
    }

    var selected: PaletteItem? {
        results.indices.contains(selectedIndex) ? results[selectedIndex] : nil
    }
}

/// A panel that can take the keyboard without a title bar.
private final class PalettePanel: NSPanel {
    override var canBecomeKey: Bool { true }
}

/// ⌘K: search and run any command, or jump to a scene object.
@MainActor
final class CommandPaletteController: NSObject, NSWindowDelegate {
    private unowned let controller: StudioController
    let model = PaletteModel()
    private var panel: NSPanel?

    init(controller: StudioController) {
        self.controller = controller
    }

    var isOpen: Bool { panel?.isVisible ?? false }
    var window: NSWindow? { panel }

    func toggle() {
        if isOpen { close() } else { open() }
    }

    func open() {
        // The window the user is in; the project window when Studio is not in front.
        guard let parent = NSApp.keyWindow ?? NSApp.mainWindow ?? controller.workspace?.window, parent !== panel
        else { return }
        model.load(items())
        let panel = self.panel ?? makePanel()
        self.panel = panel
        let size = NSSize(width: 560, height: 380)
        let frame = parent.frame
        panel.setFrame(
            NSRect(
                x: frame.midX - size.width / 2, y: frame.maxY - size.height - min(140, frame.height * 0.2),
                width: size.width, height: size.height),
            display: true)
        parent.addChildWindow(panel, ordered: .above)
        panel.makeKeyAndOrderFront(nil)
    }

    func close() {
        guard let panel, panel.isVisible else { return }
        panel.parent?.removeChildWindow(panel)
        panel.orderOut(nil)
    }

    /// Runs the selected line, after the panel is gone: the command then acts
    /// on the window the user came from.
    func runSelection() {
        let item = model.selected
        close()
        item?.run()
    }

    private func makePanel() -> NSPanel {
        let panel = PalettePanel(
            contentRect: .zero, styleMask: [.titled, .fullSizeContentView], backing: .buffered, defer: false)
        panel.titleVisibility = .hidden
        panel.titlebarAppearsTransparent = true
        panel.isMovable = false
        panel.isReleasedWhenClosed = false
        panel.hidesOnDeactivate = true
        panel.animationBehavior = .utilityWindow
        for button in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton] {
            panel.standardWindowButton(button)?.isHidden = true
        }
        let host = NSHostingController(rootView: CommandPaletteView(model: model, palette: self))
        host.sizingOptions = []
        panel.contentViewController = host
        panel.delegate = self
        return panel
    }

    func windowDidResignKey(_ notification: Notification) {
        close()
    }

    /// Commands that can run now, then the objects of the open scene.
    func items() -> [PaletteItem] {
        var items = controller.commands.commands
            .filter { $0.id != "view.commandPalette" && $0.isEnabled() }
            .map { command in
                PaletteItem(
                    id: command.id, kind: .action, title: command.title(), detail: command.category.rawValue,
                    systemImage: command.systemImage ?? "command", shortcut: command.shortcut?.display,
                    run: { [weak controller] in controller?.commands.perform(command.id) })
            }
        if let snapshot = controller.model.snapshot {
            items += snapshot.scene.objects.map { object in
                PaletteItem(
                    id: object.id.uuidString, kind: .object, title: object.name, detail: object.kind,
                    systemImage: object.systemImage, shortcut: nil,
                    run: { [weak controller] in controller?.model.select(ordered: [object.id]) })
            }
        }
        return items
    }
}

private struct CommandPaletteView: View {
    @ObservedObject var model: PaletteModel
    let palette: CommandPaletteController
    @FocusState private var searchFocused: Bool

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: DS.Space.s) {
                Image(systemName: "magnifyingglass")
                    .font(.system(size: 16))
                    .foregroundStyle(DS.Color.textSecondary.color)
                    .accessibilityHidden(true)
                TextField("Search actions and objects", text: $model.query)
                    .textFieldStyle(.plain)
                    .font(.system(size: 18))
                    .focused($searchFocused)
                    .onSubmit { palette.runSelection() }
                    .onKeyPress(.downArrow) {
                        model.move(1)
                        return .handled
                    }
                    .onKeyPress(.upArrow) {
                        model.move(-1)
                        return .handled
                    }
            }
            .padding(DS.Space.l)
            Divider()
            if model.results.isEmpty {
                EmptyState("No Results", message: "Nothing matches “\(model.query)”.", systemImage: "magnifyingglass")
            } else {
                ScrollViewReader { proxy in
                    ScrollView {
                        LazyVStack(spacing: 0) {
                            ForEach(Array(model.results.enumerated()), id: \.element.id) { index, item in
                                PaletteRow(item: item, isSelected: index == model.selectedIndex)
                                    .id(item.id)
                                    .contentShape(Rectangle())
                                    .onTapGesture {
                                        model.selectedIndex = index
                                        palette.runSelection()
                                    }
                            }
                        }
                        .padding(DS.Space.s)
                    }
                    .onChange(of: model.selectedIndex) {
                        if let id = model.selected?.id { proxy.scrollTo(id) }
                    }
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(DS.Color.panel.color)
        .onExitCommand { palette.close() }
        .onAppear { searchFocused = true }
    }
}

private struct PaletteRow: View {
    let item: PaletteItem
    let isSelected: Bool

    var body: some View {
        HStack(spacing: DS.Space.m) {
            Image(systemName: item.systemImage)
                .frame(width: 20)
                .accessibilityHidden(true)
            Text(item.title).font(DS.Font.body).lineLimit(1)
            Text(item.detail)
                .font(DS.Font.secondary)
                .opacity(0.7)
                .lineLimit(1)
            Spacer(minLength: DS.Space.s)
            if let shortcut = item.shortcut {
                Text(shortcut).font(DS.Font.secondary).opacity(0.8)
            }
        }
        .padding(.horizontal, DS.Space.m)
        .frame(height: 32)
        .foregroundStyle(isSelected ? AnyShapeStyle(DS.Color.onSelection.color) : AnyShapeStyle(DS.Color.textPrimary.color))
        .background(
            isSelected ? AnyShapeStyle(DS.Color.selection.color) : AnyShapeStyle(.clear),
            in: RoundedRectangle(cornerRadius: DS.Radius.control)
        )
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(isSelected ? [.isButton, .isSelected] : .isButton)
    }
}
