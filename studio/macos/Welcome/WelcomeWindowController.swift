import AppKit
import StudioKit
import SwiftUI

@MainActor
final class WelcomeModel: ObservableObject {
    @Published var recents: [RecentProject]
    @Published var isCreatingProject = false

    init(recents: [RecentProject]) {
        self.recents = recents
    }
}

@MainActor
final class WelcomeWindowController: NSWindowController {
    init(controller: StudioController) {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 760, height: 460),
            styleMask: [.titled, .closable, .miniaturizable, .fullSizeContentView], backing: .buffered, defer: false)
        window.title = "Welcome to Hydro Studio"
        window.titleVisibility = .hidden
        window.titlebarAppearsTransparent = true
        window.isMovableByWindowBackground = true
        window.isReleasedWhenClosed = false
        window.tabbingMode = .disallowed
        let host = NSHostingController(rootView: WelcomeView(controller: controller, model: controller.welcomeModel))
        host.sizingOptions = []
        window.contentViewController = host
        window.setContentSize(NSSize(width: 760, height: 460))
        window.center()
        super.init(window: window)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("WelcomeWindowController is created in code")
    }

    func show() {
        showWindow(nil)
        window?.makeKeyAndOrderFront(nil)
    }
}

struct WelcomeView: View {
    let controller: StudioController
    @ObservedObject var model: WelcomeModel
    @State private var selection: RecentProject.ID?

    var body: some View {
        HStack(spacing: 0) {
            actions
                .frame(width: 320)
                .frame(maxHeight: .infinity)
                .background(DS.Color.window.color)
            Divider()
            recents
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(DS.Color.panel.color)
        }
        .sheet(isPresented: $model.isCreatingProject) {
            NewProjectSheet(controller: controller, isPresented: $model.isCreatingProject)
        }
    }

    private var actions: some View {
        VStack(spacing: DS.Space.l) {
            Spacer()
            BrandMark()
            VStack(spacing: DS.Space.xs) {
                Text("Hydro Studio").font(DS.Font.welcomeTitle)
                Text("Version \(Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "development")")
                    .font(DS.Font.secondary)
                    .foregroundStyle(DS.Color.textSecondary.color)
            }
            VStack(spacing: DS.Space.s) {
                Button {
                    controller.commands.perform("file.newProject")
                } label: {
                    Label("New Project…", systemImage: "plus.square").frame(maxWidth: .infinity)
                }
                .keyboardShortcut(.defaultAction)
                .disabled(!controller.commands.isEnabled("file.newProject"))
                Button {
                    controller.commands.perform("file.openProject")
                } label: {
                    Label("Open Project…", systemImage: "folder").frame(maxWidth: .infinity)
                }
            }
            .controlSize(.large)
            .frame(width: 220)
            Spacer()
        }
        .padding(DS.Space.xl)
    }

    @ViewBuilder private var recents: some View {
        if model.recents.isEmpty {
            EmptyState(
                "No Recent Projects", message: "Projects you open appear here.", systemImage: "clock")
        } else {
            VStack(spacing: 0) {
                PanelHeader("Recent Projects")
                    .padding(.top, DS.Space.xl)
                List(model.recents, selection: $selection) { project in
                    RecentRow(project: project)
                        .tag(project.id)
                        .contextMenu {
                            Button("Open") { controller.openProject(at: project.url) }
                                .disabled(!project.isAvailable)
                            Button("Show in Finder") {
                                NSWorkspace.shared.activateFileViewerSelecting([project.url])
                            }
                            .disabled(!project.isAvailable)
                            Divider()
                            Button("Remove from Recent Projects") { controller.removeRecent(project) }
                        }
                }
                .listStyle(.inset)
                .scrollContentBackground(.hidden)
                .contextMenu(forSelectionType: RecentProject.ID.self) { _ in
                } primaryAction: { ids in
                    // Double-click or Return.
                    if let project = model.recents.first(where: { ids.contains($0.id) }), project.isAvailable {
                        controller.openProject(at: project.url)
                    }
                }
                .accessibilityLabel("Recent projects")
            }
        }
    }
}

private struct RecentRow: View {
    let project: RecentProject

