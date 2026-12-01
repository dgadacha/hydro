import AppKit
import StudioKit

/// `--project <folder>` opens a project; `--self-test <report.json>` runs the automated checks.
struct LaunchOptions {
    var project: URL?
    var selfTestReport: URL?

    init(arguments: [String]) {
        var iterator = arguments.dropFirst().makeIterator()
        while let argument = iterator.next() {
            switch argument {
            case "--project":
                project = iterator.next().map { URL(fileURLWithPath: $0) }
            case "--self-test":
                selfTestReport = iterator.next().map { URL(fileURLWithPath: $0) }
            default:
                break  // AppKit passes its own arguments
            }
        }
    }
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private var controller: StudioController?
    private var selfTest: SelfTest?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let options = LaunchOptions(arguments: CommandLine.arguments)

        // The self-test must not read or change the user's recents and layouts.
        let defaults: UserDefaults
        if options.selfTestReport != nil {
            let suite = "com.deedoolabs.d2o.studio.selftest"
            UserDefaults.standard.removePersistentDomain(forName: suite)
            defaults = UserDefaults(suiteName: suite) ?? .standard
        } else {
            defaults = .standard
            // Once: the settings of D2O Studio, the former public name.
            let copied = PreferenceMigration.run(
                from: UserDefaults.standard.persistentDomain(forName: PreferenceMigration.legacyDomain), into: defaults)
            if !copied.isEmpty { NSLog("Hydro Studio: settings taken over from D2O Studio: %@", copied.joined(separator: ", ")) }
        }

        // The self-test never touches the Keychain of the user.
        let keyStore: APIKeyStore = options.selfTestReport != nil ? InMemoryKeyStore() : KeychainKeyStore.meshy
        let controller = StudioController(
            defaults: defaults, templatesDirectory: Self.templatesDirectory(), apiKeyStore: keyStore)
        self.controller = controller
        controller.installMenu()

        // Needed when the binary is started outside of its bundle (tests, CI).
        NSApp.setActivationPolicy(.regular)
        NSApp.activate()

        if let project = options.project {
            if !controller.openProject(at: project, reportingErrors: options.selfTestReport == nil) {
                controller.showWelcome()
            }
        } else {
            controller.showInitialWindow()
        }
        if let report = options.selfTestReport {
            let test = SelfTest(controller: controller, reportURL: report)
            selfTest = test
            test.run()
        }
    }

    /// Templates ship inside the application. A binary run from the build
    /// folder finds them in the repository instead.
    private static func templatesDirectory() -> URL? {
        if let bundled = Bundle.main.resourceURL?.appendingPathComponent("Templates"),
            FileManager.default.fileExists(atPath: bundled.path)
        {
            return bundled
        }
        return ProcessInfo.processInfo.environment["D2O_REPO_ROOT"].map {
            URL(fileURLWithPath: $0).appendingPathComponent("templates")
        }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool { true }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        controller?.confirmLosingChanges() == false ? .terminateCancel : .terminateNow
    }

    func applicationWillTerminate(_ notification: Notification) {
        controller?.prepareToTerminate()
    }

    func application(_ sender: NSApplication, openFile filename: String) -> Bool {
        controller?.openProject(at: URL(fileURLWithPath: filename)) ?? false
    }
}

let application = NSApplication.shared
let delegate = AppDelegate()
application.delegate = delegate
application.run()
