import AppKit
import StudioKit
import SwiftUI

@MainActor
final class SettingsWindowController: NSWindowController {
    init(controller: StudioController) {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 480, height: 420), styleMask: [.titled, .closable],
            backing: .buffered, defer: false)
        window.title = "Settings"
        window.isReleasedWhenClosed = false
        window.tabbingMode = .disallowed
        let host = NSHostingController(rootView: SettingsView(controller: controller))
        host.sizingOptions = .preferredContentSize
        window.contentViewController = host
        window.center()
        super.init(window: window)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("SettingsWindowController is created in code")
    }

    func show() {
        showWindow(nil)
        window?.makeKeyAndOrderFront(nil)
    }
}

private struct SettingsView: View {
    let controller: StudioController
    @State private var appearance: AppearanceMode
    @State private var reopensLastProject: Bool
    @State private var savesAutomatically: Bool

    init(controller: StudioController) {
        self.controller = controller
        _appearance = State(initialValue: controller.preferences.appearance)
        _reopensLastProject = State(initialValue: controller.preferences.reopensLastProject)
        _savesAutomatically = State(initialValue: controller.preferences.savesAutomatically)
    }

    var body: some View {
        Form {
            Section("General") {
                Picker("Appearance:", selection: $appearance) {
                    ForEach(AppearanceMode.allCases) { mode in Text(mode.title).tag(mode) }
                }
                .pickerStyle(.segmented)
                Toggle("Reopen the last project at launch", isOn: $reopensLastProject)
                Toggle("Save changes automatically", isOn: $savesAutomatically)
            }
            Section("Integrations") {
                MeshySettings(store: controller.apiKeyStore)
            }
        }
        .formStyle(.grouped)
        .frame(width: 480)
        .fixedSize(horizontal: false, vertical: true)
        .onChange(of: appearance) { controller.setAppearance(appearance) }
        .onChange(of: reopensLastProject) { controller.preferences.reopensLastProject = reopensLastProject }
        .onChange(of: savesAutomatically) { controller.preferences.savesAutomatically = savesAutomatically }
        // The View menu can change the appearance while this window is open.
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { _ in
            appearance = controller.preferences.appearance
        }
    }
}

/// The Meshy key: kept in the Keychain only, shown on demand, tested by
/// reading the credit balance (a free request).
private struct MeshySettings: View {
    let store: APIKeyStore

    private enum Status: Equatable {
        case notConfigured, configured, testing, valid(Int), failed(String)
    }

    @State private var saved = false
    @State private var draft = ""
    @State private var revealed = false
    @State private var editing = false
    @State private var status: Status = .notConfigured

    var body: some View {
        VStack(alignment: .leading, spacing: DS.Space.s) {
            HStack {
                Label("Meshy", systemImage: "cube.transparent").font(DS.Font.body.weight(.semibold))
                Spacer()
                statusView
            }
            if !saved || editing {
                HStack(spacing: DS.Space.xs) {
                    Group {
                        if revealed {
                            TextField("API key", text: $draft, prompt: Text("Paste your Meshy API key"))
                        } else {
                            SecureField("API key", text: $draft, prompt: Text("Paste your Meshy API key"))
                        }
                    }
                    .textFieldStyle(.roundedBorder)
                    .labelsHidden()
                    Button {
                        revealed.toggle()
                    } label: {
                        Image(systemName: revealed ? "eye.slash" : "eye")
                    }
                    .buttonStyle(.borderless)
                    .help(revealed ? "Hide the key" : "Show the key")
                    .accessibilityLabel(revealed ? "Hide the key" : "Show the key")
                }
                HStack {
                    Button("Save") { save() }
                        .keyboardShortcut(.defaultAction)
                        .disabled(draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    if editing { Button("Cancel") { stopEditing() } }
                }
            } else {
                HStack {
                    Button("Test Connection") { test() }.disabled(status == .testing)
                    Button("Replace…") { editing = true }
                    Button("Remove", role: .destructive) { remove() }
                }
            }
            Text(
                "Generation uses your own Meshy credits. The key stays in the macOS Keychain; it is never written in a project or an exported game. The Meshy API needs a paid plan."
            )
            .font(DS.Font.secondary)
            .foregroundStyle(DS.Color.textSecondary.color)
            .fixedSize(horizontal: false, vertical: true)
            Link("How to get a Meshy API key", destination: MeshyClient.keyHelpURL).font(DS.Font.secondary)
        }
        .onAppear(perform: load)
    }

    @ViewBuilder private var statusView: some View {
        switch status {
        case .notConfigured:
            Label("Not configured", systemImage: "circle.dashed").foregroundStyle(DS.Color.textSecondary.color)
        case .configured:
            Label("Configured", systemImage: "key").foregroundStyle(DS.Color.textSecondary.color)
        case .testing:
            ProgressView().controlSize(.small)
        case .valid(let credits):
            Label("Connected, \(credits) credits", systemImage: "checkmark.circle.fill")
                .foregroundStyle(DS.Color.success.color)
        case .failed(let message):
            Label("Failed", systemImage: "exclamationmark.triangle.fill")
                .foregroundStyle(DS.Color.error.color)
                .help(message)
        }
    }

    private func load() {
        do {
            saved = try store.read()?.isEmpty == false
            status = saved ? .configured : .notConfigured
        } catch {
            status = .failed(error.localizedDescription)
        }
    }

    private func save() {
        let key = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        do {
            try store.save(key)
            saved = true
            stopEditing()
            test()
        } catch {
            status = .failed(error.localizedDescription)
        }
    }

    private func stopEditing() {
        draft = ""
        revealed = false
        editing = false
    }

    private func remove() {
        do {
            try store.delete()
            saved = false
            status = .notConfigured
        } catch {
            status = .failed(error.localizedDescription)
        }
    }

    private func test() {
        status = .testing
        let store = store
        Task {
            do {
                guard let key = try store.read() else { return status = .notConfigured }
                status = .valid(try await MeshyClient(key: key).balance())
            } catch {
                status = .failed(error.localizedDescription)
            }
        }
    }
}