    var body: some View {
        let available = project.isAvailable
        HStack(spacing: DS.Space.m) {
            Image(systemName: available ? "cube" : "questionmark.folder")
                .font(.system(size: 18))
                .frame(width: 24)
                .foregroundStyle(DS.Color.textSecondary.color)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(project.name).font(DS.Font.body).lineLimit(1)
                Text(available ? shortPath : "Not found — \(shortPath)")
                    .font(DS.Font.secondary)
                    .foregroundStyle(DS.Color.textSecondary.color)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }
            Spacer(minLength: DS.Space.s)
            Text(project.lastOpened.formatted(.relative(presentation: .named)))
                .font(DS.Font.secondary)
                .foregroundStyle(DS.Color.textSecondary.color)
        }
        .padding(.vertical, DS.Space.xs)
        .opacity(available ? 1 : 0.6)
        .accessibilityElement(children: .combine)
    }

    private var shortPath: String {
        (project.path as NSString).abbreviatingWithTildeInPath
    }
}

/// The application icon, taken from the bundle: one source for the Dock,
/// the About panel and this window.
struct BrandMark: View {
    var body: some View {
        Image(nsImage: NSApp.applicationIconImage)
            .resizable()
            .interpolation(.high)
            .frame(width: 112, height: 112)
            .accessibilityHidden(true)
    }
}

/// New Project, in two steps like the template chooser of Xcode: choose a
/// template in a grid, then name the project and say where it goes. Going
/// back keeps the choice.
struct NewProjectSheet: View {
    let controller: StudioController
    @Binding var isPresented: Bool
    @State private var chooser: TemplateChooser
    @State private var step = Step.template
    @State private var name = "My Game"
    @State private var location: URL
    @State private var failure: String?
    @FocusState private var gridFocused: Bool

    private enum Step {
        case template, details
    }

    private static let columns = 3

