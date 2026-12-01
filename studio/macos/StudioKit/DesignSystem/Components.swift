import SwiftUI

/// Title bar of a panel.
public struct PanelHeader<Accessory: View>: View {
    private let title: String
    private let accessory: Accessory

    public init(_ title: String, @ViewBuilder accessory: () -> Accessory = { EmptyView() }) {
        self.title = title
        self.accessory = accessory()
    }

    public var body: some View {
        HStack(spacing: DS.Space.s) {
            Text(title)
                .font(DS.Font.panelTitle)
                .foregroundStyle(DS.Color.textSecondary.color)
                .accessibilityAddTraits(.isHeader)
            Spacer(minLength: 0)
            accessory
        }
        .padding(.horizontal, DS.Space.m)
        .frame(height: 28)
    }
}

/// One labelled value. The label column has a fixed width so that rows align.
public struct PropertyRow<Value: View>: View {
    private let label: String
    private let help: String?
    private let value: Value

    /// `help` is one sentence shown when the pointer rests on the label.
    public init(_ label: String, help: String? = nil, @ViewBuilder value: () -> Value) {
        self.label = label
        self.help = help
        self.value = value()
    }

    public var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: DS.Space.s) {
            Text(label)
                .font(DS.Font.body)
                .foregroundStyle(DS.Color.textSecondary.color)
                .lineLimit(1)
                .truncationMode(.tail)
                .frame(width: 100, alignment: .leading)
                .help(help.map { "\(label)\n\($0)" } ?? label)
            value
                .font(DS.Font.body)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(minHeight: DS.Size.row)
        .accessibilityElement(children: .combine)
    }
}

extension PropertyRow where Value == Text {
    /// A read-only text value the user can select and copy.
    public init(_ label: String, text: String) {
        self.init(label) { Text(text) }
    }
}

/// Three numbers on one row, with axis labels. Read-only: editing arrives
/// with the command protocol.
public struct Vector3Value: View {
    private let values: [Double]
    private let unit: String

    public init(_ values: [Double], unit: String = "") {
        self.values = values
        self.unit = unit
    }

    public var body: some View {
        HStack(spacing: DS.Space.s) {
            ForEach(Array(zip(["X", "Y", "Z"], values)), id: \.0) { axis, value in
                HStack(spacing: DS.Space.xs) {
                    Text(axis)
                        .font(DS.Font.secondary)
                        .foregroundStyle(DS.Color.textSecondary.color)
                    Text(DS.formatNumber(value) + unit)
                        .monospacedDigit()
                        .textSelection(.enabled)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel("\(axis) \(DS.formatNumber(value))\(unit)")
            }
        }
    }
}

extension View {
    /// Makes the whole title of a disclosure group, and the empty space
    /// after it, open and close the group: not only its arrow.
    public func togglesDisclosure(_ isExpanded: Binding<Bool>) -> some View {
        frame(maxWidth: .infinity, alignment: .leading)
            .contentShape(Rectangle())
            .onTapGesture { withAnimation(.easeInOut(duration: 0.15)) { isExpanded.wrappedValue.toggle() } }
    }
}

/// Collapsible section of the inspector.
public struct ComponentSection<Content: View>: View {
    private let title: String
    private let systemImage: String
    @State private var isExpanded = true
    private let content: Content

    public init(_ title: String, systemImage: String, @ViewBuilder content: () -> Content) {
        self.title = title
        self.systemImage = systemImage
        self.content = content()
    }

    public var body: some View {
        DisclosureGroup(isExpanded: $isExpanded) {
            VStack(alignment: .leading, spacing: 0) { content }
                .padding(.top, DS.Space.xs)
        } label: {
            Label(title, systemImage: systemImage)
                .font(DS.Font.sectionTitle)
                .togglesDisclosure($isExpanded)
        }
        .padding(.horizontal, DS.Space.m)
        .padding(.vertical, DS.Space.s)
    }
}

/// What a panel shows when it has nothing to show, and why.
public struct EmptyState: View {
    private let title: String
    private let message: String
    private let systemImage: String

    public init(_ title: String, message: String, systemImage: String) {
        self.title = title
        self.message = message
        self.systemImage = systemImage
    }

    public var body: some View {
        VStack(spacing: DS.Space.s) {
            Image(systemName: systemImage)
                .font(.system(size: 28, weight: .light))
                .foregroundStyle(DS.Color.textSecondary.color)
                .accessibilityHidden(true)
            Text(title).font(DS.Font.sectionTitle)
            Text(message)
                .font(DS.Font.secondary)
                .foregroundStyle(DS.Color.textSecondary.color)
                .multilineTextAlignment(.center)
        }
        .padding(DS.Space.l)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .accessibilityElement(children: .combine)
    }
}

/// A state shown with an icon and a text, never with color alone.
public struct StatusIndicator: View {
    public enum Kind: Sendable {
        case ok, warning, error

        var systemImage: String {
            switch self {
            case .ok: "checkmark.circle.fill"
            case .warning: "exclamationmark.triangle.fill"
            case .error: "xmark.octagon.fill"
            }
        }

        var color: Color {
            switch self {
            case .ok: DS.Color.success.color
            case .warning: DS.Color.warning.color
            case .error: DS.Color.error.color
            }
        }
    }

    private let kind: Kind
    private let text: String

    public init(_ kind: Kind, _ text: String) {
        self.kind = kind
        self.text = text
    }

    public var body: some View {
        Label {
            Text(text).font(DS.Font.body).textSelection(.enabled)
        } icon: {
            Image(systemName: kind.systemImage).foregroundStyle(kind.color)
        }
    }
}

/// One measured number in the diagnostics.
public struct DiagnosticRow: View {
    private let label: String
    private let value: String?

    public init(_ label: String, _ value: String?) {
        self.label = label
        self.value = value
    }

    public var body: some View {
        HStack {
            Text(label).font(DS.Font.body).foregroundStyle(DS.Color.textSecondary.color)
            Spacer(minLength: DS.Space.s)
            Text(value ?? "—").font(DS.Font.body).monospacedDigit().textSelection(.enabled)
        }
        .frame(minHeight: DS.Size.row)
        .accessibilityElement(children: .combine)
    }
}

/// Search field with a magnifying glass and a clear button.
public struct SearchField: View {
    private let prompt: String
    @Binding private var text: String

    public init(_ prompt: String, text: Binding<String>) {
        self.prompt = prompt
        self._text = text
    }

    public var body: some View {
        HStack(spacing: DS.Space.xs) {
            Image(systemName: "magnifyingglass")
                .foregroundStyle(DS.Color.textSecondary.color)
                .accessibilityHidden(true)
            TextField(prompt, text: $text)
                .textFieldStyle(.plain)
                .font(DS.Font.body)
            if !text.isEmpty {
                Button {
                    text = ""
                } label: {
                    Image(systemName: "xmark.circle.fill")
                }
                .buttonStyle(.plain)
                .foregroundStyle(DS.Color.textSecondary.color)
                .accessibilityLabel("Clear search")
            }
        }
        .padding(.horizontal, DS.Space.s)
        .frame(height: DS.Size.row)
        .background(DS.Color.control.color, in: RoundedRectangle(cornerRadius: DS.Radius.control))
    }
}
