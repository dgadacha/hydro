import StudioKit
import SwiftUI

/// Right panel: the selected objects, edited property by property. Every
/// change is one command, so the values the user did not touch keep their
/// full precision. With several objects selected, a property they do not
/// share is shown as mixed and an edit applies to all of them.
struct InspectorView: View {
    @ObservedObject var model: StudioModel

    var body: some View {
        VStack(spacing: 0) {
            PanelHeader("Inspector")
            Divider()
            let objects = model.selectedObjects
            if objects.isEmpty {
                EmptyState(
                    "No Selection", message: "Select an object in the scene navigator or in the viewport.",
                    systemImage: "cursorarrow.rays")
            } else {
                if model.edit.isPlaying {
                    StatusIndicator(.warning, "The game is running. Stop it to edit the scene.")
                        .padding(DS.Space.m)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Divider()
                }
                ScrollView {
                    VStack(alignment: .leading, spacing: 0) {
                        InspectorHeader(model: model, objects: objects)
                        Divider()
                        ForEach(sharedComponents(of: objects), id: \.self) { name in
                            ComponentEditor(model: model, live: model.live, objects: objects, name: name)
                            Divider()
                        }
                        AddComponentButton(model: model, objects: objects)
                            .disabled(model.edit.isPlaying)
                        if objects.count == 1, let object = objects.first {
                            Divider()
                            AdvancedSection(object: object)
                        }
                    }
                }
                // A new selection starts with its own field and section states.
                .id(model.selection)
            }
        }
        .background(DS.Color.panel.color)
    }

    /// Components every selected object has, Transform first.
    private func sharedComponents(of objects: [SceneObject]) -> [String] {
        guard let first = objects.first else { return [] }
        return first.componentNames.filter { name in
            // The links are shown under the behavior that announces each event.
            name != model.catalog.bindingsComponent && objects.allSatisfy { $0.components[name] != nil }
        }
    }
}

private struct InspectorHeader: View {
    @ObservedObject var model: StudioModel
    let objects: [SceneObject]

    private func hasChildren(_ object: SceneObject) -> Bool {
        model.snapshot?.scene.objects.contains { $0.parent == object.id } ?? false
    }

    var body: some View {
        HStack(spacing: DS.Space.s) {
            Image(systemName: objects.count == 1 ? objects[0].systemImage(hasChildren: hasChildren(objects[0])) : "square.stack.3d.up")
                .font(.system(size: 18))
                .frame(width: 28, height: 28)
                .foregroundStyle(DS.Color.textSecondary.color)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: DS.Space.xs) {
                if objects.count == 1, let object = objects.first {
                    CommitTextField("Name", value: object.name) { model.rename(object.id, to: $0) }
                    Text(object.kind(hasChildren: hasChildren(object))).font(DS.Font.secondary).foregroundStyle(DS.Color.textSecondary.color)
                } else {
                    Text("\(objects.count) Objects").font(DS.Font.sectionTitle)
                    Text("Changes apply to all of them.")
                        .font(DS.Font.secondary)
                        .foregroundStyle(DS.Color.textSecondary.color)
                }
            }
            Spacer(minLength: 0)
            let active = SharedValue(objects.map { Optional($0.active) })
            Toggle(
                "Active",
                isOn: Binding(get: { active.value ?? false }, set: { model.setActive($0, on: objects.map(\.id)) })
            )
            .toggleStyle(.checkbox)
            .help(active.isMixed ? "Some of the objects are inactive" : "An inactive object is neither drawn nor simulated")
        }
        .padding(DS.Space.m)
    }
}

/// One component of the selection, with a field per property of the catalog.
private struct ComponentEditor: View {
    @ObservedObject var model: StudioModel
    @ObservedObject var live: LiveValuesModel
    let objects: [SceneObject]
    let name: String
    @State private var isExpanded = true

    private var info: ComponentInfo? { model.catalog.component(name) }
    private var title: String { info?.title ?? ComponentPresentation.title(name) }

