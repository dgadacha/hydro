import EngineBridge
import StudioKit
import SwiftUI

/// Bottom panel, Console tab: what happens in the game, in order. The events
/// of the behaviors, and the warnings and errors of the engine, with the
/// game time.
struct ConsoleView: View {
    @ObservedObject var console: ConsoleModel

    enum Filter: String, CaseIterable, Identifiable {
        case all = "All"
        case events = "Events"
        case problems = "Warnings and Errors"
        var id: String { rawValue }
    }

    @State private var filter = Filter.all
    @State private var search = ""

    private var shown: [ConsoleEntry] {
        let needle = search.trimmingCharacters(in: .whitespaces).lowercased()
        return console.entries.filter { entry in
            let kept =
                switch filter {
                case .all: true
                case .events: entry.level == .event
                case .problems: entry.level != .event
                }
            return kept && (needle.isEmpty || entry.text.lowercased().contains(needle))
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: DS.Space.s) {
                SearchField("Filter messages", text: $search).frame(maxWidth: 240)
                Picker("Show", selection: $filter) {
                    ForEach(Filter.allCases) { Text($0.rawValue).tag($0) }
                }
                .labelsHidden()
                .fixedSize()
                Spacer(minLength: 0)
                Button {
                    console.hideAll()
                } label: {
                    Label("Clear", systemImage: "trash")
                }
                .disabled(console.entries.isEmpty)
                .help("Empty the list. What happens next still appears.")
            }
            .padding(.horizontal, DS.Space.m)
            .padding(.vertical, DS.Space.s)
            Divider()
            if console.entries.isEmpty {
                EmptyState(
                    "Nothing Yet",
                    message: "Press Play: the events of the game and the warnings of the engine appear here, in order.",
                    systemImage: "text.alignleft")
            } else if shown.isEmpty {
                EmptyState("No Results", message: "No message matches.", systemImage: "magnifyingglass")
            } else {
                ScrollViewReader { reader in
                    List(shown) { entry in
                        ConsoleRow(entry: entry).id(entry.id)
                    }
                    .listStyle(.inset)
                    .scrollContentBackground(.hidden)
                    // The newest stays in view.
                    .onChange(of: console.entries.last?.id) {
                        if let last = shown.last?.id { reader.scrollTo(last, anchor: .bottom) }
                    }
                    .onAppear {
                        if let last = shown.last?.id { reader.scrollTo(last, anchor: .bottom) }
                    }
                }
                .accessibilityLabel("Game console")
            }
        }
        .background(DS.Color.panel.color)
    }
}

private struct ConsoleRow: View {
    let entry: ConsoleEntry

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: DS.Space.s) {
            Text(String(format: "%.1f s", entry.time))
                .font(DS.Font.secondary.monospacedDigit())
                .foregroundStyle(DS.Color.textSecondary.color)
                .frame(width: 56, alignment: .trailing)
            Image(systemName: icon)
                .foregroundStyle(color)
                .frame(width: DS.Size.icon)
                .accessibilityLabel(entry.level.rawValue.capitalized)
            Text(entry.text)
                .font(DS.Font.body)
                .textSelection(.enabled)
                .lineLimit(3)
        }
        .accessibilityElement(children: .combine)
    }

    private var icon: String {
        switch entry.level {
        case .event: "bolt.horizontal"
        case .warning: "exclamationmark.triangle.fill"
        case .error: "xmark.octagon.fill"
        }
    }

    private var color: Color {
        switch entry.level {
        case .event: DS.Color.textSecondary.color
        case .warning: DS.Color.warning.color
        case .error: DS.Color.error.color
        }
    }
}
