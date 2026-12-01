import SwiftUI

/// What a numeric field accepts: a finite number, not below `minimum`.
public struct NumberRule: Equatable, Sendable {
    public var minimum: Double?

    public init(minimum: Double? = nil) {
        self.minimum = minimum
    }

    /// The number typed, or the reason it is refused.
    public func check(_ text: String) -> Result<Double, NumberProblem> {
        guard let value = DS.parseNumber(text) else { return .failure(.notANumber) }
        if let minimum, value < minimum { return .failure(.belowMinimum(minimum)) }
        return .success(value)
    }
}

public enum NumberProblem: Error, Equatable, Sendable {
    case notANumber
    case belowMinimum(Double)

    public var message: String {
        switch self {
        case .notANumber: "Type a number."
        case .belowMinimum(let minimum): "The smallest value is \(DS.formatNumber(minimum))."
        }
    }
}

/// A number edited as text. The value is sent when the user presses Return
/// or leaves the field, never while typing. A field that was only visited
/// sends nothing: what is shown is rounded, and writing it back would lose
/// precision. An invalid entry is marked and the old value comes back when
/// the field is left.
public struct NumericField: View {
    private let value: Double?
    private let unit: String
    private let label: String
    private let rule: NumberRule
    private let onCommit: (Double) -> Void

    @State private var text = ""
    @State private var problem: NumberProblem?
    @FocusState private var focused: Bool

    /// `value` nil means the selected objects have different values.
    public init(
        _ label: String, value: Double?, unit: String = "", rule: NumberRule = NumberRule(),
        onCommit: @escaping (Double) -> Void
    ) {
        self.label = label
        self.value = value
        self.unit = unit
        self.rule = rule
        self.onCommit = onCommit
    }

    private var shown: String { value.map(DS.formatNumber) ?? "" }

    public var body: some View {
        HStack(spacing: 2) {
            TextField(value == nil ? "—" : "", text: $text)
                .textFieldStyle(.plain)
                .font(DS.Font.body)
                .monospacedDigit()
                .focused($focused)
                .onSubmit { commit() }
                .accessibilityLabel(label)
                .accessibilityValue(value == nil ? "Mixed values" : shown + unit)
            if !unit.isEmpty {
                Text(unit).font(DS.Font.secondary).foregroundStyle(DS.Color.textSecondary.color)
            }
        }
        .padding(.horizontal, DS.Space.xs)
        .frame(height: 22)
        .background(DS.Color.control.color, in: RoundedRectangle(cornerRadius: DS.Radius.control))
        .overlay {
            RoundedRectangle(cornerRadius: DS.Radius.control)
                .strokeBorder(problem == nil ? Color.clear : DS.Color.error.color, lineWidth: 1.5)
        }
        .help(problem?.message ?? label)
        .onAppear { text = shown }
        .onReceive(NotificationCenter.default.publisher(for: .commitPendingEdits)) { _ in if focused { commit() } }
        .onChange(of: value) { if !focused { text = shown } }
        .onChange(of: focused) {
            if !focused {
                commit()
                // Whatever happened, show the stored value again.
                text = shown
                problem = nil
            }
        }
    }

    private func commit() {
        guard text != shown else {
            problem = nil
            return
        }
        switch rule.check(text) {
        case .success(let number):
            problem = nil
            onCommit(number)
        case .failure(let reason):
            problem = reason
        }
    }
}

/// Three numbers edited as X, Y and Z. Each axis is sent on its own.
public struct Vector3Field: View {
    private let label: String
    private let values: [Double?]
    private let unit: String
    private let rule: NumberRule
    private let onCommit: (Int, Double) -> Void

    /// `values` holds three entries; nil marks an axis with mixed values.
    public init(
        _ label: String, values: [Double?], unit: String = "", rule: NumberRule = NumberRule(),
        onCommit: @escaping (Int, Double) -> Void
    ) {
        self.label = label
        self.values = values
        self.unit = unit
        self.rule = rule
        self.onCommit = onCommit
    }