    var body: some View {
        DisclosureGroup(isExpanded: $isExpanded) {
            VStack(alignment: .leading, spacing: 2) {
                if let info {
                    // What the game is doing with this behavior right now.
                    if model.edit.isPlaying, objects.count == 1, let values = live.values[objects[0].id]?[name] {
                        ForEach(info.live) { item in
                            PropertyRow(item.label) {
                                Text((values.value(at: [item.key])?.display ?? "—") + item.unit)
                                    .monospacedDigit()
                                    .foregroundStyle(DS.Color.textPrimary.color)
                            }
                            .help("Value in the running game")
                        }
                    }
                    Group {
                        ForEach(info.groups) { group in
                            if let section = group.section {
                                // The first section is open, and those the catalog names:
                                // the others wait folded.
                                FieldSection(
                                    title: section,
                                    startsOpen: section == info.groups.compactMap(\.section).first
                                        || info.openSections.contains(section)
                                ) {
                                    fields(group.fields)
                                    ForEach(info.readouts.filter { $0.section == section }) { readout in
                                        ReadoutRow(readout: readout, objects: objects, component: name)
                                    }
                                }
                            } else {
                                fields(group.fields)
                            }
                        }
                    }
                    .disabled(model.edit.isPlaying)
                    // Links are made on one object at a time.
                    if !info.events.isEmpty, objects.count == 1, let container = model.catalog.bindingsComponent {
                        EventsSection(model: model, object: objects[0], info: info, container: container)
                            .disabled(model.edit.isPlaying)
                    }
                } else if objects.count == 1, let value = objects[0].components[name] {
                    // A component the engine does not describe: shown, never lost.
                    ForEach(ComponentPresentation.lines(component: name, value: value)) { line in
                        PropertyRow(line.label) { ReadOnlyValue(value: line.value) }
                    }
                }
            }
            .padding(.top, DS.Space.xs)
        } label: {
            HStack {
                Label(title, systemImage: ComponentPresentation.systemImage(name))
                    .font(DS.Font.sectionTitle)
                    .togglesDisclosure($isExpanded)
                if info?.behavior == true {
                    // Off: the behavior keeps its settings and is absent from the game.
                    let enabled = SharedValue(objects.map { Optional($0.isEnabled(name)) })
                    Toggle(
                        "Enabled",
                        isOn: Binding(
                            get: { enabled.value ?? false },
                            set: {
                                model.setProperty(
                                    component: name, path: ["enabled"], value: .bool($0),
                                    label: $0 ? "Enable \(title)" : "Disable \(title)", on: objects.map(\.id))
                            })
                    )
                    .toggleStyle(.checkbox)
                    .labelsHidden()
                    .disabled(model.edit.isPlaying)
                    .help(enabled.isMixed ? "Enabled on some of the objects" : "Turn this behavior on or off")
                    .accessibilityLabel("\(title) enabled")
                }
                Menu {
                    if let presets = info?.presets,
                        let base = SharedValue(objects.map { $0.components[name]?.value(at: [presets.baseField])?.string }).value
                    {
                        // Back to the values of the preset the settings started from.
                        let current = SharedValue(objects.map { $0.components[name]?.value(at: [presets.field])?.string }).value
                        Button("Reset to \(presets.label(base))") {
                            model.setProperty(
                                component: name, path: [presets.field], value: .string(base),
                                label: "Reset to \(presets.label(base))", on: objects.map(\.id))
                        }
                        // A preset announced as coming soon cannot be chosen again.
                        .disabled(current == base || info?.choiceOption(at: [presets.field], value: base)?.comingSoon == true)
                    }
                    if info != nil {
                        Button("Reset to Defaults") { model.resetComponent(name, on: objects.map(\.id)) }
                    }
                    Button("Remove Component") { model.removeComponent(name, on: objects.map(\.id)) }
                        .disabled(info?.removable == false)
                } label: {
                    Image(systemName: "ellipsis.circle")
                }
                .menuStyle(.borderlessButton)
                .menuIndicator(.hidden)
                .fixedSize()
                .disabled(model.edit.isPlaying)
                .accessibilityLabel("\(title) options")
            }
        }
        .padding(.horizontal, DS.Space.m)
        .padding(.vertical, DS.Space.s)
        .help(info?.description ?? "")
    }
}

extension ComponentEditor {
    @ViewBuilder
    fileprivate func fields(_ fields: [FieldInfo]) -> some View {
        ForEach(fields) { field in
            // A property of a feature that is off is dimmed and keeps its value.
            let matters = field.enabledBy.map { rule in objects.contains { rule.isMet(in: $0.components[name]) } } ?? true
            FieldEditor(model: model, objects: objects, component: name, field: field, base: [])
                .disabled(!matters)
                .opacity(matters ? 1 : 0.45)
        }
    }
}

/// A named group of properties inside a component, folded or not.
private struct FieldSection<Content: View>: View {
    let title: String
    @State private var isExpanded: Bool
    private let content: Content

    init(title: String, startsOpen: Bool, @ViewBuilder content: () -> Content) {
        self.title = title
        _isExpanded = State(initialValue: startsOpen)
        self.content = content()
    }

    var body: some View {
        DisclosureGroup(isExpanded: $isExpanded) {
            VStack(alignment: .leading, spacing: 2) { content }
                .padding(.top, DS.Space.xs)
        } label: {
            Text(title)
                .font(DS.Font.body.weight(.semibold))
                .foregroundStyle(DS.Color.textSecondary.color)
                .togglesDisclosure($isExpanded)
        }
        .padding(.top, DS.Space.xs)
        .accessibilityLabel("\(title) section")
    }
}

/// The events of a behavior, each with the actions linked to it: "when
/// this is collected, add 1 to the score of Game".
private struct EventsSection: View {
    @ObservedObject var model: StudioModel
    let object: SceneObject
    let info: ComponentInfo
    /// Name of the component that holds the links.
    let container: String

    var body: some View {
        let links = object.bindings(in: container).filter { $0.binding.component == info.name }
        FieldSection(title: "Events", startsOpen: !links.isEmpty) {
            ForEach(info.events) { event in
                HStack(spacing: DS.Space.xs) {
                    Text(event.label).font(DS.Font.body)
                    Spacer(minLength: 0)
                    AddLinkMenu(model: model, object: object, source: info, event: event)
                }
                .frame(minHeight: DS.Size.row)
                .help(event.description)
                let sameEvent = links.filter { $0.binding.event == event.id }
                ForEach(Array(sameEvent.enumerated()), id: \.element.id) { position, link in
                    LinkRow(
                        model: model, object: object, link: link, container: container,
                        previous: position > 0 ? sameEvent[position - 1] : nil,
                        next: position + 1 < sameEvent.count ? sameEvent[position + 1] : nil)
                }
            }
        }
    }
}

/// Chooses an object, then one of the actions of its behaviors.
private struct ActionPicker<Label: View>: View {
    @ObservedObject var model: StudioModel
    /// The object that holds the link, listed first.
    let object: SceneObject
    let onPick: (SceneObject, ComponentInfo, SignalInfo) -> Void
    @ViewBuilder let label: () -> Label

    @State private var isOpen = false

    var body: some View {
        Button {
            isOpen = true
        } label: {
            label()
        }
        .buttonStyle(.borderless)
        .popover(isPresented: $isOpen, arrowEdge: .leading) {
            // A view of its own, made each time the window opens: its state
            // starts from the object holding the link.
            ActionPickerContent(model: model, object: object) { target, component, action in
                isOpen = false
                onPick(target, component, action)
            }
        }
    }
}

