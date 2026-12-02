import StudioKit
import SwiftUI

/// Left panel: the objects of the scene as a hierarchy. Selection is shared
/// with the viewport and the inspector. Every change goes through a command.
struct SceneNavigatorView: View {
    @ObservedObject var model: StudioModel
    let commands: CommandRegistry
    @State private var search = ""
    @State private var collapsed: Set<UUID> = []
    @State private var isRootTargeted = false

    var body: some View {
        VStack(spacing: 0) {
            PanelHeader(model.snapshot?.scene.name ?? "Scene") {
                Menu {
                    ForEach(ObjectPreset.all) { preset in
                        Button {
                            model.create(preset)
                        } label: {
                            Label(preset.title, systemImage: preset.systemImage)
                        }
                    }
                } label: {
                    Image(systemName: "plus")
                }
                .menuStyle(.borderlessButton)
                .menuIndicator(.hidden)
                .fixedSize()
                .help("Add an object to the scene")
                .accessibilityLabel("Add object")
            }
            SearchField("Filter objects", text: $search)
                .padding(.horizontal, DS.Space.s)
                .padding(.bottom, DS.Space.s)
            Divider()
            content
        }
        .background(DS.Color.panel.color)
    }

    @ViewBuilder private var content: some View {
        if let snapshot = model.snapshot {
            let roots = snapshot.roots(matching: search)
            if snapshot.scene.objects.isEmpty {
                EmptyState(
                    "Empty Scene", message: "Add an object with the + button above or from the Object menu.",
                    systemImage: "square.dashed")
            } else if roots.isEmpty {
                EmptyState("No Results", message: "No object name contains “\(search)”.", systemImage: "magnifyingglass")
            } else {
                List(selection: Binding(get: { model.selectionSet }, set: { model.selectionSet = $0 })) {
                    NodeRows(
                        model: model, nodes: roots, collapsed: $collapsed, forceExpanded: !search.isEmpty)
                }
                .listStyle(.sidebar)
                .scrollContentBackground(.hidden)
                .environment(\.defaultMinListRowHeight, DS.Size.row)
                .accessibilityLabel("Scene objects")
                .contextMenu(forSelectionType: UUID.self) { ids in
                    contextMenu(for: ids)
                } primaryAction: { ids in
                    // Double-click: look at the object.
                    if !ids.isEmpty { commands.perform("object.focus") }
                }
                .onDeleteCommand { commands.perform("edit.delete") }
                // Dropping on the empty part of the list moves to the root.
                .dropDestination(for: String.self) { items, _ in
                    model.reparent(items.compactMap(UUID.init(uuidString:)), to: nil)
                    return true
                } isTargeted: {
                    isRootTargeted = $0
                }
                .overlay(alignment: .bottom) {
                    if isRootTargeted {
                        Text("Move to the root of the scene")
                            .font(DS.Font.secondary)
                            .padding(DS.Space.s)
                            .background(.regularMaterial, in: Capsule())
                            .padding(DS.Space.s)
                    }
                }
            }
        } else {
            EmptyState("No Scene", message: "Open a project to see its scene.", systemImage: "square.dashed")
        }
    }

    /// Commands for the rows under the pointer, or for the scene when the
    /// pointer is on the empty part of the list.
    @ViewBuilder private func contextMenu(for ids: Set<UUID>) -> some View {
        if ids.isEmpty {
            ForEach(ObjectPreset.all) { preset in
                Button("New \(preset.title)") { model.create(preset) }
            }
        } else {
            commandButton("object.newChild")
            commandButton("object.group")
            Divider()
            commandButton("object.createPrefab")
            commandButton("object.updatePrefab")
            Divider()
            commandButton("object.rename")
            commandButton("edit.duplicate")
            commandButton("edit.delete")
            Divider()
            commandButton("object.moveToRoot")
            commandButton("object.moveUp")
            commandButton("object.moveDown")
            Divider()
            commandButton("object.toggleActive")
            commandButton("object.dropToGround")
            commandButton("object.focus")
        }
    }

    @ViewBuilder private func commandButton(_ id: String) -> some View {
        if let command = commands.command(id) {
            Button(command.title()) { commands.perform(id) }.disabled(!command.isEnabled())
        }
    }
}

/// Rows of one level of the hierarchy. Groups are open unless the user closed them.
private struct NodeRows: View {
    @ObservedObject var model: StudioModel
    let nodes: [SceneNode]
    @Binding var collapsed: Set<UUID>
    let forceExpanded: Bool

    var body: some View {
        ForEach(nodes) { node in
            if let children = node.children {
                DisclosureGroup(isExpanded: expansion(of: node.id)) {
                    NodeRows(model: model, nodes: children, collapsed: $collapsed, forceExpanded: forceExpanded)
                } label: {
                    ObjectRow(model: model, object: node.object, hasChildren: true)
                }
                .tag(node.id)
            } else {
                ObjectRow(model: model, object: node.object).tag(node.id)
            }
        }
    }

    private func expansion(of id: UUID) -> Binding<Bool> {
        Binding(
            get: { forceExpanded || !collapsed.contains(id) },
            set: { isExpanded in
                if isExpanded { collapsed.remove(id) } else { collapsed.insert(id) }
            })
    }
}

private struct ObjectRow: View {
    @ObservedObject var model: StudioModel
    let object: SceneObject
    var hasChildren = false
    @State private var name = ""
    @State private var isTargeted = false
    @FocusState private var nameFocused: Bool

    var body: some View {
        HStack(spacing: DS.Space.s) {
            Image(systemName: object.systemImage(hasChildren: hasChildren))
                .frame(width: DS.Size.icon)
                .foregroundStyle(DS.Color.textSecondary.color)
                .accessibilityHidden(true)
            if model.renamingID == object.id {
                TextField("Name", text: $name)
                    .textFieldStyle(.plain)
                    .font(DS.Font.body)
                    .focused($nameFocused)
                    .onSubmit { finishRenaming(commit: true) }
                    .onExitCommand { finishRenaming(commit: false) }
                    .onAppear {
                        name = object.name
                        nameFocused = true
                    }
                    .onChange(of: nameFocused) { if !nameFocused { finishRenaming(commit: true) } }
            } else {
                Text(object.name)
                    .font(DS.Font.body)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }
            Spacer(minLength: 0)
            if !object.active {
                Image(systemName: "eye.slash")
                    .foregroundStyle(DS.Color.textSecondary.color)
                    .help("Inactive")
                    .accessibilityHidden(true)
            }
        }
        .opacity(object.active ? 1 : 0.6)
        .background(
            isTargeted ? DS.Color.accentSubtle.color : .clear,
            in: RoundedRectangle(cornerRadius: DS.Radius.control)
        )
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(object.name), \(object.kind(hasChildren: hasChildren))\(object.active ? "" : ", inactive")")
        // Drag carries every selected object when the row is part of the selection.
        .draggable(object.id.uuidString)
        .dropDestination(for: String.self) { items, _ in
            var ids = items.compactMap(UUID.init(uuidString:))
            if ids.contains(where: model.selection.contains) { ids = model.selection }
            model.reparent(ids, to: object.id)
            return true
        } isTargeted: {
            isTargeted = $0
        }
    }

    private func finishRenaming(commit: Bool) {
        guard model.renamingID == object.id else { return }
        model.renamingID = nil
        if commit { model.rename(object.id, to: name) }
    }
}
