import AppKit
import StudioKit
import SwiftUI

/// Generate 3D Asset…: a model made by Meshy from a text prompt, with the
/// user's own key and credits. The window can be closed: the generation
/// goes on and its state comes back when the window is opened again.
@MainActor
final class GenerateAssetWindowController: NSWindowController {
    init(controller: StudioController) {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 460, height: 420), styleMask: [.titled, .closable],
            backing: .buffered, defer: false)
        window.title = "Generate 3D Asset"
        window.isReleasedWhenClosed = false
        window.tabbingMode = .disallowed
        let host = NSHostingController(
            rootView: GenerateAssetView(controller: controller, generation: controller.generation))
        host.sizingOptions = .preferredContentSize
        window.contentViewController = host
        window.center()
        super.init(window: window)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("GenerateAssetWindowController is created in code")
    }

    func show() {
        showWindow(nil)
        window?.makeKeyAndOrderFront(nil)
    }
}

private struct GenerateAssetView: View {
    let controller: StudioController
    @ObservedObject var generation: MeshyGeneration
    @State private var prompt = ""
    @State private var textured = true
    @State private var name = ""
    @State private var message: String?

    private static let promptLimit = 800

    private var cost: Int { MeshyPricing.textPreviewLite + (textured ? MeshyPricing.textRefine2K : 0) }

    var body: some View {
        Form {
            Section("Text to 3D") {
                TextField("Describe the model", text: $prompt, axis: .vertical)
                    .lineLimit(3...6)
                    .disabled(generation.state.isRunning)
                HStack {
                    Toggle("Textures", isOn: $textured).disabled(generation.state.isRunning)
                    Spacer()
                    Text("\(prompt.count) / \(Self.promptLimit)")
                        .font(DS.Font.secondary)
                        .foregroundStyle(
                            prompt.count > Self.promptLimit ? DS.Color.error.color : DS.Color.textSecondary.color)
                        .monospacedDigit()
                }
                LabeledContent("Estimated cost") {
                    Text("\(cost) credits").monospacedDigit()
                }
                .help("Meshy prices read on \(MeshyPricing.readOn). The API gives no estimate: the real cost shows once the task exists.")
            }
            Section("Status") { status }
        }
        .formStyle(.grouped)
        .frame(width: 460)
        .fixedSize(horizontal: false, vertical: true)
        .safeAreaInset(edge: .bottom) {
            HStack {
                if let message {
                    Text(message).font(DS.Font.secondary).foregroundStyle(DS.Color.textSecondary.color).lineLimit(2)
                }
                Spacer()
                if generation.state.isRunning {
                    Button("Stop Following") { generation.cancel() }
                } else {
                    Button("Generate…") { confirmAndStart() }
                        .keyboardShortcut(.defaultAction)
                        .disabled(trimmedPrompt.isEmpty || prompt.count > Self.promptLimit)
                }
            }
            .padding(DS.Space.m)
        }
    }

    private var trimmedPrompt: String { prompt.trimmingCharacters(in: .whitespacesAndNewlines) }

    @ViewBuilder private var status: some View {
        switch generation.state {
        case .idle:
            Text("Nothing generated yet.").foregroundStyle(DS.Color.textSecondary.color)
        case .queued(let position):
            row("Queued", detail: position.map { "\($0) tasks before this one" }, progress: nil)
        case .generating(let progress):
            row("Generating the shape", detail: nil, progress: progress)
        case .texturing(let progress):
            row("Texturing", detail: nil, progress: progress)
        case .downloading:
            row("Downloading", detail: nil, progress: nil)
        case .completed(let file, let report):
            completed(file: file, report: report)
        case .failed(let reason):
            Label(reason, systemImage: "exclamationmark.triangle.fill")
                .foregroundStyle(DS.Color.error.color)
                .fixedSize(horizontal: false, vertical: true)
            taskIDs
        case .cancelled:
            Text("No longer followed. A task already running at Meshy still finishes and its credits are spent.")
                .foregroundStyle(DS.Color.textSecondary.color)
                .fixedSize(horizontal: false, vertical: true)
            taskIDs
        }
    }