/// The inside of the action picker: objects on the left, the actions of the
/// chosen one on the right.
private struct ActionPickerContent: View {
    @ObservedObject var model: StudioModel
    let object: SceneObject
    let onPick: (SceneObject, ComponentInfo, SignalInfo) -> Void

    @State private var search = ""
    /// The object whose actions are shown on the right: at first the object
    /// itself, when it can be asked something (a door opens itself).
    @State private var chosen: UUID?

    init(model: StudioModel, object: SceneObject, onPick: @escaping (SceneObject, ComponentInfo, SignalInfo) -> Void) {
        self.model = model
        self.object = object
        self.onPick = onPick
        _chosen = State(initialValue: model.catalog.actions(of: object).isEmpty ? nil : object.id)
    }

    var body: some View { picker }

    private var picker: some View {
        let targets = model.snapshot.map { model.catalog.actionTargets(in: $0, holder: object.id, matching: search) }
        return HStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 0) {
                SearchField("Search objects", text: $search).padding(DS.Space.s)
                Divider()
                if let targets, !targets.isEmpty {
                    ScrollView {
                        LazyVStack(alignment: .leading, spacing: 1) {
                            if let holder = targets.thisObject {
                                heading("This Object")
                                targetRow(holder, indented: false, showsPath: false)
                            }
                            if !targets.behaviors.isEmpty {
                                heading("Behaviors")
                                ForEach(targets.behaviors) { targetRow($0, indented: false, showsPath: true) }
                            }
                            if !targets.all.isEmpty {
                                heading(search.isEmpty ? "All Objects" : "Matching Objects")
                                ForEach(targets.all) { targetRow($0, indented: search.isEmpty, showsPath: !search.isEmpty) }
                            }
                        }
                        .padding(DS.Space.s)
                    }
                } else {
                    EmptyState(
                        "No Object",
                        message: search.isEmpty
                            ? "No object can be asked anything yet." : "No object matches “\(search)”.",
                        systemImage: "scope")
                }
            }
            .frame(width: 260)
            Divider()
            actions.frame(width: 250)
        }
        .frame(height: 400)
    }

    private func heading(_ title: String) -> some View {
        Text(title)
            .font(DS.Font.panelTitle)
            .foregroundStyle(DS.Color.textSecondary.color)
            .padding(.horizontal, DS.Space.xs)
            .padding(.top, DS.Space.s)
    }

    private func targetRow(_ row: ActionTargets.Row, indented: Bool, showsPath: Bool) -> some View {
        ObjectPickRow(row: row, selected: chosen == row.object.id, indented: indented, showsPath: showsPath) {
            chosen = row.object.id
        }
    }

    @ViewBuilder private var actions: some View {
        if let id = chosen, let target = model.snapshot?.object(id) {
            ScrollView {
                VStack(alignment: .leading, spacing: DS.Space.xs) {
                    Text(target.id == object.id ? "\(target.name) (this object)" : target.name)
                        .font(DS.Font.sectionTitle)
                        .lineLimit(1)
                        .padding(.horizontal, DS.Space.xs)
                    ForEach(model.catalog.actions(of: target), id: \.action.id) { item in
                        Button {
                            onPick(target, item.component, item.action)
                        } label: {
                            VStack(alignment: .leading, spacing: 2) {
                                Text("\(item.component.title) › \(item.action.label)").font(DS.Font.body)
                                Text(item.action.description)
                                    .font(DS.Font.secondary)
                                    .foregroundStyle(DS.Color.textSecondary.color)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(DS.Space.xs)
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        .help(item.action.description)
                    }
                }
                .padding(DS.Space.s)
            }
        } else {
            EmptyState("Choose an Object", message: "Its actions appear here.", systemImage: "hand.point.left")
        }
    }
}

/// The "+" of an event: adds a link to an action.
private struct AddLinkMenu: View {
    @ObservedObject var model: StudioModel
    let object: SceneObject
    let source: ComponentInfo
    let event: SignalInfo

    var body: some View {
        ActionPicker(model: model, object: object) { target, component, action in
            model.perform(
                "Link \(event.label)",
                [.addBinding(object.id, .new(from: source.name, event: event.id, to: target.id, component: component, action: action))])
        } label: {
            Image(systemName: "plus.circle")
        }
        .fixedSize()
        .help("Add an action to run when this happens")
        .accessibilityLabel("Add an action to \(event.label)")
    }
}

/// One link: what it asks, its parameters, what is wrong with it if
/// anything, and a button to remove it.
private struct LinkRow: View {
    @ObservedObject var model: StudioModel
    let object: SceneObject
    let link: IndexedLink
    let container: String
    /// The links of the same event just before and after, which run
    /// before and after this one.
    var previous: IndexedLink? = nil
    var next: IndexedLink? = nil

    @State private var hovered = false

    private func move(with other: IndexedLink, _ label: String) {
        model.perform(label, IndexedLink.swap(link, other, of: object.id, in: container))
    }

    var body: some View {
        let binding = link.binding
        let problem = model.snapshot?.bindingProblem(of: object.id, at: link.index)
        let action = model.catalog.component(binding.targetComponent)?.actions.first { $0.id == binding.action }
        VStack(alignment: .leading, spacing: 2) {
            HStack(spacing: DS.Space.xs) {
                // Said with an icon and words, not with color alone.
                Image(systemName: problem == nil ? "arrow.turn.down.right" : "exclamationmark.triangle.fill")
                    .foregroundStyle(problem == nil ? DS.Color.textSecondary.color : DS.Color.warning.color)
                    .accessibilityLabel(problem == nil ? "Runs" : "Will not run")
                // The link itself is a menu: choosing another action replaces
                // this one in place, in one step.
                ActionPicker(model: model, object: object) { target, component, action in
                    model.setProperty(
                        component: container, path: ["links", "\(link.index)"],
                        value: binding.retargeted(to: target.id, component: component, action: action).json,
                        label: "Change Link", on: [object.id])
                } label: {
                    Text(model.catalog.describe(binding, in: model.snapshot))
                        .font(DS.Font.body)
                        .lineLimit(1)
                        .truncationMode(.middle)
                }
                .accessibilityLabel("Change what \(model.catalog.describe(binding, in: model.snapshot)) asks")
                Spacer(minLength: 0)
                // Order: links of one event run from top to bottom.
                if hovered && (previous != nil || next != nil) {
                    Button { if let previous { move(with: previous, "Move Link Up") } } label: {
                        Image(systemName: "chevron.up")
                    }
                    .buttonStyle(.borderless)
                    .disabled(previous == nil)
                    .help("Run this action earlier")
                    .accessibilityLabel("Move up")
                    Button { if let next { move(with: next, "Move Link Down") } } label: {
                        Image(systemName: "chevron.down")
                    }
                    .buttonStyle(.borderless)
                    .disabled(next == nil)
                    .help("Run this action later")
                    .accessibilityLabel("Move down")
                }
                Button {
                    model.perform("Remove Link", [.removeBinding(object.id, index: link.index)])
                } label: {
                    Image(systemName: "minus.circle")
                }
                .buttonStyle(.borderless)
                .help("Remove this link")
                .accessibilityLabel("Remove the link to \(model.catalog.describe(binding, in: model.snapshot))")
            }
            .frame(minHeight: DS.Size.row)
            .help(problem ?? action?.description ?? "")
            .contentShape(Rectangle())
            .onHover { hovered = $0 }
            .contextMenu {
                Button("Move Up") { if let previous { move(with: previous, "Move Link Up") } }
                    .disabled(previous == nil)
                Button("Move Down") { if let next { move(with: next, "Move Link Down") } }
                    .disabled(next == nil)
                Divider()
                Button("Remove Link") { model.perform("Remove Link", [.removeBinding(object.id, index: link.index)]) }
            }
            ForEach(action?.parameters ?? [], id: \.name) { parameter in
                PropertyRow(parameter.label) {
                    NumericField(
                        parameter.label, value: binding.parameters[parameter.name]?.number, unit: "", rule: NumberRule(minimum: nil)
                    ) { value in
                        model.setProperty(
                            component: container, path: ["links", "\(link.index)", "parameters", parameter.name],
                            value: .number(value), label: "Change \(parameter.label)", on: [object.id])
                    }
                }
                .padding(.leading, DS.Space.l)
            }
            if let problem {
                Text(problem)
                    .font(DS.Font.secondary)
                    .foregroundStyle(DS.Color.textSecondary.color)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.leading, DS.Space.l)
            }
        }
    }
}