    public var body: some View {
        HStack(spacing: DS.Space.xs) {
            ForEach(0..<3, id: \.self) { axis in
                HStack(spacing: 3) {
                    Text(["X", "Y", "Z"][axis])
                        .font(DS.Font.secondary)
                        .foregroundStyle(DS.Color.textSecondary.color)
                        .accessibilityHidden(true)
                    NumericField(
                        "\(label) \(["X", "Y", "Z"][axis])", value: values.indices.contains(axis) ? values[axis] : nil,
                        unit: unit, rule: rule
                    ) { onCommit(axis, $0) }
                }
            }
        }
    }
}

/// A line of text sent on Return or when the field is left, if it changed.
extension Notification.Name {
    /// Asks a field being typed in to commit now, before a command that
    /// reads the scene (Play, Save). Posted and handled on the main thread,
    /// so the edit is in the scene when the command runs.
    public static let commitPendingEdits = Notification.Name("HydroCommitPendingEdits")
}

/// Something a menu next to a text field can insert: a label for the menu,
/// and the text added at the end of the field.
public struct TextInsertion: Hashable, Sendable {
    public let label: String
    public let token: String

    public init(label: String, token: String) {
        self.label = label
        self.token = token
    }
}

public struct CommitTextField: View {
    private let label: String
    private let value: String
    private let placeholder: String
    private let font: Font
    private let maxLength: Int?
    /// Offered by a menu after the field; nil: no menu.
    private let insertions: [TextInsertion]?
    private let insertionsHelp: String
    private let onCommit: (String) -> Void

    @State private var text = ""
    @FocusState private var focused: Bool

    /// `maxLength` cuts what is committed to that many characters.
    public init(
        _ label: String, value: String, placeholder: String = "", font: Font = DS.Font.sectionTitle,
        maxLength: Int? = nil, insertions: [TextInsertion]? = nil, insertionsHelp: String = "Insert",
        onCommit: @escaping (String) -> Void
    ) {
        self.label = label
        self.value = value
        self.placeholder = placeholder
        self.font = font
        self.maxLength = maxLength
        self.insertions = insertions
        self.insertionsHelp = insertionsHelp
        self.onCommit = onCommit
    }

    public var body: some View {
        if let insertions {
            HStack(spacing: DS.Space.xs) {
                field
                Menu {
                    if insertions.isEmpty {
                        Text("Nothing to insert").foregroundStyle(DS.Color.textSecondary.color)
                    }
                    ForEach(insertions, id: \.self) { insertion in
                        Button(insertion.label) { insert(insertion.token) }
                    }
                } label: {
                    Image(systemName: "curlybraces")
                }
                .menuStyle(.borderlessButton)
                .menuIndicator(.hidden)
                .fixedSize()
                .help(insertionsHelp)
                .accessibilityLabel(insertionsHelp)
            }
        } else {
            field
        }
    }

    private var field: some View {
        TextField(placeholder, text: $text)
            .textFieldStyle(.plain)
            .font(font)
            .focused($focused)
            .onSubmit { commit() }
            .accessibilityLabel(label)
            .padding(.horizontal, DS.Space.xs)
            .frame(height: 22)
            .background(DS.Color.control.color, in: RoundedRectangle(cornerRadius: DS.Radius.control))
            .onAppear { text = value }
            .onReceive(NotificationCenter.default.publisher(for: .commitPendingEdits)) { _ in if focused { commit() } }
            .onChange(of: value) { if !focused { text = value } }
            .onChange(of: focused) {
                if !focused {
                    commit()
                    text = value
                }
            }
    }

    /// Adds `token` at the end of what is typed, then commits.
    private func insert(_ token: String) {
        text += token
        commit()
    }

    private func commit() {
        var trimmed = text.trimmingCharacters(in: .whitespaces)
        if let maxLength, trimmed.count > maxLength { trimmed = String(trimmed.prefix(maxLength)) }
        if !trimmed.isEmpty, trimmed != value { onCommit(trimmed) }
    }
}
