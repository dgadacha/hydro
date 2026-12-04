import AppKit
import StudioKit
import SwiftUI
import UniformTypeIdentifiers

/// Bottom panel, Assets tab: the files of the project's `assets` folder.
/// Models can be imported and placed in the scene. Images and audio files
/// are listed; nothing uses them yet.
struct AssetsView: View {
    @ObservedObject var model: StudioModel
    let commands: CommandRegistry
    @State private var selection: AssetItem.ID?
    @State private var search = ""
    @State private var isTargeted = false
    @State private var renaming: AssetItem?
    @State private var newPath = ""

    private var items: [AssetItem] {
        let needle = search.trimmingCharacters(in: .whitespaces).lowercased()
        return needle.isEmpty ? model.assets : model.assets.filter { $0.path.lowercased().contains(needle) }
    }

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: DS.Space.s) {
                SearchField("Filter assets", text: $search).frame(maxWidth: 240)
                Spacer(minLength: 0)
                Button {
                    if let item = selected { model.addToScene(item) }
                } label: {
                    Label("Add to Scene", systemImage: "plus.viewfinder")
                }
                .disabled(!placeable(selected))
                .help("Place the selected model or prefab in the scene")
                Button {
                    commands.perform("file.importModel")
                } label: {
                    Label("Import Model…", systemImage: "square.and.arrow.down")
                }
                Button {
                    commands.perform("file.generateAsset")
                } label: {
                    Label("Generate…", systemImage: "sparkles")
                }
                .help("Generate a 3D model with Meshy, from a text prompt")
            }
            .padding(.horizontal, DS.Space.m)
            .padding(.vertical, DS.Space.s)
            Divider()
            // Reported, never repaired: the user decides which file is which.
            if !model.assetProblems.isEmpty {
                VStack(alignment: .leading, spacing: DS.Space.xs) {
                    ForEach(model.assetProblems, id: \.self) { problem in
                        StatusIndicator(.warning, problem).fixedSize(horizontal: false, vertical: true)
                    }
                }
                .padding(.horizontal, DS.Space.m)
                .padding(.vertical, DS.Space.s)
                .frame(maxWidth: .infinity, alignment: .leading)
                Divider()
            }
            if model.assets.isEmpty {
                EmptyState(
                    "No Assets", message: "Import a .glb or .gltf model, or drop one here from the Finder.",
                    systemImage: "shippingbox")
            } else if items.isEmpty {
                EmptyState("No Results", message: "No asset path contains “\(search)”.", systemImage: "magnifyingglass")
            } else {
                List(items, selection: $selection) { item in
                    HStack(spacing: DS.Space.s) {
                        Image(systemName: icon(item.kind))
                            .frame(width: DS.Size.icon)
                            .foregroundStyle(DS.Color.textSecondary.color)
                            .accessibilityHidden(true)
                        Text(item.name).font(DS.Font.body).lineLimit(1)
                        Spacer(minLength: DS.Space.s)
                        Text(item.path)
                            .font(DS.Font.secondary)
                            .foregroundStyle(DS.Color.textSecondary.color)
                            .lineLimit(1)
                            .truncationMode(.head)
                    }
                    .tag(item.id)
                    .accessibilityElement(children: .combine)
                }
                .listStyle(.inset)
                .scrollContentBackground(.hidden)
                .contextMenu(forSelectionType: AssetItem.ID.self) { ids in
                    if let item = model.assets.first(where: { ids.contains($0.id) }) {
                        Button("Add to Scene") { model.addToScene(item) }
                            .disabled(!placeable(item))
                        Button("Rename…") {
                            newPath = item.path
                            renaming = item
                        }
                        Button("Show in Finder") { reveal(item) }
                    }
                } primaryAction: { ids in
                    if let item = model.assets.first(where: { ids.contains($0.id) }), placeable(item) {
                        model.addToScene(item)
                    }
                }
                .accessibilityLabel("Project assets")
            }
        }
        .background(DS.Color.panel.color)
        .alert(
            "Rename Asset", isPresented: Binding(get: { renaming != nil }, set: { if !$0 { renaming = nil } }),
            presenting: renaming
        ) { item in
            TextField("Path in assets", text: $newPath)
            Button("Rename") {
                if model.renameAsset(item, to: newPath) { selection = nil }
            }
            Button("Cancel", role: .cancel) {}
        } message: { _ in
            Text("Type a new name, or a path with folders to move it. Everything that uses it follows.")
        }
        .overlay {
            if isTargeted {
                RoundedRectangle(cornerRadius: DS.Radius.popover)
                    .strokeBorder(DS.Color.accent.color, lineWidth: 2)
                    .padding(DS.Space.xs)
            }
        }
        // Files dropped from the Finder are copied into the project.
        .dropDestination(for: URL.self) { urls, _ in
            let imported = urls.filter(\.isFileURL).compactMap { model.importModel(from: $0) }
            selection = imported.last
            return !imported.isEmpty
        } isTargeted: {
            isTargeted = $0
        }
    }

    private var selected: AssetItem? {
        model.assets.first { $0.id == selection }
    }

    private func placeable(_ item: AssetItem?) -> Bool {
        item?.kind == .model || item?.kind == .prefab
    }

    private func icon(_ kind: AssetItem.Kind) -> String {
        switch kind {
        case .model: "cube.transparent"
        case .prefab: "square.stack.3d.up"
        case .image: "photo"
        case .audio: "waveform"
        case .other: "doc"
        }
    }

    private func reveal(_ item: AssetItem) {
        guard let root = model.projectURL else { return }
        NSWorkspace.shared.activateFileViewerSelecting([
            root.appendingPathComponent(AssetLibrary.folderName).appendingPathComponent(item.path)
        ])
    }
}

/// Bottom panel: Assets, Console and Diagnostics.
struct BottomPanelView: View {
    enum Tab: String, CaseIterable, Identifiable {
        case assets = "Assets"
        case console = "Console"
        case diagnostics = "Diagnostics"
        var id: String { rawValue }
    }

    @ObservedObject var model: StudioModel
    let commands: CommandRegistry
    @AppStorage("bottomPanelTab") private var tab = Tab.assets.rawValue

    var body: some View {
        VStack(spacing: 0) {
            Picker("Panel", selection: $tab) {
                ForEach(Tab.allCases) { Text($0.rawValue).tag($0.rawValue) }
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .fixedSize()
            .padding(.vertical, DS.Space.xs)
            Divider()
            if tab == Tab.diagnostics.rawValue {
                DiagnosticsView(diagnostics: model.diagnostics, model: model)
            } else if tab == Tab.console.rawValue {
                ConsoleView(console: model.console)
            } else {
                AssetsView(model: model, commands: commands)
            }
        }
        .background(DS.Color.panel.color)
    }
}