/// A value computed from the properties above it, read-only.
private struct ReadoutRow: View {
    let readout: ReadoutInfo
    let objects: [SceneObject]
    let component: String

    var body: some View {
        let value = SharedValue(objects.map { readout.value(in: $0.components[component]) })
        PropertyRow(readout.label, help: readout.help) {
            Text(value.value.map { "\(DS.formatNumber(($0 * 100).rounded() / 100)) \(readout.unit)" } ?? "—")
                .monospacedDigit()
                .foregroundStyle(DS.Color.textSecondary.color)
        }
    }
}

/// The control for one property, chosen from its kind in the catalog.
private struct FieldEditor: View {
    @ObservedObject var model: StudioModel
    let objects: [SceneObject]
    let component: String
    let field: FieldInfo
    /// Path of the enclosing value, for the properties of a variant.
    let base: [String]

    private var path: [String] { base + field.path }

    /// Value of the property in each selected object. A property the file
    /// leaves out has the default the engine gives it, from the catalog: a
    /// Transform written without a scale has a scale of 1.
    private func values(at path: [String]) -> [JSONValue?] {
        let fallback = model.catalog.component(component)?.default.value(at: path)
        return objects.map { object in
            guard let data = object.components[component] else { return nil }
            return data.value(at: path) ?? fallback
        }
    }

    private func shared(_ extra: [String] = []) -> SharedValue<JSONValue> {
        SharedValue(values(at: path + extra))
    }

    private func set(_ extra: [String] = [], _ value: JSONValue) {
        model.setProperty(
            component: component, path: path + extra, value: value, label: "Change \(field.label)",
            on: objects.map(\.id))
    }