    private func row(_ title: String, detail: String?, progress: Int?) -> some View {
        VStack(alignment: .leading, spacing: DS.Space.xs) {
            HStack {
                Text(title)
                Spacer()
                if let progress { Text("\(progress) %").monospacedDigit().foregroundStyle(DS.Color.textSecondary.color) }
            }
            if let progress {
                ProgressView(value: Double(progress), total: 100)
            } else {
                ProgressView().progressViewStyle(.linear)
            }
            if let detail { Text(detail).font(DS.Font.secondary).foregroundStyle(DS.Color.textSecondary.color) }
            taskIDs
        }
    }

    @ViewBuilder private var taskIDs: some View {
        if !generation.taskIDs.isEmpty {
            Text("Meshy task: \(generation.taskIDs.joined(separator: ", "))")
                .font(DS.Font.mono)
                .foregroundStyle(DS.Color.textSecondary.color)
                .textSelection(.enabled)
        }
    }

    @ViewBuilder private func completed(file: URL, report: GLBReport) -> some View {
        LabeledContent("Triangles") { Text("\(report.triangles)").monospacedDigit() }
        if let size = report.size {
            LabeledContent("Size") {
                Text(String(format: "%.2f × %.2f × %.2f m", size.x, size.y, size.z)).monospacedDigit()
            }
        }
        LabeledContent("Textures") {
            Text(report.imageTypes.isEmpty ? "None" : report.imageTypes.joined(separator: ", "))
        }
        if generation.credits > 0 { LabeledContent("Credits spent") { Text("\(generation.credits)").monospacedDigit() } }
        ForEach(report.problems, id: \.self) { problem in
            Label(problem, systemImage: "exclamationmark.triangle.fill")
                .foregroundStyle(DS.Color.warning.color)
                .fixedSize(horizontal: false, vertical: true)
        }
        TextField("Name", text: $name)
            .onAppear { if name.isEmpty { name = suggestedName } }
        HStack {
            Button("Show in Finder") { NSWorkspace.shared.activateFileViewerSelecting([file]) }
            Spacer()
            Button("Import to Assets") { importModel(file) }
                .disabled(!report.isUsable || !controller.hasProject || cleanName.isEmpty)
                .help(report.isUsable ? "Copy the model into the project" : "Hydro cannot show this file yet")
        }
        taskIDs
    }

    private var suggestedName: String {
        let words = trimmedPrompt.split(whereSeparator: { !$0.isLetter && !$0.isNumber }).prefix(4)
        return words.isEmpty ? "Generated Model" : words.joined(separator: " ")
    }

    private var cleanName: String {
        name.replacingOccurrences(of: "/", with: "-").replacingOccurrences(of: ":", with: "-")
            .trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func confirmAndStart() {
        let alert = NSAlert()
        alert.messageText = "Generate with Meshy for about \(cost) credits?"
        alert.informativeText =
            textured
            ? "Two paid requests: the shape (\(MeshyPricing.textPreviewLite) credits), then its textures (\(MeshyPricing.textRefine2K) credits). Prices read on \(MeshyPricing.readOn); Meshy charges what it charges today. A failed task is refunded."
            : "One paid request: the shape, without textures (\(MeshyPricing.textPreviewLite) credits). Prices read on \(MeshyPricing.readOn). A failed task is refunded."
        alert.addButton(withTitle: "Generate")
        alert.addButton(withTitle: "Cancel")
        guard alert.runModal() == .alertFirstButtonReturn else { return }
        message = nil
        name = ""
        generation.start(prompt: trimmedPrompt, textured: textured)
    }

    private func importModel(_ file: URL) {
        let named = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
            .appendingPathComponent("\(cleanName).glb")
        do {
            try FileManager.default.createDirectory(at: named.deletingLastPathComponent(), withIntermediateDirectories: true)
            try FileManager.default.copyItem(at: file, to: named)
            if let path = controller.model.importModel(from: named) {
                message = "Imported as \(path)."
            }
            try? FileManager.default.removeItem(at: named.deletingLastPathComponent())
        } catch {
            message = error.localizedDescription
        }
    }
}