    init(controller: StudioController, isPresented: Binding<Bool>) {
        self.controller = controller
        self._isPresented = isPresented
        _location = State(initialValue: controller.defaultProjectLocation)
        _chooser = State(initialValue: TemplateChooser(templates: controller.templates.templates))
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(step == .template ? "Choose a Template" : "New \(chooser.selected?.title ?? "") Project")
                .font(.title3.weight(.semibold))
                .padding(DS.Space.xl)
            Divider()
            Group {
                switch step {
                case .template: templateGrid
                case .details: details
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            Divider()
            HStack {
                Button("Cancel") { isPresented = false }.keyboardShortcut(.cancelAction)
                Spacer()
                if step == .details {
                    Button("Previous") { step = .template }
                    Button("Create") { create() }
                        .keyboardShortcut(.defaultAction)
                        .disabled(problem != nil)
                } else {
                    Button("Next") { step = .details }
                        .keyboardShortcut(.defaultAction)
                        .disabled(!chooser.canContinue)
                }
            }
            .padding(DS.Space.l)
        }
        // Tall enough for two full rows of cards.
        .frame(width: 720, height: 640)
        .background(DS.Color.window.color)
    }

    // MARK: Step 1

    private var templateGrid: some View {
        ScrollView {
            LazyVGrid(
                columns: Array(repeating: GridItem(.flexible(), spacing: DS.Space.l), count: Self.columns),
                spacing: DS.Space.l
            ) {
                ForEach(chooser.templates) { template in
                    TemplateCard(template: template, isSelected: chooser.selectedID == template.id)
                        .onTapGesture(count: 2) {
                            if chooser.select(template.id) { step = .details }
                        }
                        .onTapGesture { chooser.select(template.id) }
                }
            }
            .padding(DS.Space.xl)
        }
        .focusable()
        .focused($gridFocused)
        .focusEffectDisabled()
        .onMoveCommand { direction in
            switch direction {
            case .left: chooser.move(.left, columns: Self.columns)
            case .right: chooser.move(.right, columns: Self.columns)
            case .up: chooser.move(.up, columns: Self.columns)
            case .down: chooser.move(.down, columns: Self.columns)
            default: break
            }
        }
        .onAppear { gridFocused = true }
        .accessibilityLabel("Templates")
    }

    // MARK: Step 2

    /// Why the project cannot be created, or nil when it can.
    private var problem: String? {
        do {
            let valid = try ProjectCreator.validate(name: name)
            if FileManager.default.fileExists(atPath: location.appendingPathComponent(valid).path) {
                return ProjectError.alreadyExists(location.appendingPathComponent(valid)).errorDescription
            }
            return chooser.canContinue ? nil : "Choose a template."
        } catch {
            return (error as? LocalizedError)?.errorDescription
        }
    }

    private var details: some View {
        VStack(alignment: .leading, spacing: DS.Space.l) {
            if let template = chooser.selected {
                HStack(alignment: .top, spacing: DS.Space.l) {
                    TemplateArtwork(template: template)
                        .frame(width: 200, height: 112)
                        .clipShape(RoundedRectangle(cornerRadius: DS.Radius.control))
                    VStack(alignment: .leading, spacing: DS.Space.xs) {
                        Text(template.title).font(DS.Font.sectionTitle)
                        Text(template.manifest.category.uppercased())
                            .font(DS.Font.secondary)
                            .foregroundStyle(DS.Color.textSecondary.color)
                        Text(template.summary)
                            .font(DS.Font.body)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
            }
            Form {
                TextField("Project Name:", text: $name)
                LabeledContent("Location:") {
                    HStack {
                        Text((location.path as NSString).abbreviatingWithTildeInPath)
                            .lineLimit(1)
                            .truncationMode(.middle)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        Button("Choose…") { chooseLocation() }
                    }
                }
            }
            if let message = failure ?? problem {
                StatusIndicator(.warning, message).fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(DS.Space.xl)
        .onChange(of: name) { failure = nil }
    }

    private func chooseLocation() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.canCreateDirectories = true
        panel.directoryURL = location
        panel.prompt = "Choose"
        panel.message = "Choose where to create the project folder"
        if panel.runModal() == .OK, let url = panel.url {
            location = url
            failure = nil
        }
    }

    private func create() {
        guard let template = chooser.selected else { return }
        do {
            try controller.createProject(name: name, in: location, template: template)
            isPresented = false
        } catch {
            failure = (error as? LocalizedError)?.errorDescription ?? String(describing: error)
        }
    }
}

/// The picture of a template: its real preview, or its symbol.
private struct TemplateArtwork: View {
    let template: ProjectTemplate

    var body: some View {
        ZStack {
            DS.Color.control.color
            if let url = template.previewURL, let image = NSImage(contentsOf: url) {
                Image(nsImage: image)
                    .resizable()
                    .aspectRatio(contentMode: .fill)
            } else {
                Image(systemName: NSImage(systemSymbolName: template.manifest.symbol, accessibilityDescription: nil) != nil ? template.manifest.symbol : "square.dashed")
                    .font(.system(size: 34, weight: .light))
                    .foregroundStyle(DS.Color.textSecondary.color)
            }
        }
        .accessibilityHidden(true)
    }
}

/// One card of the grid. A coming-soon card is dimmed, says so, and cannot be chosen.
private struct TemplateCard: View {
    let template: ProjectTemplate
    let isSelected: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: DS.Space.s) {
            TemplateArtwork(template: template)
                .frame(height: 112)
                .frame(maxWidth: .infinity)
                .clipShape(RoundedRectangle(cornerRadius: DS.Radius.control))
                .overlay(alignment: .topTrailing) {
                    if !template.isAvailable {
                        Text("Coming Soon")
                            .font(DS.Font.secondary.weight(.semibold))
                            .padding(.horizontal, DS.Space.s)
                            .padding(.vertical, 3)
                            .background(.regularMaterial, in: Capsule())
                            .padding(DS.Space.s)
                    }
                }
            Text(template.title).font(DS.Font.sectionTitle)
            Text(template.summary)
                .font(DS.Font.secondary)
                .foregroundStyle(DS.Color.textSecondary.color)
                .lineLimit(2, reservesSpace: true)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(DS.Space.s)
        .background(DS.Color.panel.color, in: RoundedRectangle(cornerRadius: DS.Radius.popover))
        .overlay {
            RoundedRectangle(cornerRadius: DS.Radius.popover)
                .strokeBorder(
                    isSelected ? DS.Color.accent.color : DS.Color.separator.color, lineWidth: isSelected ? 2 : 1)
        }
        .opacity(template.isAvailable ? 1 : 0.55)
        .contentShape(Rectangle())
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(
            "\(template.title), \(template.manifest.category). \(template.summary)\(template.isAvailable ? "" : " Coming soon, not available.")")
        .accessibilityAddTraits(isSelected ? [.isButton, .isSelected] : .isButton)
    }
}