    var body: some View {
        switch field.kind {
        case .number(let unit, let minimum):
            PropertyRow(field.label, help: field.help) {
                NumericField(field.label, value: shared().value?.number, unit: unit, rule: NumberRule(minimum: minimum)) {
                    set([], .number($0))
                }
            }
        case .angle(let minimum):
            PropertyRow(field.label, help: field.help) {
                NumericField(
                    field.label, value: shared().value?.number.map { rounded($0 * 180 / .pi) }, unit: "°",
                    rule: NumberRule(minimum: minimum ?? 0.001)
                ) { set([], .number($0 * .pi / 180)) }
            }
        case .vector3(let unit):
            PropertyRow(field.label, help: field.help) {
                Vector3Field(
                    field.label, values: (0..<3).map { shared(["\($0)"]).value?.number }, unit: unit
                ) { axis, value in set(["\(axis)"], .number(value)) }
            }
        case .rotationDegrees:
            // The file stores a quaternion: the angles shown are computed from
            // it, and the engine applies a change of one angle to it.
            let angles = objects.map { $0.transform.rotationDegrees }
            PropertyRow(field.label, help: field.help) {
                Vector3Field(
                    field.label, values: (0..<3).map { axis in SharedValue(angles.map { Optional(rounded($0[axis])) }).value },
                    unit: "°"
                ) { axis, value in set(["\(axis)"], .number(value)) }
            }
        case .color(let alpha):
            PropertyRow(field.label, help: field.help) {
                ColorField(label: field.label, components: shared().value?.numbers, alpha: alpha) { components in
                    set([], .array(components.map { .number($0) }))
                }
            }
        case .bool:
            let value = shared()
            PropertyRow(field.label, help: field.help) {
                Toggle(field.label, isOn: Binding(get: { value.value?.bool ?? false }, set: { set([], .bool($0)) }))
                    .labelsHidden()
                    .toggleStyle(.checkbox)
                    .help(value.isMixed ? "Mixed values" : field.label)
            }
        case .choice(let options):
            let current = shared().value?.string
            PropertyRow(field.label, help: field.help) {
                Picker(
                    field.label,
                    selection: Binding(
                        get: { current ?? "" },
                        set: { chosen in
                            // An option announced as coming soon is listed, never chosen.
                            guard options.first(where: { $0.value == chosen })?.comingSoon != true else { return }
                            set([], .string(chosen))
                        })
                ) {
                    if current == nil { Text("—").tag("") }
                    ForEach(options, id: \.value) { option in
                        Text(option.menuTitle).tag(option.value).disabled(option.comingSoon)
                    }
                }
                .labelsHidden()
            }
        case .mesh(let primitives):
            MeshField(model: model, label: field.label, value: shared().value, primitives: primitives) { set([], $0) }
        case .variant(let options):
            let key = SharedValue(values(at: path).map { $0?.object?.keys.first }).value
            PropertyRow(field.label, help: field.help) {
                Picker(
                    field.label,
                    selection: Binding(
                        get: { key ?? "" },
                        set: { chosen in
                            if let option = options.first(where: { $0.key == chosen }) {
                                set([], .object([option.key: option.default]))
                            }
                        })
                ) {
                    if key == nil { Text("—").tag("") }
                    ForEach(options, id: \.key) { Text($0.label).tag($0.key) }
                }
                .labelsHidden()
            }
            if let key, let option = options.first(where: { $0.key == key }) {
                ForEach(option.fields) { inner in
                    FieldEditor(model: model, objects: objects, component: component, field: inner, base: path + [key])
                }
            }
        case .object(let required):
            ObjectField(
                model: model, label: field.label, value: shared(), required: required,
                // An object cannot be its own target.
                excluded: Set(objects.map(\.id))
            ) { set([], $0) }
        case .clip:
            ClipField(
                label: field.label, help: field.help, value: shared(),
                // The model of the Mesh Renderer of the objects, when they share one.
                names: SharedValue(
                    objects.map { $0.components["MeshRenderer"]?.value(at: ["mesh", "model"])?.assetPath }
                ).value.map { model.animations(ofModel: $0) } ?? []
            ) { set([], .string($0)) }
        case .asset(let assetKind, _):
            AssetField(
                model: model, label: field.label, help: field.help, value: shared(),
                kind: AssetItem.Kind(rawValue: assetKind) ?? .other
            ) { set([], .string($0)) }
        case .text(let maxLength, let valuesFrom):
            let value = shared()
            PropertyRow(field.label, help: field.help) {
                CommitTextField(
                    field.label, value: value.value?.string ?? "", placeholder: value.isMixed ? "Mixed" : "",
                    font: DS.Font.body, maxLength: maxLength,
                    insertions: valuesFrom.map { liveInsertions(from: $0) },
                    insertionsHelp: "Insert a value of the source"
                ) { set([], .string($0)) }
            }
        case .liveValue(let objectField):
            LiveValueField(
                model: model, label: field.label, help: field.help, value: shared(),
                sources: sources(chosenIn: objectField)
            ) { set([], .string($0)) }
        case .unknown:
            PropertyRow(field.label, help: field.help) { Text(shared().value?.display ?? "—").textSelection(.enabled) }
        }
    }

    /// For each object edited, the object chosen in `objectField` of this
    /// component, or the object itself.
    private func sources(chosenIn objectField: String) -> [SceneObject] {
        objects.map { object in
            let chosen = object.components[component]?.value(at: base + [objectField])?.string
                .flatMap(UUID.init(uuidString:))
            return chosen.flatMap { model.snapshot?.object($0) } ?? object
        }
    }

    /// The live values every source offers, written `{Component.key}`.
    private func liveInsertions(from objectField: String) -> [TextInsertion] {
        let offered = sources(chosenIn: objectField).map { model.catalog.liveChoices(for: $0.components) }
        return (offered.first ?? [])
            .filter { choice in offered.allSatisfy { $0.contains(choice) } }
            .map { TextInsertion(label: $0.label, token: "{\($0.value)}") }
    }

    /// Angles are compared as shown, so that 90 and 90.00001 are not "mixed".
    private func rounded(_ value: Double) -> Double {
        (value * 1000).rounded() / 1000
    }
}

/// An animation of the model of the object, chosen by its name. A name the
/// model no longer has stays listed, marked.
private struct ClipField: View {
    let label: String
    let help: String?
    let value: SharedValue<JSONValue>
    let names: [String]
    let onCommit: (String) -> Void

    private static let mixed = "\u{1}mixed"

    var body: some View {
        let current = value.value?.string ?? ""
        let isMissing = !current.isEmpty && !names.contains(current)
        PropertyRow(label, help: help) {
            HStack(spacing: DS.Space.xs) {
                Picker(
                    label,
                    selection: Binding(
                        get: { value.isMixed ? Self.mixed : current },
                        set: { chosen in if chosen != Self.mixed { onCommit(chosen) } })
                ) {
                    if value.isMixed { Text("—").tag(Self.mixed) }
                    Text("None").tag("")
                    if isMissing { Text(current).tag(current) }
                    if !names.isEmpty { Divider() }
                    ForEach(names, id: \.self) { Text($0).tag($0) }
                }
                .labelsHidden()
                .disabled(names.isEmpty && current.isEmpty)
                .help(names.isEmpty ? "The model of the Mesh Renderer has no animation." : "")
                if isMissing {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .foregroundStyle(DS.Color.warning.color)
                        .help("The model has no animation with this name.")
                        .accessibilityLabel("Animation not found in the model")
                }
            }
        }
    }
}

