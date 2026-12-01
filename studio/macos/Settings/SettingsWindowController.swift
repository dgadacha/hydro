import AppKit
import StudioKit
import SwiftUI

@MainActor
final class SettingsWindowController: NSWindowController {
    init(controller: StudioController) {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 440, height: 170), styleMask: [.titled, .closable],
            backing: .buffered, defer: false)
        window.title = "Settings"
        window.isReleasedWhenClosed = false
        window.tabbingMode = .disallowed
        let host = NSHostingController(rootView: SettingsView(controller: controller))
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

    init(controller: StudioController) {
        self.controller = controller
        _appearance = State(initialValue: controller.preferences.appearance)
        _reopensLastProject = State(initialValue: controller.preferences.reopensLastProject)
    }

    var body: some View {
        Form {
            Picker("Appearance:", selection: $appearance) {
                ForEach(AppearanceMode.allCases) { mode in Text(mode.title).tag(mode) }
            }
            .pickerStyle(.segmented)
            Toggle("Reopen the last project at launch", isOn: $reopensLastProject)
        }
        .padding(DS.Space.xl)
        .frame(width: 440)
        .onChange(of: appearance) { controller.setAppearance(appearance) }
        .onChange(of: reopensLastProject) { controller.preferences.reopensLastProject = reopensLastProject }
        // The View menu can change the appearance while this window is open.
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { _ in
            appearance = controller.preferences.appearance
        }
    }
}