/// A file of the project's `assets` folder of one kind, such as a prefab,
/// chosen from a list. A file that is gone stays listed, marked.
private struct AssetField: View {
    @ObservedObject var model: StudioModel
    let label: String
    let help: String?
    let value: SharedValue<JSONValue>
    let kind: AssetItem.Kind
    let onCommit: (String) -> Void

    private static let mixed = "\u{1}mixed"

    var body: some View {
        let choices = model.assets.filter { $0.kind == kind }
        let current = value.value?.assetPath ?? ""
        let isMissing = !current.isEmpty && !choices.contains { $0.path == current }
        PropertyRow(label, help: help) {
            HStack(spacing: DS.Space.xs) {
                Picker(
                    label,
                    selection: Binding(
                        get: { value.isMixed ? Self.mixed : current },
                        set: { chosen in if chosen != Self.mixed { onCommit(chosen) } })
                ) {
                    if value.isMixed { Text("—").tag(Self.mixed) }
                    Text("None").tag("")
                    if isMissing { Text(current).tag(current) }
                    Divider()
                    ForEach(choices) { Text($0.name).tag($0.path) }
                }
                .labelsHidden()
                if isMissing {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .foregroundStyle(DS.Color.warning.color)
                        .help("This file is not in the project's assets anymore.")
                        .accessibilityLabel("File missing")
                }
            }
        }
    }
}

/// A value of the running game, chosen among those the behaviors of the
/// source objects offer. A value they no longer offer stays listed, marked.
private struct LiveValueField: View {
    @ObservedObject var model: StudioModel
    let label: String
    let help: String?
    let value: SharedValue<JSONValue>
    let sources: [SceneObject]
    let onCommit: (String) -> Void

    private static let mixed = "\u{1}mixed"

    var body: some View {
        // Only what every source offers can be shown for all of them.
        let offered = sources.map { model.catalog.liveChoices(for: $0.components) }
        let choices = (offered.first ?? []).filter { choice in offered.allSatisfy { $0.contains(choice) } }
        let current = value.value?.string ?? ""
        let isUnknown = !current.isEmpty && !choices.contains { $0.value == current }
        PropertyRow(label, help: help) {
            HStack(spacing: DS.Space.xs) {
                Picker(
                    label,
                    selection: Binding(
                        get: { value.isMixed ? Self.mixed : current },
                        set: { chosen in if chosen != Self.mixed { onCommit(chosen) } })
                ) {
                    if value.isMixed { Text("—").tag(Self.mixed) }
                    Text("None").tag("")
                    if isUnknown { Text(current).tag(current) }
                    Divider()
                    ForEach(choices, id: \.value) { Text($0.label).tag($0.value) }
                }
                .labelsHidden()
                if isUnknown {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .foregroundStyle(DS.Color.warning.color)
                        .help("The source has no behavior that gives this value. The text shows a dash.")
                        .accessibilityLabel("Value not found on the source")
                }
            }
        }
    }
}

/// A reference to another object of the scene, chosen from a list. A target
/// that was deleted stays visible, marked as missing.
private struct ObjectField: View {
    @ObservedObject var model: StudioModel
    let label: String
    let value: SharedValue<JSONValue>
    let required: Bool
    let excluded: Set<UUID>
    let onCommit: (JSONValue) -> Void

    @State private var isOpen = false
    @State private var search = ""

    var body: some View {
        let currentID = value.value?.string.flatMap(UUID.init(uuidString:))
        let current = currentID.flatMap { model.snapshot?.object($0) }
        let isMissing = currentID != nil && current == nil
        PropertyRow(label) {
            HStack(spacing: DS.Space.xs) {
                Button {
                    search = ""
                    isOpen = true
                } label: {
                    HStack(spacing: DS.Space.xs) {
                        if let current {
                            Image(systemName: current.systemImage).foregroundStyle(DS.Color.textSecondary.color)
                        }
                        Text(value.isMixed ? "—" : isMissing ? "Missing object" : current?.name ?? "None")
                            .lineLimit(1)
                        Spacer(minLength: 0)
                        Image(systemName: "chevron.up.chevron.down")
                            .font(.system(size: 9, weight: .semibold))
                            .foregroundStyle(DS.Color.textSecondary.color)
                    }
                    .padding(.horizontal, DS.Space.xs)
                    .frame(height: 22)
                    .background(DS.Color.control.color, in: RoundedRectangle(cornerRadius: DS.Radius.control))
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel("\(label): \(current?.name ?? "None")")
                .popover(isPresented: $isOpen, arrowEdge: .leading) { picker(currentID: currentID) }
                // Said with an icon and words, not with color alone.
                if isMissing || (required && currentID == nil && !value.isMixed) {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .foregroundStyle(DS.Color.warning.color)
                        .help(isMissing ? "This object was deleted. Choose another one." : "Choose an object: the game cannot start without it.")
                        .accessibilityLabel(isMissing ? "Missing object" : "Required")
                }
            }
        }
    }

    private func picker(currentID: UUID?) -> some View {
        let rows = (model.snapshot?.objectRows ?? []).filter {
            !excluded.contains($0.object.id) && $0.matches(search, catalog: model.catalog)
        }
        return VStack(alignment: .leading, spacing: 0) {
            SearchField("Search objects", text: $search).padding(DS.Space.s)
            Divider()
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 1) {
                    if search.isEmpty {
                        Button {
                            choose(.null)
                        } label: {
                            Label("None", systemImage: "circle.slash")
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .padding(.horizontal, DS.Space.xs)
                                .padding(.vertical, 3)
                                .background(
                                    currentID == nil ? Color.accentColor : Color.clear,
                                    in: RoundedRectangle(cornerRadius: DS.Radius.control))
                                .foregroundStyle(currentID == nil ? Color.white : DS.Color.textPrimary.color)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                    }
                    Text(search.isEmpty ? "All Objects" : "Matching Objects")
                        .font(DS.Font.panelTitle)
                        .foregroundStyle(DS.Color.textSecondary.color)
                        .padding(.horizontal, DS.Space.xs)
                        .padding(.top, DS.Space.s)
                    if rows.isEmpty {
                        Text("No object matches “\(search)”.")
                            .font(DS.Font.secondary)
                            .foregroundStyle(DS.Color.textSecondary.color)
                            .padding(DS.Space.xs)
                    }
                    ForEach(rows) { row in
                        ObjectPickRow(
                            row: row, selected: row.object.id == currentID, indented: search.isEmpty,
                            showsPath: !search.isEmpty
                        ) {
                            choose(.string(row.object.id.uuidString.lowercased()))
                        }
                    }
                }
                .padding(DS.Space.s)
            }
        }
        .frame(width: 280, height: 380)
    }

    private func choose(_ value: JSONValue) {
        isOpen = false
        onCommit(value)
    }
}

/// One object in a picker: its icon, its name, its groups when they help,
/// indented like the object list, drawn selected when it is the one chosen.
private struct ObjectPickRow: View {
    let row: ObjectListRow
    let selected: Bool
    let indented: Bool
    let showsPath: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(spacing: DS.Space.xs) {
                if indented { Spacer().frame(width: CGFloat(row.depth) * 14) }
                Image(systemName: row.object.systemImage(hasChildren: row.hasChildren))
                    .frame(width: DS.Size.icon)
                    .foregroundStyle(selected ? Color.white : DS.Color.textSecondary.color)
                VStack(alignment: .leading, spacing: 0) {
                    Text(row.object.name).font(DS.Font.body).lineLimit(1)
                    if showsPath && !row.path.isEmpty {
                        Text(row.path.joined(separator: " › "))
                            .font(DS.Font.secondary)
                            .foregroundStyle(selected ? Color.white.opacity(0.8) : DS.Color.textSecondary.color)
                            .lineLimit(1)
                    }
                }
                Spacer(minLength: 0)
            }
            .foregroundStyle(selected ? Color.white : DS.Color.textPrimary.color)
            .padding(.horizontal, DS.Space.xs)
            .padding(.vertical, 3)
            .background(
                selected ? Color.accentColor : Color.clear, in: RoundedRectangle(cornerRadius: DS.Radius.control))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}

/// A color swatch that opens the system color picker. Dragging in the picker
/// sends one command when the color settles, not one per movement.
private struct ColorField: View {
    let label: String
    let components: [Double]?
    let alpha: Bool
    let onCommit: ([Double]) -> Void

    @State private var color = Color.white
    @State private var pending: Task<Void, Never>?

    var body: some View {
        HStack(spacing: DS.Space.s) {
            ColorPicker(label, selection: $color, supportsOpacity: alpha)
                .labelsHidden()
            HexField(label: label, components: components, alpha: alpha, onCommit: onCommit)
        }
        .onAppear { color = shown }
        .onChange(of: components) { color = shown }
        .onChange(of: color) {
            guard let picked = NSColor(color).usingColorSpace(.sRGB) else { return }
            var next = [picked.redComponent, picked.greenComponent, picked.blueComponent].map { rounded(Double($0)) }
            if alpha { next.append(rounded(Double(picked.alphaComponent))) }
            guard next != components?.map(rounded) else { return }
            pending?.cancel()
            pending = Task { @MainActor in
                try? await Task.sleep(nanoseconds: 250_000_000)
                if !Task.isCancelled { onCommit(next) }
            }
        }
    }

    private var shown: Color {
        guard let c = components, c.count >= 3 else { return .white }
        return Color(.sRGB, red: c[0], green: c[1], blue: c[2], opacity: c.count > 3 && alpha ? c[3] : 1)
    }

    private func rounded(_ value: Double) -> Double {
        (min(max(value, 0), 1) * 1000).rounded() / 1000
    }

}

/// The hex code of a color, typed directly: Enter, or leaving the field,
/// applies it in one step. A code that is not a color is outlined in red
/// and changes nothing.
private struct HexField: View {
    let label: String
    let components: [Double]?
    let alpha: Bool
    let onCommit: ([Double]) -> Void

    @State private var text = ""
    @State private var invalid = false
    @FocusState private var focused: Bool

    private var shown: String { components.map { ColorHex.format($0, alpha: alpha) } ?? "" }

    var body: some View {
        TextField(components == nil ? "Mixed" : "", text: $text)
            .textFieldStyle(.plain)
            .font(DS.Font.body)
            .monospacedDigit()
            .focused($focused)
            .onSubmit { commit() }
            .padding(.horizontal, DS.Space.xs)
            .frame(width: 96, height: 22)
            .background(DS.Color.control.color, in: RoundedRectangle(cornerRadius: DS.Radius.control))
            .overlay {
                RoundedRectangle(cornerRadius: DS.Radius.control)
                    .strokeBorder(invalid ? DS.Color.error.color : Color.clear, lineWidth: 1.5)
            }
            .help(invalid ? "Type a color as #RRGGBB\(alpha ? " or #RRGGBBAA" : "")." : "\(label) as a hex code")
            .accessibilityLabel("\(label) hex code")
            .onAppear { text = shown }
            .onChange(of: components) { if !focused { text = shown } }
            .onReceive(NotificationCenter.default.publisher(for: .commitPendingEdits)) { _ in if focused { commit() } }
            .onChange(of: focused) {
                if !focused {
                    commit()
                    // Whatever happened, show the stored color again.
                    text = shown
                    invalid = false
                }
            }
    }

    private func commit() {
        let typed = text.trimmingCharacters(in: .whitespaces)
        guard !typed.isEmpty, typed.uppercased() != shown.uppercased() else {
            invalid = false
            return
        }
        let currentAlpha = components.flatMap { $0.count > 3 ? $0[3] : nil } ?? 1
        guard let next = ColorHex.parse(typed, alpha: alpha, currentAlpha: currentAlpha) else {
            invalid = true
            return
        }
        invalid = false
        onCommit(next)
    }
}

/// A primitive shape or one of the project's models.
private struct MeshField: View {
    @ObservedObject var model: StudioModel
    let label: String
    let value: JSONValue?
    let primitives: [ChoiceOption]
    let onCommit: (JSONValue) -> Void

    private var tag: String {
        if let primitive = value?.value(at: ["primitive"])?.string { return "primitive:\(primitive)" }
        if let path = value?.value(at: ["model"])?.assetPath { return "model:\(path)" }
        return ""
    }

    var body: some View {
        let models = model.assets.filter { $0.kind == .model }
        let current = tag
        PropertyRow(label) {
            Picker(
                label,
                selection: Binding(
                    get: { current },
                    set: { chosen in
                        if chosen.hasPrefix("primitive:") {
                            onCommit(.object(["primitive": .string(String(chosen.dropFirst(10)))]))
                        } else if chosen.hasPrefix("model:") {
                            onCommit(.object(["model": .string(String(chosen.dropFirst(6)))]))
                        }
                    })
            ) {
                if current.isEmpty { Text("—").tag("") }
                Section("Shapes") {
                    ForEach(primitives, id: \.value) { Text($0.label).tag("primitive:\($0.value)") }
                }
                if !models.isEmpty || current.hasPrefix("model:") {
                    Section("Models") {
                        ForEach(models) { Text($0.name).tag("model:\($0.path)") }
                        // A model the project no longer has stays selectable, and visible as missing.
                        if current.hasPrefix("model:"), !models.contains(where: { "model:\($0.path)" == current }) {
                            Text("\(String(current.dropFirst(6))) (missing)").tag(current)
                        }
                    }
                }
            }
            .labelsHidden()
        }
    }
}

private struct ReadOnlyValue: View {
    let value: PropertyValue

    var body: some View {
        switch value {
        case .text(let text): Text(text).textSelection(.enabled)
        case .vector(let numbers): Vector3Value(numbers)
        case .color(let components):
            Text(components.map { DS.formatNumber($0) }.joined(separator: ", ")).textSelection(.enabled)
        }
    }
}

/// Opens the list of components the selection does not have yet.
private struct AddComponentButton: View {
    @ObservedObject var model: StudioModel
    let objects: [SceneObject]
    @State private var isOpen = false
    @State private var search = ""

    var body: some View {
        Button {
            search = ""
            isOpen = true
        } label: {
            Label("Add Component", systemImage: "plus").frame(maxWidth: .infinity)
        }
        .controlSize(.large)
        .padding(DS.Space.m)
        .popover(isPresented: $isOpen, arrowEdge: .leading) {
            let present = Set(objects.flatMap { $0.components.keys })
            let groups = model.catalog.addable(to: present, matching: search)
            VStack(alignment: .leading, spacing: 0) {
                SearchField("Search components", text: $search).padding(DS.Space.s)
                Divider()
                if groups.isEmpty {
                    EmptyState(
                        "Nothing to Add",
                        message: search.isEmpty ? "The selection already has every component." : "No component matches “\(search)”.",
                        systemImage: "puzzlepiece.extension")
                } else {
                    ScrollView {
                        VStack(alignment: .leading, spacing: DS.Space.s) {
                            ForEach(groups, id: \.category) { group in
                                Text(group.category)
                                    .font(DS.Font.panelTitle)
                                    .foregroundStyle(DS.Color.textSecondary.color)
                                    .padding(.horizontal, DS.Space.s)
                                ForEach(group.items) { info in
                                    Button {
                                        isOpen = false
                                        model.addComponent(info.name, on: objects.map(\.id))
                                    } label: {
                                        ComponentChoice(info: info, catalog: model.catalog)
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                        }
                        .padding(DS.Space.s)
                    }
                }
            }
            .frame(width: 300, height: 320)
        }
    }
}

private struct ComponentChoice: View {
    let info: ComponentInfo
    let catalog: ComponentCatalog

    var body: some View {
        HStack(alignment: .top, spacing: DS.Space.s) {
            Image(systemName: ComponentPresentation.systemImage(info.name)).frame(width: 20)
            VStack(alignment: .leading, spacing: 2) {
                Text(info.title).font(DS.Font.body)
                Text(detail)
                    .font(DS.Font.secondary)
                    .foregroundStyle(DS.Color.textSecondary.color)
                    .fixedSize(horizontal: false, vertical: true)
            }
            Spacer(minLength: 0)
        }
        .padding(DS.Space.s)
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
    }

    private var detail: String {
        let needs = info.requires.map { catalog.component($0)?.title ?? $0 }
        return needs.isEmpty ? info.description : "\(info.description) Adds \(needs.joined(separator: ", ")) too."
    }
}

/// Identifiers most users never need, folded by default.
private struct AdvancedSection: View {
    let object: SceneObject
    @State private var isExpanded = false

    var body: some View {
        DisclosureGroup(isExpanded: $isExpanded) {
            PropertyRow("UUID") {
                Text(object.id.uuidString.lowercased()).font(DS.Font.mono).textSelection(.enabled)
            }
            .padding(.top, DS.Space.xs)
        } label: {
            Text("Advanced").font(DS.Font.sectionTitle).togglesDisclosure($isExpanded)
        }
        .padding(.horizontal, DS.Space.m)
        .padding(.vertical, DS.Space.s)
    }
}
