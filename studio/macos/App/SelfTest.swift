import AppKit
import EngineBridge
import QuartzCore
import StudioKit

/// Automated check of the native viewport integration, run with
/// `--self-test <report.json>`. It drives the real window and exits with a
/// failing code if a check fails. What it cannot see (how the picture looks
/// on screen, trackpad feel, a second display) is listed in docs/STATUS.md.
@MainActor
final class SelfTest {
    struct Check: Codable {
        let name: String
        let passed: Bool
        let detail: String
    }

    struct Report: Codable {
        var checks: [Check] = []
        var measurements: [String: Double] = [:]
        var notes: [String] = []
    }

    private let controller: StudioController
    private var model: StudioModel { controller.model }
    private let reportURL: URL
    private var report = Report()

    /// The Third Person and Top Down templates are set aside (Coming Soon)
    /// while First Person is being validated. Their checks are kept here, off.
    /// To bring them back: turn this on and set `"availability": "available"`
    /// in their template.json.
    private static let setAsideTemplateChecks = false

    init(controller: StudioController, reportURL: URL) {
        self.controller = controller
        controller.presentsAlerts = false
        // The checks drive saving and the unsaved-changes question by hand.
        controller.preferences.savesAutomatically = false
        self.reportURL = reportURL
    }

    func run() {
        Task { @MainActor in
            await execute()
            finish()
        }
    }

    // MARK: Helpers

    private func check(_ name: String, _ passed: Bool, _ detail: String = "") {
        report.checks.append(Check(name: name, passed: passed, detail: detail))
        print("SELFTEST \(passed ? "PASS" : "FAIL") \(name)\(detail.isEmpty ? "" : " — \(detail)")")
        fflush(stdout)  // a reader following the run sees each line as it happens
    }

    private func pause(_ seconds: Double) async {
        try? await Task.sleep(nanoseconds: UInt64(seconds * 1_000_000_000))
    }

    private func waitUntil(_ timeout: Double, _ condition: () -> Bool) async -> Bool {
        let deadline = Date().addingTimeInterval(timeout)
        while Date() < deadline {
            if condition() { return true }
            await pause(0.05)
        }
        return condition()
    }

    private func ticks() -> UInt64 {
        (try? model.session?.stats())?.ticks ?? 0
    }

    /// Resident memory the system charges to this process, in MiB.
    private func footprintMiB() -> Double {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
        let result = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return result == KERN_SUCCESS ? Double(info.phys_footprint) / 1_048_576 : -1
    }

    /// The layer, the view and the engine must agree on the drawable.
    private func verifyGeometry(_ label: String) {
        guard let view = model.viewport, let window = view.window, let layer = view.metalLayer,
            let expected = view.backingSize, let stats = try? model.session?.stats()
        else {
            check("geometry \(label)", false, "viewport, window or engine missing")
            return
        }
        let drawable = layer.drawableSize
        let agrees =
            layer.contentsScale == window.backingScaleFactor
            && UInt32(drawable.width) == expected.widthPx && UInt32(drawable.height) == expected.heightPx
            && stats.viewportWidthPx == expected.widthPx && stats.viewportHeightPx == expected.heightPx
            && layer.frame.size == view.bounds.size
        check(
            "geometry \(label)", agrees,
            "view \(Int(view.bounds.width))x\(Int(view.bounds.height)) pt @\(window.backingScaleFactor)x, "
                + "expected \(expected.widthPx)x\(expected.heightPx) px, layer \(Int(drawable.width))x\(Int(drawable.height)), "
                + "engine \(stats.viewportWidthPx)x\(stats.viewportHeightPx)")
    }

    /// Number of different colors on a 32 x 32 grid of the picture. A blank or
    /// single-color frame gives 1.
    private func distinctColors(in url: URL) -> Int {
        guard let data = try? Data(contentsOf: url), let bitmap = NSBitmapImageRep(data: data) else { return 0 }
        var seen = Set<UInt32>()
        for row in 0..<32 {
            for column in 0..<32 {
                let x = (bitmap.pixelsWide - 1) * column / 31
                let y = (bitmap.pixelsHigh - 1) * row / 31
                guard let color = bitmap.colorAt(x: x, y: y) else { continue }
                let r = UInt32(color.redComponent * 255), g = UInt32(color.greenComponent * 255)
                let b = UInt32(color.blueComponent * 255)
                seen.insert(r << 16 | g << 8 | b)
            }
        }
        return seen.count
    }

    private func mouseEvent(_ type: NSEvent.EventType, _ view: NSView, x: CGFloat, y: CGFloat) -> NSEvent? {
        guard let window = view.window else { return nil }
        return NSEvent.mouseEvent(
            with: type, location: view.convert(CGPoint(x: x, y: y), to: nil), modifierFlags: [],
            timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, eventNumber: 0, clickCount: 1, pressure: 1)
    }

    // MARK: Scenario

    private func execute() async {
        guard model.session != nil else {
            check("project opened", false, controller.lastReportedError ?? "pass --project <folder>")
            return
        }
        check("project opened", true)

        guard await waitUntil(5, { model.viewport?.isAttached == true }),
            let view = model.viewport, let window = view.window, let session = model.session
        else {
            check("viewport attached", false, model.errorMessage ?? "the view never attached")
            return
        }
        check("viewport attached", true)

        // macOS does not present frames for a window it considers hidden, and
        // the engine then skips drawing. Bring the window forward first.
        let visibleAtLaunch = window.occlusionState.contains(.visible)
        window.orderFrontRegardless()
        NSApp.activate(ignoringOtherApps: true)
        await pause(0.5)
        check(
            "window is visible on screen", window.occlusionState.contains(.visible),
            "visible at launch: \(visibleAtLaunch), key: \(window.isKeyWindow), screen: \(window.screen?.localizedName ?? "none")"
                + (window.occlusionState.contains(.visible) ? "" : " — unlock the screen and keep the window uncovered, then run again"))
        let ticking = await waitUntil(5) { ticks() >= 60 }
        check("engine ticks from the display link", ticking, "\(ticks()) ticks")
        check(
            "backing layer is the CAMetalLayer the engine draws into",
            view.metalLayer != nil && view.layer === view.metalLayer
                && (view.layer?.sublayers ?? []).allSatisfy { sublayer in
                    !(sublayer is CAMetalLayer) && view.subviews.contains { $0.layer === sublayer }
                },
            "sublayers: \(view.layer?.sublayers?.count ?? 0), all from the labels over the picture")
        verifyGeometry("at launch")

        // Window resizes, including the minimum size.
        for (width, height) in [(1100, 700), (1440, 900), (1024, 640), (1300, 820)] {
            window.setContentSize(NSSize(width: width, height: height))
            await pause(0.4)
            verifyGeometry("after resize to \(width)x\(height)")
        }

        // Continuous resize: one new size per frame, as a drag would produce.
        let beforeDrag = ticks()
        for step in 0..<60 {
            window.setContentSize(NSSize(width: 1040 + step * 6, height: 650 + step * 3))
            await pause(1.0 / 60.0)
        }
        await pause(0.3)
        verifyGeometry("after a 60-step continuous resize")
        check("engine kept drawing during the continuous resize", ticks() > beforeDrag + 30, "\(ticks() - beforeDrag) ticks")

        // Pointer input through the AppKit event handlers.
        if let before = try? session.cameraState(),
            let down = mouseEvent(.leftMouseDown, view, x: 200, y: 200),
            let drag = mouseEvent(.leftMouseDragged, view, x: 320, y: 150),
            let up = mouseEvent(.leftMouseUp, view, x: 320, y: 150)
        {
            view.mouseDown(with: down)
            check("a click gives the viewport keyboard focus", window.firstResponder === view)
            view.mouseDragged(with: drag)
            view.mouseUp(with: up)
            await pause(0.15)
            let after = (try? session.cameraState()) ?? before
            // 120 pt right and 50 pt up at 0.006 rad per point.
            let yawOK = abs((after.yaw - before.yaw) - (-0.72)) < 0.001
            let pitchOK = abs((after.pitch - before.pitch) - (-0.30)) < 0.001
            check(
                "drag orbits the camera by the expected angle", yawOK && pitchOK,
                String(format: "yaw %+.3f, pitch %+.3f", after.yaw - before.yaw, after.pitch - before.pitch))

            if let cgScroll = CGEvent(
                scrollWheelEvent2Source: nil, units: .pixel, wheelCount: 1, wheel1: 60, wheel2: 0, wheel3: 0),
                let scroll = NSEvent(cgEvent: cgScroll)
            {
                view.scrollWheel(with: scroll)
                await pause(0.15)
                let zoomed = (try? session.cameraState()) ?? after
                check(
                    "scroll zooms the camera", zoomed.distance < after.distance,
                    String(format: "distance %.3f -> %.3f", after.distance, zoomed.distance))
            } else {
                check("scroll zooms the camera", false, "could not build a scroll event")
            }
        } else {
            check("drag orbits the camera by the expected angle", false, "could not build mouse events")
        }

        // Picture of what the engine presented.
        let picture = reportURL.deletingLastPathComponent().appendingPathComponent("studio-viewport.png")
        try? FileManager.default.removeItem(at: picture)
        do {
            try session.requestScreenshot(to: picture)
            let written = await waitUntil(5) { FileManager.default.fileExists(atPath: picture.path) }
            await pause(0.2)
            let image = NSImage(contentsOf: picture)?.representations.first
            let expected = view.backingSize
            let colors = distinctColors(in: picture)
            check(
                "viewport picture shows a lit scene, not a blank frame", colors >= 24,
                "\(colors) distinct colors on a 32x32 sample grid; \(windowState(window))")
            check(
                "viewport picture has the drawable's size",
                written && image?.pixelsWide == Int(expected?.widthPx ?? 0) && image?.pixelsHigh == Int(expected?.heightPx ?? 0),
                "\(image?.pixelsWide ?? 0)x\(image?.pixelsHigh ?? 0) at \(picture.path)")
        } catch {
            check("viewport picture has the drawable's size", false, "\(error)")
        }

        // Detach and attach the surface repeatedly, watching memory.
        await pause(0.5)
        let memoryBefore = footprintMiB()
        var cyclesOK = true
        let cycles = Int(ProcessInfo.processInfo.environment["D2O_SELFTEST_CYCLES"] ?? "") ?? 20
        for cycle in 0..<cycles {
            if cycle > 0, cycle % 20 == 0 {
                print(String(format: "SELFTEST cycle %d footprint %.1f MiB", cycle, footprintMiB()))
            }
            view.detach()
            cyclesOK = cyclesOK && !view.isAttached && (try? session.stats().viewportAttached) == false
            view.reattach()
            cyclesOK = cyclesOK && view.isAttached
            await pause(0.1)
        }
        await pause(0.5)
        let memoryAfter = footprintMiB()
        report.measurements["footprint_before_cycles_mib"] = memoryBefore
        report.measurements["footprint_after_20_cycles_mib"] = memoryAfter
        check("\(cycles) detach/attach cycles", cyclesOK && view.lastError == nil, view.lastError ?? "")
        // Footprint readings move by about 20 MiB from one second to the next
        // (GPU allocations are released lazily). A leak of one surface per cycle
        // would be far above 5 %.
        check(
            "memory stable across the cycles (under 5 % growth)", memoryAfter < memoryBefore * 1.05,
            String(format: "%.1f -> %.1f MiB", memoryBefore, memoryAfter))
        verifyGeometry("after the detach/attach cycles")

        // Close the project and open it again: a new engine session and a new view.
        let project = session.projectRoot
        var reopenFailures: [String] = []
        for round in 1...3 {
            let oldView = model.viewport
            controller.closeProject()
            await pause(0.3)
            if oldView?.isAttached == true { reopenFailures.append("round \(round): old view still attached") }
            controller.openProject(at: project)
            let attached = await waitUntil(5) { model.viewport.map { $0 !== oldView && $0.isAttached } ?? false }
            if !attached { reopenFailures.append("round \(round): new view did not attach") }
            let start = ticks()
            let ticking = await waitUntil(3) { ticks() > start + 20 }
            if !ticking { reopenFailures.append("round \(round): no ticks") }
        }
        check(
            "project closed and reopened 3 times", reopenFailures.isEmpty && model.errorMessage == nil,
            (reopenFailures + [model.errorMessage ?? ""]).joined(separator: " "))
        report.measurements["footprint_after_3_reopens_mib"] = footprintMiB()
        verifyGeometry("after reopening the project")

        await shellChecks(project: project)
        await editingChecks(original: project)
        await playChecks(original: project)
        await firstPersonChecks(original: project)
        if Self.setAsideTemplateChecks {
            await followCameraChecks(original: project)
        } else {
            report.notes.append("Third Person and Top Down checks are off: those templates are Coming Soon.")
        }
        await linkChecks(original: project)
        await interfaceChecks(original: project)

        guard let liveView = model.viewport, let liveWindow = liveView.window else { return }

        // Minimise and restore.
        liveWindow.miniaturize(nil)
        await pause(1.5)
        let hiddenStart = ticks()
        await pause(0.5)
        report.measurements["ticks_per_second_while_minimised"] = Double(ticks() - hiddenStart) * 2
        liveWindow.deminiaturize(nil)
        await pause(1.5)
        let restoredStart = ticks()
        let resumed = await waitUntil(3) { ticks() > restoredStart + 20 }
        check("drawing resumes after minimise", resumed && liveView.lastError == nil, liveView.lastError ?? "")
        verifyGeometry("after minimise and restore")

        // Full screen and back.
        liveWindow.toggleFullScreen(nil)
        await pause(2.5)
        check("window entered full screen", liveWindow.styleMask.contains(.fullScreen))
        verifyGeometry("in full screen")
        liveWindow.toggleFullScreen(nil)
        await pause(2.5)
        check("window left full screen", !liveWindow.styleMask.contains(.fullScreen))
        verifyGeometry("after leaving full screen")

        // Steady-state cost of a frame on the main thread.
        await pause(0.5)
        let steadyStart = ticks()
        await pause(4)  // more than the 240 ticks the engine keeps, at 60 Hz
        let steadyTicks = Double(ticks() - steadyStart)
        let refresh = Double(liveWindow.screen?.maximumFramesPerSecond ?? 60)
        report.measurements["display_refresh_hz"] = refresh
        report.measurements["ticks_per_second"] = steadyTicks / 4
        if let stats = try? model.session?.stats() {
            report.measurements["tick_ms_p50"] = Double(stats.tickMsP50)
            report.measurements["tick_ms_p95"] = Double(stats.tickMsP95)
            report.measurements["tick_ms_max"] = Double(stats.tickMsMax)
            report.measurements["drawable_width_px"] = Double(stats.viewportWidthPx)
            report.measurements["drawable_height_px"] = Double(stats.viewportHeightPx)
            check(
                "frame cost p95 leaves half the frame to the UI", Double(stats.tickMsP95) < 500 / refresh,
                String(format: "p50 %.2f ms, p95 %.2f ms, max %.2f ms, budget %.2f ms", stats.tickMsP50, stats.tickMsP95, stats.tickMsMax, 1000 / refresh))
        }
        check(
            "engine ticks at the display rate", steadyTicks / 4 > refresh * 0.9,
            String(format: "%.1f ticks/s on a %.0f Hz display", steadyTicks / 4, refresh))
        report.measurements["footprint_end_mib"] = footprintMiB()
        check("no engine error during the run", liveView.lastError == nil && model.errorMessage == nil, model.errorMessage ?? "")
    }

    /// Draws a window's content into a PNG next to the report, for a human to
    /// look at, title bar included. The Metal viewport stays blank in it: its
    /// pixels live on the GPU.
    private func savePicture(of window: NSWindow?, named name: String) {
        guard let window, let frameView = window.contentView?.superview ?? window.contentView,
            let layer = frameView.layer
        else { return }
        let scale = window.backingScaleFactor
        let width = Int(frameView.bounds.width * scale), height = Int(frameView.bounds.height * scale)
        guard width > 0, height > 0,
            let context = CGContext(
                data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return }
        context.scaleBy(x: scale, y: scale)
        // The presentation layer holds what is on screen, animations included.
        (layer.presentation() ?? layer).render(in: context)
        guard let image = context.makeImage() else { return }
        let url = reportURL.deletingLastPathComponent().appendingPathComponent(name)
        try? NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])?.write(to: url)
    }

    /// What decides whether macOS presents frames for a window: said next to
    /// every picture check, to tell a rendering bug from a hidden window.
    private func windowState(_ window: NSWindow?) -> String {
        guard let window else { return "no window" }
        return "window visible: \(window.occlusionState.contains(.visible)), key: \(window.isKeyWindow), "
            + "Studio active: \(NSApp.isActive), screen: \(window.screen?.localizedName ?? "none")"
    }

    // MARK: Shell

    private func menuItems(_ menu: NSMenu?) -> [NSMenuItem] {
        (menu?.items ?? []).flatMap { [$0] + menuItems($0.submenu) }
    }

    /// Panels, commands, menus, palette, appearance, layout and project
    /// life cycle, driven through the same commands the user triggers.
    private func shellChecks(project: URL) async {
        guard let split = controller.workspace?.split, let view = model.viewport, let window = view.window,
            let snapshot = model.snapshot, let stats = try? model.session?.stats()
        else {
            check("workspace is ready for the shell checks", false)
            return
        }
        let commands = controller.commands

        // The palette and the keyboard focus need Studio to be the active application.
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        let active = await waitUntil(3) { NSApp.isActive && window.isKeyWindow }
        check(
            "Studio is the active application", active,
            active ? "" : "another application took the focus — leave the Mac alone during the self-test")

        // The inspector is built from the engine's catalog: it must decode.
        let catalog = model.catalog
        check(
            "the engine's catalog decodes: components, behaviors and object references",
            catalog.components.count >= 10 && catalog.component("Score")?.behavior == true
                && catalog.component("FirstPersonCamera")?.fields.first?.kind == .object(required: true)
                && catalog.component("Score")?.stableID == "hydro.score" && catalog.component("Transform")?.behavior == false,
            "\(catalog.components.map(\.name))")

        // Scene model read from the engine.
        check(
            "navigator model lists the engine's objects",
            !snapshot.scene.objects.isEmpty && snapshot.scene.objects.count == stats.objects
                && snapshot.revision == (try? model.session?.editorState())?.sceneRevision,
            "\(snapshot.scene.objects.count) objects, engine reports \(stats.objects)")
        if let first = snapshot.scene.objects.first {
            model.select(ordered: [first.id])
            await pause(0.1)
            check("selecting an object feeds the inspector", model.primaryObject?.id == first.id, first.name)
        }
        check(
            "window shows the project and the scene", window.title == snapshot.project.name
                && window.subtitle == snapshot.scene.name, "\(window.title) — \(window.subtitle)")

        // Smallest window: every panel keeps its minimum and nothing overlaps.
        window.setContentSize(
            NSSize(width: WorkspaceLayout.windowMinimum.width, height: WorkspaceLayout.windowMinimum.height))
        await pause(0.5)
        let navigator = split.thickness(.navigator), inspector = split.thickness(.inspector)
        let drawer = split.thickness(.drawer)
        check(
            "panels keep their minimum sizes at 1024x640, without overlap",
            navigator >= WorkspaceLayout.navigatorRange.lowerBound
                && inspector >= WorkspaceLayout.inspectorRange.lowerBound
                && drawer >= WorkspaceLayout.drawerRange.lowerBound
                && view.bounds.width >= WorkspaceLayout.viewportMinimum.width
                && view.bounds.height >= WorkspaceLayout.viewportMinimum.height
                && navigator + inspector + view.bounds.width <= WorkspaceLayout.windowMinimum.width
                && drawer + view.bounds.height <= split.view.bounds.height,
            "navigator \(Int(navigator)), viewport \(Int(view.bounds.width))x\(Int(view.bounds.height)), inspector \(Int(inspector)), bottom \(Int(drawer))")
        verifyGeometry("at the minimum window size with every panel open")

        // Each panel hides and comes back through its command.
        let attachCount = view.attachCount
        var toggleFailures: [String] = []
        for (panel, id) in [
            (WorkspacePanel.navigator, "view.toggleNavigator"), (.inspector, "view.toggleInspector"),
            (.drawer, "view.toggleDrawer"),
        ] {
            let sizeBefore = split.thickness(panel)
            let viewportBefore = view.bounds.size
            let titleBefore = commands.command(id)?.title() ?? ""
            commands.perform(id)
            await pause(0.5)
            let grew = panel == .drawer ? view.bounds.height > viewportBefore.height : view.bounds.width > viewportBefore.width
            if split.isVisible(panel) || split.thickness(panel) != 0 || !grew { toggleFailures.append("\(panel.title) did not hide") }
            if commands.command(id)?.title() == titleBefore || !titleBefore.hasPrefix("Hide") {
                toggleFailures.append("\(panel.title) title did not change")
            }
            commands.perform(id)
            await pause(0.5)
            if !split.isVisible(panel) || abs(split.thickness(panel) - sizeBefore) > 1 || view.bounds.size != viewportBefore {
                toggleFailures.append("\(panel.title) came back at \(Int(split.thickness(panel))) instead of \(Int(sizeBefore))")
            }
        }
        check("each panel hides and returns at its size", toggleFailures.isEmpty, toggleFailures.joined(separator: "; "))
        check(
            "hiding panels never recreates the viewport surface",
            view.attachCount == attachCount && view === model.viewport && view.isAttached,
            "\(view.attachCount) surface(s)")
        verifyGeometry("after toggling the panels")

        // Menus are built from the registry.
        let items = menuItems(NSApp.mainMenu)
        let inMenus = Set(items.compactMap { $0.representedObject as? String })
        let registered = Set(commands.commands.map(\.id))
        check(
            "every command has a menu item and every menu command exists", inMenus == registered,
            "missing \(registered.subtracting(inMenus).sorted()), unknown \(inMenus.subtracting(registered).sorted())")

        // The public name is Hydro; D2O stays the internal code name and must not show.
        let titles = items.map(\.title) + [NSApp.mainMenu?.items.first?.submenu?.title ?? ""]
        let bundleName = Bundle.main.object(forInfoDictionaryKey: "CFBundleName") as? String
        check(
            "the app shows the name Hydro Studio and never D2O",
            bundleName == "Hydro Studio" && titles.contains("About Hydro Studio") && titles.contains("Quit Hydro Studio")
                && !titles.contains { $0.contains("D2O") },
            "bundle name \(bundleName ?? "none"), titles with D2O: \(titles.filter { $0.contains("D2O") })")
        // No accent of its own: Studio follows the accent chosen in System
        // Settings, blue by default, like every native Mac app.
        let declared = Bundle.main.object(forInfoDictionaryKey: "NSAccentColorName") as? String
        check(
            "the app follows the accent chosen in macOS and declares none of its own",
            declared == nil && NSColor(named: "AccentColor") == nil && DS.Color.accent.nsColor == NSColor.controlAccentColor,
            "declared accent: \(declared ?? "none")")
        let keys = items.filter { !$0.keyEquivalent.isEmpty }
            .map { "\($0.keyEquivalentModifierMask.rawValue)+\($0.keyEquivalent)" }
        check("no two menu items share a shortcut", Set(keys).count == keys.count, "\(keys.count) shortcuts")
        let closeItem = items.first { $0.representedObject as? String == "file.closeProject" }
        check(
            "menu enabling follows the command", closeItem.map { controller.dispatcher.validateMenuItem($0) } == true)

        // Command palette.
        let palette = controller.palette
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        _ = await waitUntil(3) { NSApp.isActive && window.isKeyWindow }
        let activeForPalette = NSApp.isActive
        commands.perform("view.commandPalette")
        await pause(0.4)
        let opened = palette.isOpen
        palette.model.query = "insp"
        await pause(0.2)
        savePicture(of: palette.window, named: "studio-palette.png")
        let firstResult = palette.model.results.first?.id
        palette.runSelection()
        await pause(0.5)
        check(
            "palette finds and runs a command", opened && firstResult == "view.toggleInspector" && !palette.isOpen
                && !split.isVisible(.inspector),
            "opened: \(opened), Studio active: \(activeForPalette), first result for “insp”: \(firstResult ?? "none")")
        // Back to a known state whatever happened above.
        split.setVisible(.inspector, true, animated: false)
        await pause(0.3)
        if let target = snapshot.scene.objects.last {
            commands.perform("view.commandPalette")
            await pause(0.3)
            palette.model.query = target.name
            let found = palette.model.results.first { $0.kind == .object }
            palette.model.selectedIndex = palette.model.results.firstIndex { $0.id == found?.id } ?? 0
            palette.runSelection()
            await pause(0.2)
            check("palette jumps to a scene object", model.selection == [target.id], target.name)
        }
        commands.perform("view.commandPalette")
        await pause(0.3)
        palette.model.query = "zzzzqqq"
        let emptyResults = palette.model.results.isEmpty
        palette.close()
        check("palette shows no result for nonsense and closes", emptyResults && !palette.isOpen)

        // Appearance.
        func isDark() -> Bool { window.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua }
        commands.perform("view.appearance.dark")
        await pause(0.3)
        let dark = isDark()
        savePicture(of: window, named: "studio-workspace-dark.png")
        commands.perform("view.appearance.light")
        await pause(0.3)
        let light = !isDark()
        savePicture(of: window, named: "studio-workspace-light.png")
        // Increase Contrast, forced in Studio only: the user's settings stay as they are.
        for (name, file) in [
            (NSAppearance.Name.accessibilityHighContrastDarkAqua, "studio-workspace-high-contrast-dark.png"),
            (.accessibilityHighContrastAqua, "studio-workspace-high-contrast-light.png"),
        ] {
            NSApp.appearance = NSAppearance(named: name)
            await pause(0.3)
            savePicture(of: window, named: file)
        }
        commands.perform("view.appearance.system")
        await pause(0.2)
        check("appearance switches between dark, light and system", dark && light && NSApp.appearance == nil)

        // Keyboard: Tab leaves the viewport and comes back to it.
        window.makeFirstResponder(view)
        var stops: [ObjectIdentifier] = []
        var chain: [String] = []
        var returned = false
        var current: NSView = view
        for _ in 0..<24 {
            // What the Tab key does: move on from the control that has the focus.
            window.selectKeyView(following: current)
            guard let responder = window.firstResponder as? NSView else { break }
            // A text field edits through a shared field editor: the field is its delegate.
            let owner = ((responder as? NSText)?.delegate as? NSView) ?? responder
            if owner === view {
                returned = true
                break
            }
            stops.append(ObjectIdentifier(owner))
            chain.append(String(describing: type(of: owner)))
            current = owner
        }
        check(
            "Tab moves the keyboard focus out of the viewport and back", returned && !stops.isEmpty,
            "\(Set(stops).count) other stop(s), chain: \(chain.prefix(6))")
        window.makeFirstResponder(view)

        // Layout is restored for the project.
        window.setContentSize(NSSize(width: 1300, height: 820))
        await pause(0.3)
        split.splitView.setPosition(260, ofDividerAt: 0)
        if split.isVisible(.inspector) { commands.perform("view.toggleInspector") }
        await pause(0.5)
        controller.closeProject()
        await pause(0.4)
        check(
            "closing the project shows Welcome with the project in the recents",
            controller.isWelcomeVisible && controller.workspace == nil && !controller.hasProject
                && controller.recents.first?.path == project.standardizedFileURL.path
                && !commands.isEnabled("file.closeProject"),
            controller.recents.first?.path ?? "no recent")
        let welcomeWindow = NSApp.windows.first { $0.title.hasPrefix("Welcome") }
        check("the Welcome window greets with Hydro Studio", welcomeWindow?.title == "Welcome to Hydro Studio", welcomeWindow?.title ?? "none")
        savePicture(of: welcomeWindow, named: "studio-welcome.png")
        commands.perform("file.newProject")
        await pause(0.8)
        savePicture(of: welcomeWindow?.attachedSheet, named: "studio-new-project.png")
        check("New Project opens its sheet on the Welcome window", welcomeWindow?.attachedSheet != nil)
        controller.welcomeModel.isCreatingProject = false
        await pause(0.6)
        commands.perform("app.settings")
        await pause(0.4)
        let settingsWindow = NSApp.windows.first { $0.title == "Settings" && $0.isVisible }
        savePicture(of: settingsWindow, named: "studio-settings.png")
        check("Settings opens its window", settingsWindow != nil)
        settingsWindow?.close()
        controller.openProject(at: project)
        _ = await waitUntil(5) { model.viewport?.isAttached == true }
        await pause(0.5)
        // Generate 3D Asset opens without a key and sends nothing on its own.
        commands.perform("file.generateAsset")
        await pause(0.5)
        let generator = NSApp.windows.first { $0.title == "Generate 3D Asset" && $0.isVisible }
        savePicture(of: generator, named: "studio-generate-asset.png")
        check(
            "Generate 3D Asset opens its window, idle, with no key in the self-test",
            generator != nil && controller.generation.state == .idle && (try? controller.apiKeyStore.read()) == nil)
        generator?.close()
        controller.workspace?.window?.makeKeyAndOrderFront(nil)
        await pause(0.3)
        if let restored = controller.workspace?.split {
            check(
                "panel layout is restored when the project reopens",
                !restored.isVisible(.inspector) && abs(restored.thickness(.navigator) - 260) <= 1
                    && restored.isVisible(.drawer) && !controller.isWelcomeVisible,
                "navigator \(Int(restored.thickness(.navigator))) pt, inspector visible: \(restored.isVisible(.inspector))")
            commands.perform("view.toggleInspector")
            await pause(0.5)
        } else {
            check("panel layout is restored when the project reopens", false, "no workspace")
        }

        // A folder that is not a project: readable reason, nothing changes.
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-selftest-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }
        let refused = !controller.openProject(at: scratch)
        check(
            "a folder without project.json is refused and the open project stays",
            refused && (controller.lastReportedError ?? "").contains("no project.json")
                && model.projectURL == project.standardizedFileURL && model.viewport?.isAttached == true,
            controller.lastReportedError ?? "")

        // A project whose scene the engine refuses, while another is open:
        // Studio must come back to Welcome, not end up with no window.
        let broken = scratch.appendingPathComponent("Broken")
        try? FileManager.default.createDirectory(at: broken.appendingPathComponent("scenes"), withIntermediateDirectories: true)
        try? #"{"schemaVersion":1,"name":"Broken","mainScene":"scenes/Main.scene.json"}"#
            .write(to: broken.appendingPathComponent("project.json"), atomically: true, encoding: .utf8)
        try? "{ not a scene".write(
            to: broken.appendingPathComponent("scenes/Main.scene.json"), atomically: true, encoding: .utf8)
        let brokenRefused = !controller.openProject(at: broken)
        await pause(0.5)
        check(
            "a project with a broken scene is refused and Welcome comes back",
            brokenRefused && !controller.hasProject && controller.isWelcomeVisible && controller.workspace == nil
                && !(controller.lastReportedError ?? "").isEmpty,
            controller.lastReportedError ?? "")
        controller.openProject(at: project)
        _ = await waitUntil(5) { model.viewport?.isAttached == true }
        await pause(0.3)

        // Closing the window the way the user does (red button, ⌘W).
        controller.workspace?.window?.performClose(nil)
        await pause(0.6)
        check(
            "closing the project window closes the project and shows Welcome",
            !controller.hasProject && controller.workspace == nil && controller.isWelcomeVisible
                && NSApp.windows.contains { $0.isVisible })
        controller.openProject(at: project)
        _ = await waitUntil(5) { model.viewport?.isAttached == true }
        await pause(0.3)

        // Templates shipped inside the application.
        let library = controller.templates
        check(
            "bundled templates are valid: Empty 3D and First Person available, the four others announced only",
            library.issues.isEmpty && library.available.map(\.id) == ["empty-3d", "first-person"]
                && library.templates.filter { !$0.isAvailable }.map(\.id)
                    == ["third-person", "top-down", "platformer", "isometric"],
            "available: \(library.available.map(\.id)), coming soon: \(library.templates.filter { !$0.isAvailable }.map(\.id)), issues: \(library.issues.map(\.reason))")

        // New project from the bundled template.
        guard let template = controller.templates.available.first else {
            check("a project is created from a bundled template and opens", false, "no template in the application")
            return
        }
        do {
            // With the sheet open, as when the user presses Create.
            commands.perform("file.newProject")
            await pause(0.8)
            let sheetWasOpen = controller.welcomeHasSheet
            let creationStart = CFAbsoluteTimeGetCurrent()
            try controller.createProject(name: "Self Test Game", in: scratch, template: template)
            report.measurements["project_creation_ms"] = (CFAbsoluteTimeGetCurrent() - creationStart) * 1000
            _ = await waitUntil(5) { model.viewport?.isAttached == true }
            await pause(0.8)
            check(
                "creating from the New Project sheet closes the sheet and Welcome",
                sheetWasOpen && !controller.isWelcomeVisible && !controller.welcomeHasSheet
                    && !controller.welcomeModel.isCreatingProject)
            let created = scratch.appendingPathComponent("Self Test Game")
            check(
                "a project is created from a bundled template and opens",
                model.projectURL == created.standardizedFileURL && model.projectName == "Self Test Game"
                    && (model.snapshot?.scene.objects.count ?? 0) > 0 && controller.workspace?.window?.title == "Self Test Game"
                    && (try? ProjectManifest.read(from: created))?.template?.id == template.id
                    && !FileManager.default.fileExists(atPath: created.appendingPathComponent("template.json").path),
                "\(model.snapshot?.scene.objects.count ?? 0) objects from “\(template.title)”")
            var refusedTwice = false
            do {
                try controller.createProject(name: "Self Test Game", in: scratch, template: template)
            } catch {
                refusedTwice = (error as? ProjectError) == .alreadyExists(created)
            }
            check("creating over an existing folder is refused", refusedTwice)
        } catch {
            check("a project is created from a bundled template and opens", false, "\(error)")
        }
        controller.openProject(at: project)
        _ = await waitUntil(5) { model.viewport?.isAttached == true && model.projectURL == project.standardizedFileURL }
        try? FileManager.default.removeItem(at: scratch)
        let stale = controller.recents.first { $0.name == "Self Test Game" }
        check(
            "a recent project whose folder is gone stays listed as unavailable",
            stale != nil && stale?.isAvailable == false && controller.recents.first?.isAvailable == true)
        await pause(0.5)
    }

    // MARK: Editing

    private func keyEvent(_ characters: String, keyCode: UInt16, in window: NSWindow) -> NSEvent? {
        NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
            windowNumber: window.windowNumber, context: nil, characters: characters,
            charactersIgnoringModifiers: characters, isARepeat: false, keyCode: keyCode)
    }

    private func editorState() -> EditorState? {
        try? model.session?.editorState()
    }

    private func named(_ name: String) -> SceneObject? {
        model.snapshot?.scene.objects.first { $0.name == name }
    }

    /// Editing, undo, picking, gizmos, import, save and reopen. Everything
    /// happens in a temporary copy: the project given on the command line is
    /// never modified.
    private func editingChecks(original: URL) async {
        let commands = controller.commands
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-edit-\(UUID().uuidString)")
        let copy = scratch.appendingPathComponent("Edit Test")
        defer {
            controller.unsavedAnswerWithoutDialog = .discard
            controller.openProject(at: original)
            try? FileManager.default.removeItem(at: scratch)
        }
        do {
            try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
            try FileManager.default.copyItem(at: original, to: copy)
        } catch {
            check("a copy of the project is made for the editing checks", false, "\(error)")
            return
        }
        controller.openProject(at: copy)
        guard await waitUntil(5, { model.viewport?.isAttached == true && model.projectURL == copy.standardizedFileURL }),
            let view = model.viewport, let window = view.window, let session = model.session
        else {
            check("the copy opens", false, controller.lastReportedError ?? "")
            return
        }
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        await pause(0.5)

        // Cost of one edit: command, rebuild of the world, new snapshot.
        if let target = model.snapshot?.scene.objects.first(where: { $0.components["Transform"] != nil }) {
            var times: [Double] = []
            for index in 0..<10 {
                let start = CFAbsoluteTimeGetCurrent()
                model.perform(
                    "Timing",
                    [.setProperty(target.id, component: "Transform", path: ["position", "1"], value: .number(Double(index) * 0.01 + 5))])
                times.append((CFAbsoluteTimeGetCurrent() - start) * 1000)
            }
            for _ in 0..<10 { model.undo() }
            times.sort()
            report.measurements["edit_command_ms_median"] = times[times.count / 2]
            report.measurements["edit_command_ms_max"] = times.last ?? 0
            check(
                "an edit is applied in under 100 ms", (times.last ?? 1000) < 100,
                String(format: "median %.1f ms, worst %.1f ms on %d objects", times[times.count / 2], times.last ?? 0, model.snapshot?.scene.objects.count ?? 0))
            check("undoing every step leaves the scene unmodified", model.edit.modified == false && !model.edit.canUndo)
        }

        // The rest needs the objects of the example scene.
        guard let cube = named("Cube"), let pedestal = named("Pedestal"), let camera = named("Camera"),
            named("Gem") != nil
        else {
            report.notes.append("editing checks skipped: this project is not examples/basic-scene")
            return
        }
        let objectCount = model.snapshot?.scene.objects.count ?? 0

        // Create, through the same command as the Object menu.
        commands.perform("object.new.cube")
        await pause(0.3)
        guard let created = model.selection.last, model.selection.count == 1, let crate = model.snapshot?.object(created)
        else {
            check("New Cube creates and selects an object", false, "selection: \(model.selection.count)")
            return
        }
        check(
            "New Cube creates and selects an object",
            crate.name == "Cube" && crate.id != cube.id && model.snapshot?.scene.objects.count == objectCount + 1
                && (try? session.stats().objects) == objectCount + 1 && crate.components["MeshRenderer"] != nil,
            "\(model.snapshot?.scene.objects.count ?? 0) objects")
        check(
            "the window shows unsaved changes and Undo names the step",
            model.edit.modified && window.isDocumentEdited && window.subtitle.hasSuffix("Edited")
                && commands.command("edit.undo")?.title() == "Undo New Cube" && commands.isEnabled("file.save"),
            "\(window.subtitle) / \(commands.command("edit.undo")?.title() ?? "")")

        // Rename and edit single properties.
        model.rename(created, to: "Crate")
        model.setProperty(component: "Transform", path: ["position", "0"], value: .number(2.5), label: "Change Position")
        model.setProperty(component: "Transform", path: ["rotationDegrees", "1"], value: .number(90), label: "Change Rotation")
        await pause(0.2)
        let edited = model.snapshot?.object(created)
        let angles = edited?.transform.rotationDegrees ?? []
        check(
            "rename, one position axis and one rotation angle are edited alone",
            edited?.name == "Crate" && edited?.transform.position == [2.5, 0, 0] && angles.count == 3
                && abs(angles[0]) < 0.01 && abs(angles[1] - 90) < 0.01 && abs(angles[2]) < 0.01
                && edited?.transform.scale == [1, 1, 1],
            "position \(edited?.transform.position ?? []), rotation \(angles)")

        // An invalid value is refused with a reason and changes nothing.
        let revisionBefore = editorState()?.sceneRevision
        model.select(ordered: [camera.id])
        model.setProperty(component: "Camera", path: ["near"], value: .number(-1), label: "Change Near")
        await pause(0.2)
        check(
            "an invalid value is refused with its reason",
            editorState()?.sceneRevision == revisionBefore && (controller.lastReportedError ?? "").contains("near"),
            controller.lastReportedError ?? "no message")

        // Components and their dependencies.
        model.select(ordered: [created])
        model.addComponent("RigidBody")
        await pause(0.2)
        let withBody = model.snapshot?.object(created)
        model.removeComponent("Collider")
        await pause(0.2)
        check(
            "Add Component brings what it needs, and a needed component cannot be removed",
            withBody?.components["RigidBody"] != nil && withBody?.components["Collider"] != nil
                && model.snapshot?.object(created)?.components["Collider"] != nil
                && (controller.lastReportedError ?? "").contains("needs"),
            controller.lastReportedError ?? "")

        // Duplicate, delete, undo, redo.
        commands.perform("edit.duplicate")
        await pause(0.2)
        let duplicate = model.selection.last.flatMap { model.snapshot?.object($0) }
        commands.perform("edit.delete")
        await pause(0.2)
        let afterDelete = model.snapshot?.scene.objects.count
        commands.perform("edit.undo")
        await pause(0.2)
        let afterUndo = model.snapshot?.scene.objects.count
        commands.perform("edit.redo")
        await pause(0.2)
        check(
            "duplicate, delete, undo and redo",
            duplicate?.name == "Crate 2" && duplicate?.id != created && afterDelete == objectCount + 1
                && afterUndo == objectCount + 2 && model.snapshot?.scene.objects.count == objectCount + 1
                && model.selection.isEmpty && (try? session.stats().objects) == objectCount + 1,
            "duplicate “\(duplicate?.name ?? "none")”, counts \(afterDelete ?? 0)/\(afterUndo ?? 0)")

        // Hierarchy.
        model.select(ordered: [created])
        model.reparent([created], to: pedestal.id)
        await pause(0.2)
        let childParent = model.snapshot?.object(created)?.parent
        model.reparent([pedestal.id], to: created)
        await pause(0.2)
        check(
            "reparenting works and a cycle is refused",
            childParent == pedestal.id && model.snapshot?.object(pedestal.id)?.parent == nil
                && (controller.lastReportedError ?? "").contains("inside itself"),
            controller.lastReportedError ?? "")
        commands.perform("object.moveToRoot")
        await pause(0.2)
        let canMoveUp = commands.isEnabled("object.moveUp")
        commands.perform("object.moveUp")
        await pause(0.2)
        let order = model.snapshot?.scene.objects.map(\.id) ?? []
        check(
            "Move to Root and Move Up reorder the scene",
            model.snapshot?.object(created)?.parent == nil && canMoveUp
                && order.firstIndex(of: created).map { $0 < order.count - 1 } == true)

        // Several objects at once.
        model.select(ordered: [cube.id, created])
        model.setActive(false)
        await pause(0.2)
        let bothInactive = model.selectedObjects.count == 2 && model.selectedObjects.allSatisfy { !$0.active }
        commands.perform("edit.undo")
        await pause(0.2)
        check(
            "an edit applies to every selected object as one undo step",
            bothInactive && model.selectedObjects.allSatisfy(\.active))

        // Picking: look at the cube, then click the middle of the viewport.
        window.makeFirstResponder(view)
        model.select(ordered: [cube.id])
        commands.perform("object.focus")
        model.select(ordered: [])
        await pause(0.4)
        let center = CGPoint(x: view.bounds.midX, y: view.bounds.midY)
        if let down = mouseEvent(.leftMouseDown, view, x: center.x, y: center.y),
            let up = mouseEvent(.leftMouseUp, view, x: center.x, y: center.y)
        {
            view.mouseDown(with: down)
            view.mouseUp(with: up)
            _ = await waitUntil(1) { !model.selection.isEmpty }
            check("a click in the viewport selects the object under the pointer", model.selection == [cube.id])
            // A click on nothing clears the selection.
            if let downSky = mouseEvent(.leftMouseDown, view, x: 6, y: 6), let upSky = mouseEvent(.leftMouseUp, view, x: 6, y: 6) {
                view.mouseDown(with: downSky)
                view.mouseUp(with: upSky)
                _ = await waitUntil(1) { model.selection.isEmpty }
                check("a click on the background clears the selection", model.selection.isEmpty)
            }
        }

        // Gizmo: find a handle with the pointer, drag it, release.
        model.select(ordered: [cube.id])
        commands.perform("tool.move")
        await pause(0.3)
        // Pictures for a human: the gizmo in the viewport, the inspector beside it.
        let gizmoPicture = reportURL.deletingLastPathComponent().appendingPathComponent("studio-gizmo.png")
        try? FileManager.default.removeItem(at: gizmoPicture)
        try? session.requestScreenshot(to: gizmoPicture)
        _ = await waitUntil(3) { FileManager.default.fileExists(atPath: gizmoPicture.path) }
        await pause(0.2)
        let editorColors = distinctColors(in: gizmoPicture)
        check(
            "the editing viewport draws the scene with its overlay", editorColors >= 24,
            "\(editorColors) distinct colors; \(windowState(window))")
        savePicture(of: window, named: "studio-editing.png")
        func findHandle() async -> (CGPoint, Int)? {
            for radius in [30.0, 50.0, 70.0, 90.0] {
                for step in 0..<24 {
                    let angle = Double(step) / 24 * 2 * .pi
                    let point = CGPoint(x: center.x + radius * cos(angle), y: center.y + radius * sin(angle))
                    guard let move = mouseEvent(.mouseMoved, view, x: point.x, y: point.y) else { continue }
                    view.mouseMoved(with: move)
                    await pause(0.03)
                    if let axis = editorState()?.hoveredAxis { return (point, axis) }
                }
            }
            return nil
        }
        func drag(from start: CGPoint, cancel: Bool) async -> Bool {
            let end = CGPoint(x: start.x + (start.x - center.x) * 1.5, y: start.y + (start.y - center.y) * 1.5)
            guard let down = mouseEvent(.leftMouseDown, view, x: start.x, y: start.y),
                let move = mouseEvent(.leftMouseDragged, view, x: end.x, y: end.y),
                let up = mouseEvent(.leftMouseUp, view, x: end.x, y: end.y)
            else { return false }
            view.mouseDown(with: down)
            await pause(0.05)
            let dragging = editorState()?.dragging == true
            view.mouseDragged(with: move)
            await pause(0.1)
            if cancel, let escape = keyEvent("\u{1B}", keyCode: 53, in: window) {
                view.keyDown(with: escape)
                await pause(0.05)
            }
            view.mouseUp(with: up)
            await pause(0.2)
            return dragging
        }
        if let (handle, axis) = await findHandle() {
            let before = model.snapshot?.object(cube.id)?.transform.position ?? []
            let revision = editorState()?.sceneRevision ?? 0
            let cameraBefore = try? session.cameraState()

            let cancelled = await drag(from: handle, cancel: true)
            check(
                "Escape abandons a gizmo drag without changing the scene",
                cancelled && editorState()?.sceneRevision == revision
                    && model.snapshot?.object(cube.id)?.transform.position == before)

            if let move = mouseEvent(.mouseMoved, view, x: handle.x, y: handle.y) { view.mouseMoved(with: move) }
            await pause(0.1)
            // The test drag is shorter than a grid step: with snapping on, it
            // would round to no move at all.
            let snapped = model.edit.snap
            model.setSnap(false)
            let dragged = await drag(from: handle, cancel: false)
            model.setSnap(snapped)
            let after = model.snapshot?.object(cube.id)?.transform.position ?? []
            let changed = zip(before, after).enumerated().filter { abs($0.element.0 - $0.element.1) > 0.001 }.map(\.offset)
            check(
                "dragging a move handle moves the object along that axis, as one undo step",
                dragged && changed == [axis] && editorState()?.sceneRevision == revision + 1
                    && model.snapshot?.undoLabel == "Move" && editorState()?.dragging == false,
                "axis \(["X", "Y", "Z"][axis]): \(before) -> \(after); drag started: \(dragged), revision +\((editorState()?.sceneRevision ?? 0) - revision), undo: \(model.snapshot?.undoLabel ?? "none"), still dragging: \(editorState()?.dragging == true)")
            check(
                "the camera does not orbit while a handle is dragged", (try? session.cameraState()) == cameraBefore)
            commands.perform("edit.undo")
            await pause(0.2)
            check("undo puts the object back", model.snapshot?.object(cube.id)?.transform.position == before)
        } else {
            check("dragging a move handle moves the object along that axis, as one undo step", false, "no handle found under the pointer")
        }

        // Keys: tools only while the viewport has the keyboard.
        window.makeFirstResponder(view)
        if let e = keyEvent("e", keyCode: 14, in: window) { NSApp.sendEvent(e) }
        await pause(0.1)
        let rotateFromViewport = model.edit.tool == .rotate
        window.selectKeyView(following: view)  // the filter field of the navigator
        await pause(0.1)
        let typingInField = window.firstResponder is NSText
        if let w = keyEvent("w", keyCode: 13, in: window) { NSApp.sendEvent(w) }
        await pause(0.1)
        let toolKept = model.edit.tool == .rotate
        let undoInField = commands.command("edit.undo")?.title() == "Undo" && !commands.isEnabled("edit.delete")
        if let delete = keyEvent("\u{7F}", keyCode: 51, in: window) { NSApp.sendEvent(delete) }
        window.makeFirstResponder(view)
        commands.perform("tool.select")
        await pause(0.1)
        check(
            "tool keys act in the viewport and are plain text in a field",
            rotateFromViewport && typingInField && toolKept && undoInField && model.edit.tool == .select,
            "viewport e: \(rotateFromViewport), field has focus: \(typingInField), tool kept: \(toolKept), text undo: \(undoInField)")

        // Import a model and place it.
        let download = scratch.appendingPathComponent("rock.glb")
        try? FileManager.default.copyItem(at: copy.appendingPathComponent("assets/models/gem.glb"), to: download)
        let imported = model.importModel(from: download)
        if let imported { model.addModelToScene(path: imported) }
        await pause(0.4)
        let placed = model.selection.last.flatMap { model.snapshot?.object($0) }
        let note = scratch.appendingPathComponent("notes.txt")
        try? "x".write(to: note, atomically: true, encoding: .utf8)
        let refused = model.importModel(from: note) == nil
        await pause(0.1)
        check(
            "a model is imported into the project and placed in the scene",
            imported == "models/rock.glb" && model.assets.contains { $0.path == "models/rock.glb" }
                && FileManager.default.fileExists(atPath: copy.appendingPathComponent("assets/models/rock.glb").path)
                && placed?.name == "rock" && placed?.components["MeshRenderer"]?.value(at: ["mesh", "model"])?.assetPath == imported
                && refused && (controller.lastReportedError ?? "").contains(".glb"),
            "\(imported ?? "not imported"), placed “\(placed?.name ?? "none")”")

        // Rename the model from the Assets panel: its identity moves with
        // it, and the object that uses it follows (ADR 0007).
        let renamedOK = imported.map { path in
            model.assets.first { $0.path == path }.map { model.renameAsset($0, to: "props/boulder") } ?? false
        } ?? false
        await pause(0.3)
        let follower = placed.flatMap { model.snapshot?.object($0.id) }
        let renamedFile = copy.appendingPathComponent("assets/props/boulder.glb")
        check(
            "a renamed model keeps its identity and the objects that use it",
            renamedOK && FileManager.default.fileExists(atPath: renamedFile.path)
                && FileManager.default.fileExists(atPath: renamedFile.path + ".meta.json")
                && !FileManager.default.fileExists(atPath: copy.appendingPathComponent("assets/models/rock.glb").path)
                && follower?.components["MeshRenderer"]?.value(at: ["mesh", "model", "path"])?.string == "props/boulder.glb"
                && follower?.components["MeshRenderer"]?.value(at: ["mesh", "model", "asset"])?.string != nil
                && model.assets.contains { $0.path == "props/boulder.glb" }
                && !model.assets.contains { $0.path.hasSuffix(".meta.json") } && model.edit.modified,
            "renamed: \(renamedOK), model: \(follower?.components["MeshRenderer"]?.value(at: ["mesh", "model"])?.display ?? "none")")

        // A sidecar left behind by a move in the Finder is reported in the
        // Assets panel, and nothing is repaired.
        let orphan = copy.appendingPathComponent("assets/models/lost.glb.meta.json")
        try? #"{"schemaVersion": 1, "id": "5b0c6a51-3f1e-4d2a-9c47-1e8d2f6a7b90", "kind": "model"}"#
            .write(to: orphan, atomically: true, encoding: .utf8)
        model.refreshAssets()
        let reported = model.assetProblems
        let orphanKept = FileManager.default.fileExists(atPath: orphan.path)
        try? FileManager.default.removeItem(at: orphan)
        model.refreshAssets()
        check(
            "a sidecar without its file is reported in the Assets panel, not repaired",
            reported.count == 1 && reported.first?.contains("models/lost.glb.meta.json") == true && orphanKept
                && model.assetProblems.isEmpty,
            reported.joined(separator: " | "))

        // A component Studio does not know must survive everything.
        model.perform(
            "New Marker",
            [.createObject(name: "Marker", parent: pedestal.id, components: ["Mystery": .object(["level": .number(7)])])])
        await pause(0.2)

        // Save, then check what is on disk.
        let scenePath = copy.appendingPathComponent("scenes/Main.scene.json")
        let unsavedOnDisk = (try? String(contentsOf: scenePath, encoding: .utf8))?.contains("Crate") == true
        commands.perform("file.save")
        await pause(0.2)
        let savedText = (try? String(contentsOf: scenePath, encoding: .utf8)) ?? ""
        let savedObjects = model.snapshot?.scene.objects ?? []
        check(
            "Save writes the scene and clears the unsaved mark",
            !unsavedOnDisk && savedText.contains("\"Crate\"") && savedText.contains("\"Mystery\"")
                && savedText.contains("\"asset\"") && savedText.contains("\"schemaVersion\": 2")
                && !model.edit.modified && !window.isDocumentEdited && !commands.isEnabled("file.save"),
            "\(savedObjects.count) objects")

        // Unsaved changes: Cancel keeps everything, Don't Save drops the change.
        model.rename(created, to: "Never Saved")
        await pause(0.1)
        controller.unsavedAnswerWithoutDialog = .cancel
        let questions = controller.unsavedQuestions
        let closedOnCancel = controller.requestCloseProject()
        controller.workspace?.window?.performClose(nil)
        await pause(0.3)
        check(
            "closing with unsaved changes asks, and Cancel keeps the project open",
            !closedOnCancel && controller.hasProject && controller.workspace != nil
                && controller.unsavedQuestions == questions + 2 && model.edit.modified)
        controller.unsavedAnswerWithoutDialog = .discard
        controller.workspace?.window?.performClose(nil)
        await pause(0.5)
        let closedOnDiscard = !controller.hasProject && controller.isWelcomeVisible

        // Reopen: exactly what was saved, nothing more.
        controller.openProject(at: copy)
        _ = await waitUntil(5) { model.viewport?.isAttached == true }
        await pause(0.4)
        let reopened = model.snapshot?.scene.objects ?? []
        check(
            "the scene reopens exactly as saved, without the discarded change",
            closedOnDiscard && reopened == savedObjects && !reopened.isEmpty && !model.edit.modified
                && named("Never Saved") == nil && named("Marker")?.components["Mystery"] == .object(["level": .number(7)])
                && named("Gem") != nil && (try? model.session?.stats().objects) == savedObjects.count,
            "\(reopened.count) objects, saved \(savedObjects.count)")

        // Save from the question.
        if let crateNow = named("Crate") {
            model.rename(crateNow.id, to: "Saved On Close")
            await pause(0.1)
            controller.unsavedAnswerWithoutDialog = .save
            let closed = controller.requestCloseProject()
            await pause(0.4)
            controller.openProject(at: copy)
            _ = await waitUntil(5) { model.viewport?.isAttached == true }
            await pause(0.3)
            check("Save in the question saves before closing", closed && named("Saved On Close") != nil && !model.edit.modified)
        }
    }

    // MARK: Play

    private func liveNumber(_ id: UUID, _ component: String, _ path: [String]) -> Double? {
        model.live.values[id]?[component]?.value(at: path)?.number
    }

    /// Play, Pause and Stop: the game runs in a world of its own, in the same
    /// viewport, and the scene being edited comes back untouched.
    private func playChecks(original: URL) async {
        let commands = controller.commands
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-play-\(UUID().uuidString)")
        let copy = scratch.appendingPathComponent("Play Test")
        defer {
            if model.edit.isPlaying { model.stop() }
            controller.unsavedAnswerWithoutDialog = .discard
            controller.openProject(at: original)
            try? FileManager.default.removeItem(at: scratch)
        }
        do {
            try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
            try FileManager.default.copyItem(at: original, to: copy)
        } catch {
            check("a copy of the project is made for the play checks", false, "\(error)")
            return
        }
        controller.openProject(at: copy)
        guard await waitUntil(5, { model.viewport?.isAttached == true && model.projectURL == copy.standardizedFileURL }),
            let view = model.viewport, let window = view.window, let session = model.session
        else {
            check("the copy opens for the play checks", false, controller.lastReportedError ?? "")
            return
        }
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        await pause(0.5)

        guard let body = model.snapshot?.scene.objects.first(where: { $0.components["RigidBody"]?.value(at: ["type"])?.string == "dynamic" }),
            let camera = named("Camera")
        else {
            report.notes.append("play checks skipped: the project has no dynamic body or no object named Camera")
            return
        }

        // A behavior added and set in the editor, not saved: Play must use it.
        model.select(ordered: [body.id])
        model.addComponent("Score")
        model.setProperty(component: "Score", path: ["initial"], value: .number(40), label: "Change Initial")
        await pause(0.2)
        let editedObjects = model.snapshot?.scene.objects ?? []
        let undoLabel = model.snapshot?.undoLabel
        let startY = body.transform.position[1]
        let attachesBefore = view.attachCount

        let ticksBefore = ticks()
        let playStart = CFAbsoluteTimeGetCurrent()
        commands.perform("run.play")
        let started = await waitUntil(3) { model.edit.play == .playing && ticks() > ticksBefore + 2 }
        let playMs = (CFAbsoluteTimeGetCurrent() - playStart) * 1000
        report.measurements["play_start_ms"] = playMs
        check(
            "Play starts the game in under a second", started && playMs < 1000,
            String(format: "%.0f ms until the game draws", playMs))
        check(
            "while playing: marked in the window, viewport framed, editing commands off",
            window.subtitle.hasSuffix("Playing") && view.showsPlayFrame && view.isAttached
                && !commands.isEnabled("object.new.cube") && !commands.isEnabled("edit.undo")
                && !commands.isEnabled("tool.move") && commands.isEnabled("run.stop") && commands.isEnabled("run.pause")
                && !commands.isEnabled("run.play"),
            window.subtitle)
        verifyGeometry("while the game runs")

        // The game simulates: the dynamic body falls, and its Score runs.
        _ = await waitUntil(3) { (liveNumber(body.id, "Transform", ["position", "1"]) ?? startY) < startY - 0.2 }
        let fallenY = liveNumber(body.id, "Transform", ["position", "1"]) ?? startY
        check(
            "the game simulates physics and runs the behaviors",
            fallenY < startY - 0.2 && liveNumber(body.id, "Score", ["value"]) == 40,
            String(format: "body y %.2f -> %.2f, score %.0f", startY, fallenY, liveNumber(body.id, "Score", ["value"]) ?? -1))
        check(
            "the scene being edited does not move while the game runs",
            model.snapshot?.scene.objects == editedObjects && model.snapshot?.object(body.id)?.transform.position[1] == startY)

        // What the game shows: the view of the scene's camera.
        let picture = reportURL.deletingLastPathComponent().appendingPathComponent("studio-play.png")
        try? FileManager.default.removeItem(at: picture)
        try? session.requestScreenshot(to: picture)
        _ = await waitUntil(5) { FileManager.default.fileExists(atPath: picture.path) }
        await pause(0.2)
        let colors = distinctColors(in: picture)
        check(
            "the game draws the scene through its camera", colors >= 24,
            "\(colors) distinct colors; \(windowState(window))")
        savePicture(of: window, named: "studio-playing.png")

        // A refused edit says why.
        model.rename(body.id, to: "Renamed While Playing")
        await pause(0.1)
        check(
            "an edit attempted while playing is refused with a reason",
            (controller.lastReportedError ?? "").contains("Stop the game") && model.snapshot?.object(body.id)?.name == body.name)

        // Pause freezes the simulation, Resume continues it.
        commands.perform("run.pause")
        await pause(0.4)
        let pausedY = liveNumber(body.id, "Transform", ["position", "1"])
        let pausedTicks = ticks()
        await pause(0.6)
        let stillY = liveNumber(body.id, "Transform", ["position", "1"])
        check(
            "Pause freezes the simulation and keeps drawing",
            model.edit.play == .paused && window.subtitle.hasSuffix("Paused") && pausedY == stillY
                && ticks() > pausedTicks + 10 && commands.command("run.play")?.title() == "Resume",
            "y \(pausedY ?? -1) -> \(stillY ?? -1)")
        commands.perform("run.play")
        await pause(0.3)
        check("Resume continues the game", model.edit.play == .playing)

        // Stop: the editor is back, with the scene exactly as it was.
        commands.perform("run.stop")
        let editorBack = await waitUntil(3) { model.edit.play == .stopped && view.isAttached }
        let afterStop = ticks()
        let drawing = await waitUntil(3) { ticks() > afterStop + 20 }
        check(
            "Stop gives the viewport back with the scene untouched",
            editorBack && drawing && model.snapshot?.scene.objects == editedObjects && model.snapshot?.undoLabel == undoLabel
                && !view.showsPlayFrame && !window.subtitle.contains("Play") && model.live.values.isEmpty
                && commands.isEnabled("object.new.cube") && commands.isEnabled("edit.undo") && view.lastError == nil,
            window.subtitle)
        check(
            "Play and Stop hand the viewport over without detaching the view from the session",
            view.attachCount == attachesBefore, "the view was attached \(view.attachCount) time(s) in all")
        verifyGeometry("after Stop")

        // No camera, no game: said before anything changes.
        model.select(ordered: [camera.id])
        model.setActive(false)
        await pause(0.2)
        commands.perform("run.play")
        await pause(0.3)
        check(
            "Play without an active camera is refused with what to do",
            model.edit.play == .stopped && (controller.lastReportedError ?? "").contains("no active camera"),
            controller.lastReportedError ?? "")
        commands.perform("edit.undo")
        await pause(0.2)

        // Twenty rounds, watching memory.
        for _ in 0..<2 {
            commands.perform("run.play")
            await pause(0.3)
            commands.perform("run.stop")
            await pause(0.3)
        }
        await pause(0.5)
        let memoryBefore = footprintMiB()
        var failures: [String] = []
        var peak = 0.0
        // D2O_SELFTEST_PLAY_CYCLES=60 prints the memory every 20 rounds, to
        // tell a leak (a steady slope) from noise (a plateau).
        let rounds = Int(ProcessInfo.processInfo.environment["D2O_SELFTEST_PLAY_CYCLES"] ?? "") ?? 20
        for round in 1...rounds {
            if round > 1, round % 20 == 1 {
                await pause(1.0)
                print(String(format: "SELFTEST play round %d footprint %.1f MiB", round - 1, footprintMiB()))
                fflush(stdout)
            }
            commands.perform("run.play")
            if !(await waitUntil(2) { model.edit.play == .playing }) { failures.append("round \(round): did not start") }
            await pause(0.15)
            peak = max(peak, footprintMiB())
            commands.perform("run.stop")
            if !(await waitUntil(2) { model.edit.play == .stopped && view.isAttached }) {
                failures.append("round \(round): did not stop")
            }
            await pause(0.1)
        }
        await pause(1.0)
        let memoryAfter = footprintMiB()
        report.measurements["footprint_before_play_cycles_mib"] = memoryBefore
        report.measurements["footprint_after_20_play_cycles_mib"] = memoryAfter
        report.measurements["footprint_peak_while_playing_mib"] = peak
        check(
            "\(rounds) Play/Stop rounds without error", failures.isEmpty && view.lastError == nil && model.errorMessage == nil,
            failures.joined(separator: "; "))
        check(
            "memory stable across the Play/Stop rounds (under 5 % growth)", memoryAfter < memoryBefore * 1.05,
            String(format: "%.1f -> %.1f MiB, peak while playing %.1f MiB", memoryBefore, memoryAfter, peak))
        check(
            "the scene is still exactly as edited after the rounds", model.snapshot?.scene.objects == editedObjects)
        verifyGeometry("after the Play/Stop rounds")

        await exportChecks(scratch: scratch, body: body)

        // Closing the project while the game runs ends the game too.
        commands.perform("run.play")
        await pause(0.3)
        controller.unsavedAnswerWithoutDialog = .discard
        let closed = controller.requestCloseProject()
        await pause(0.4)
        check("closing the project while playing ends the game cleanly", closed && !controller.hasProject && controller.isWelcomeVisible)
    }

    // MARK: First Person template

    private func gameKey(_ code: UInt16, down: Bool, in window: NSWindow) {
        guard
            let event = NSEvent.keyEvent(
                with: down ? .keyDown : .keyUp, location: .zero, modifierFlags: [],
                timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber, context: nil,
                characters: "", charactersIgnoringModifiers: "", isARepeat: false, keyCode: code)
        else { return }
        NSApp.sendEvent(event)
    }

    private func modifierKey(_ code: UInt16, flags: NSEvent.ModifierFlags, in window: NSWindow) {
        guard
            let event = NSEvent.keyEvent(
                with: .flagsChanged, location: .zero, modifierFlags: flags,
                timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber, context: nil,
                characters: "", charactersIgnoringModifiers: "", isARepeat: false, keyCode: code)
        else { return }
        NSApp.sendEvent(event)
    }

    /// Builds a small game in an Empty 3D project with the editor's own
    /// commands: a counter of 100 points whose timer takes 25 of them, a UI
    /// Text that shows them, and links that end the game and restart it. A
    /// click in a game without a first person camera goes to the game and
    /// leaves the pointer free.
    private func interfaceChecks(original: URL) async {
        let commands = controller.commands
        guard let template = controller.templates.available.first(where: { $0.id == "empty-3d" }) else {
            check("the Empty 3D template is available for the interface checks", false)
            return
        }
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-interface-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer {
            if model.edit.isPlaying { model.stop() }
            controller.unsavedAnswerWithoutDialog = .discard
            controller.openProject(at: original)
            try? FileManager.default.removeItem(at: scratch)
        }
        controller.unsavedAnswerWithoutDialog = .discard
        do {
            try controller.createProject(name: "Interface Test", in: scratch, template: template)
        } catch {
            check("a project for the interface checks is created", false, "\(error)")
            return
        }
        guard await waitUntil(5, { model.viewport?.isAttached == true && model.projectName == "Interface Test" }),
            let view = model.viewport, let window = view.window
        else {
            check("a project for the interface checks is created", false, controller.lastReportedError ?? "")
            return
        }
        // A floor, a player, and a counter 4 m in front of it.
        let number = { (value: Double) in JSONValue.number(value) }
        let vector = { (values: [Double]) in JSONValue.array(values.map(number)) }
        let result = model.perform(
            "Add Counter Scene",
            [
                .createObject(
                    name: "Floor", parent: nil,
                    components: [
                        "Transform": .object(["position": vector([0, -0.5, 0]), "scale": vector([20, 1, 20])]),
                        "MeshRenderer": .object(["mesh": .object(["primitive": .string("cube")]), "color": vector([0.5, 0.5, 0.5, 1])]),
                        "Collider": .object(["shape": .object(["box": .object(["size": vector([1, 1, 1])])])]),
                    ]),
                .createObject(
                    name: "Player", parent: nil,
                    components: [
                        "Transform": .object(["position": vector([0, 0.95, 0])]),
                        "MeshRenderer": .object(["mesh": .object(["primitive": .string("capsule")]), "color": vector([0.2, 0.4, 0.9, 1])]),
                        "Collider": .object(["shape": .object(["capsule": .object(["radius": number(0.35), "height": number(1.8)])])]),
                        "CharacterMotor": .object([:]),
                        "PlayerInput": .object([:]),
                    ]),
                .createObject(
                    name: "Counter", parent: nil,
                    components: [
                        "Transform": .object(["position": vector([0, 1, -4])]),
                        "MeshRenderer": .object(["mesh": .object(["primitive": .string("cube")]), "color": vector([0.9, 0.2, 0.2, 1])]),
                        "Collider": .object(["shape": .object(["box": .object(["size": vector([1, 1, 1])])])]),
                    ]),
            ])
        guard let created = result?.created, created.count == 3 else {
            check("a player and a counter are added to the scene", false, controller.lastReportedError ?? "")
            return
        }
        let counter = created[2]
        // Behaviors from Add Component, set in the inspector: 100 points, and
        // a timer of 2 seconds that starts with the game.
        model.addComponent("Score", on: [counter])
        model.setProperty(component: "Score", path: ["initial"], value: .number(100), label: "Change Initial", on: [counter])
        model.addComponent("Timer", on: [counter])
        model.setProperty(component: "Timer", path: ["duration"], value: .number(2), label: "Change Duration", on: [counter])
        await pause(0.3)
        let counterComponents = model.snapshot?.object(counter)?.components
        check(
            "the counter gets a Score and a Timer from Add Component",
            counterComponents?["Score"]?.value(at: ["initial"])?.number == 100
                && counterComponents?["Timer"]?.value(at: ["duration"])?.number == 2)
        // The game interface: the points of the counter written on the
        // screen, and a crosshair. Neither is drawn in the editing view.
        let interface = model.perform(
            "Add Interface",
            [
                .createObject(
                    name: "Points", parent: nil,
                    components: [
                        "Transform": .object([:]),
                        "UIText": .object([
                            "text": .string("PTS {value}"), "source": .string(counter.uuidString.lowercased()),
                            "value": .string("Score.value"), "anchor": .string("bottomLeft"),
                        ]),
                    ]),
                .createObject(name: "Crosshair", parent: nil, components: ["Transform": .object([:]), "Crosshair": .object([:])]),
                .createObject(name: "Game", parent: nil, components: ["Transform": .object([:]), "GameFlow": .object([:])]),
            ])
        let hud = interface?.created.first
        // When the timer is done: take 25 points, end the game, then restart
        // it after 2 seconds.
        if let game = interface?.created.last, let container = model.catalog.bindingsComponent,
            let score = model.catalog.component("Score"),
            let add = score.actions.first(where: { $0.id == "add" }),
            let flow = model.catalog.component("GameFlow"),
            let end = flow.actions.first(where: { $0.id == "end" }),
            let restart = flow.actions.first(where: { $0.id == "restart" })
        {
            model.perform(
                "Link Game Flow",
                [
                    .addBinding(counter, .new(from: "Timer", event: "finished", to: counter, component: score, action: add)),
                    .addBinding(counter, .new(from: "Timer", event: "finished", to: game, component: flow, action: end)),
                    .addBinding(counter, .new(from: "Timer", event: "finished", to: game, component: flow, action: restart)),
                ])
            model.setProperty(
                component: container, path: ["links", "0", "parameters", "amount"], value: .number(-25),
                label: "Change Amount", on: [counter])
            model.setProperty(
                component: container, path: ["links", "2", "parameters", "delay"], value: .number(2), label: "Change Delay",
                on: [counter])
        }
        let game = interface?.created.last

        commands.perform("run.play")
        guard await waitUntil(3, { model.edit.play == .playing }) else {
            check("the counter project plays", false, controller.lastReportedError ?? "")
            return
        }
        func refresh() {
            if let session = model.session { model.live.read(from: session) }
        }
        func settle(_ seconds: Double) async {
            await pause(seconds)
            refresh()
        }
        func points() -> Double? { liveNumber(counter, "Score", ["value"]) }
        func shown() -> String? { hud.flatMap { model.live.values[$0]?["UIText"]?.value(at: ["text"])?.string } }
        func ended() -> Bool? { game.flatMap { model.live.values[$0]?["GameFlow"]?.value(at: ["ended"])?.bool } }
        let above = (x: view.bounds.midX, y: view.bounds.midY - 200)
        if let move = mouseEvent(.mouseMoved, view, x: above.x, y: above.y) { view.mouseMoved(with: move) }
        await settle(0.4)
        if let down = mouseEvent(.leftMouseDown, view, x: above.x, y: above.y) { view.mouseDown(with: down) }
        await pause(0.05)
        if let up = mouseEvent(.leftMouseUp, view, x: above.x, y: above.y) { view.mouseUp(with: up) }
        await settle(0.3)
        check(
            "a click in a game without a first person camera leaves the pointer free",
            !view.isPointerCaptured && model.edit.play == .playing, "captured: \(view.isPointerCaptured)")
        check(
            "a UI Text shows a value of another object",
            points() == 100 && shown() == "PTS 100", "points \(points() ?? -1), shown: \(shown() ?? "nothing")")

        // After 2 seconds the timer is done: three links run in their order.
        _ = await waitUntil(4) {
            refresh()
            return points() == 75 && shown() == "PTS 75" && ended() == true
        }
        check(
            "when the timer is done, links take 25 points and end the game, and the UI Text follows",
            points() == 75 && shown() == "PTS 75" && ended() == true,
            "points \(points() ?? -1), shown: \(shown() ?? "nothing"), ended: \(ended().map { "\($0)" } ?? "?")")
        // Restart comes 2 seconds after the end; the timer then counts again
        // from zero, so the restarted game is watched for, not slept on.
        _ = await waitUntil(4) {
            refresh()
            return points() == 100 && shown() == "PTS 100" && ended() == false
        }
        check(
            "Restart starts the scene again after its delay: 100 points, the game runs",
            points() == 100 && ended() == false && shown() == "PTS 100",
            "points \(points() ?? -1), ended: \(ended().map { "\($0)" } ?? "?"), shown: \(shown() ?? "nothing")")
        // What the engine draws in the viewport, interface included.
        if let session = model.session {
            let picture = reportURL.deletingLastPathComponent().appendingPathComponent("studio-interface-game.png")
            try? FileManager.default.removeItem(at: picture)
            try? session.requestScreenshot(to: picture)
            _ = await waitUntil(5) { FileManager.default.fileExists(atPath: picture.path) }
        }
        savePicture(of: window, named: "studio-interface.png")
        commands.perform("run.stop")
        _ = await waitUntil(3) { model.edit.play == .stopped }
        check(
            "after Stop the counter is back in the scene, untouched",
            model.snapshot?.object(counter)?.components["Score"]?.value(at: ["initial"])?.number == 100)
    }

    /// Links an event to an action in an empty project and plays it: when
    /// the timer of one object is done, the score of another goes up. No key
    /// is needed, so this holds even when Studio is not in front.
    private func linkChecks(original: URL) async {
        let commands = controller.commands
        guard let template = controller.templates.available.first(where: { $0.id == "empty-3d" }),
            let container = model.catalog.bindingsComponent
        else {
            check("links can be tested", false, "no Empty 3D template, or a catalog without links")
            return
        }
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-links-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer {
            if model.edit.isPlaying { model.stop() }
            controller.unsavedAnswerWithoutDialog = .discard
            controller.openProject(at: original)
            try? FileManager.default.removeItem(at: scratch)
        }
        controller.unsavedAnswerWithoutDialog = .discard
        do {
            try controller.createProject(name: "Links Test", in: scratch, template: template)
        } catch {
            check("a project for the links is created", false, "\(error)")
            return
        }
        guard await waitUntil(5, { model.viewport?.isAttached == true && model.projectName == "Links Test" }),
            let window = model.viewport?.window, let objects = model.snapshot?.scene.objects, objects.count >= 2
        else {
            check("a project for the links is created", false, controller.lastReportedError ?? "")
            return
        }
        let (clock, game) = (objects[0], objects[1])
        model.addComponent("Timer", on: [clock.id])
        model.setProperty(component: "Timer", path: ["duration"], value: .number(1), label: "Change Duration", on: [clock.id])
        model.addComponent("Score", on: [game.id])
        await pause(0.2)
        guard let target = model.snapshot?.object(game.id), let timer = model.catalog.component("Timer"),
            let add = model.catalog.actions(of: target).first(where: { $0.action.id == "add" })
        else {
            check("the inspector offers the actions of the target", false, "Score.add is not offered")
            return
        }
        check(
            "the inspector offers the actions of the target",
            model.catalog.actions(of: target).map(\.action.id) == ["add", "reset", "activate", "deactivate"])
        model.perform(
            "Link On Finished",
            [.addBinding(clock.id, .new(from: timer.name, event: "finished", to: game.id, component: add.component, action: add.action))])
        model.setProperty(
            component: container, path: ["links", "0", "parameters", "amount"], value: .number(5), label: "Change Amount",
            on: [clock.id])
        model.select(ordered: [clock.id])
        await pause(0.4)
        let links = model.snapshot?.object(clock.id)?.bindings(in: container) ?? []
        check(
            "a link is stored on the object that announces the event, with its amount, and has nothing wrong",
            links.count == 1 && links[0].binding.parameters["amount"] == .number(5)
                && model.snapshot?.bindingProblems == [],
            links.first.map { model.catalog.describe($0.binding, in: model.snapshot) } ?? "no link")
        savePicture(of: window, named: "studio-links-inspector.png")

        commands.perform("run.play")
        guard await waitUntil(3, { model.edit.play == .playing }) else {
            check("the linked project plays", false, controller.lastReportedError ?? "")
            return
        }
        func score() -> Double? {
            if let session = model.session { model.live.read(from: session) }
            return liveNumber(game.id, "Score", ["value"])
        }
        await pause(0.4)
        let early = score()
        _ = await waitUntil(4) { score() == 5 }
        await pause(1.0)
        check(
            "in the game the timer finishes after its second and its link adds 5 to the score, once",
            early == 0 && score() == 5, "score \(early ?? -1) at 0.4 s, then \(score() ?? -1)")
        commands.perform("run.stop")
        _ = await waitUntil(3) { model.edit.play == .stopped }

        // The target deleted: the link stays, says so, and Play still starts.
        model.perform("Delete", [.deleteObjects([game.id])])
        await pause(0.3)
        let problem = model.snapshot?.bindingProblem(of: clock.id, at: 0) ?? ""
        commands.perform("run.play")
        let stillPlays = await waitUntil(3) { model.edit.play == .playing }
        check(
            "a link whose target was deleted is kept, says why it will not run, and does not stop Play",
            model.snapshot?.object(clock.id)?.bindings(in: container).count == 1 && problem.contains("was deleted") && stillPlays,
            problem)
        savePicture(of: window, named: "studio-links-broken.png")
        commands.perform("run.stop")
        _ = await waitUntil(3) { model.edit.play == .stopped }
    }

    /// Creates a project from the Third Person template, then from the Top
    /// Down one, and plays each with real key and mouse events.
    private func followCameraChecks(original: URL) async {
        let commands = controller.commands
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-follow-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer {
            model.viewport?.releasePointer()
            if model.edit.isPlaying { model.stop() }
            controller.unsavedAnswerWithoutDialog = .discard
            controller.openProject(at: original)
            try? FileManager.default.removeItem(at: scratch)
        }
        for (templateID, name, cameraComponent) in [
            ("third-person", "TP Test", "ThirdPersonCamera"), ("top-down", "TD Test", "TopDownCamera"),
        ] {
            let title = templateID == "third-person" ? "Third Person" : "Top Down"
            guard let template = controller.templates.available.first(where: { $0.id == templateID }) else {
                check("the \(title) template is available", false, "\(controller.templates.available.map(\.id))")
                continue
            }
            controller.unsavedAnswerWithoutDialog = .discard
            do {
                try controller.createProject(name: name, in: scratch, template: template)
            } catch {
                check("a \(title) project is created", false, "\(error)")
                continue
            }
            guard await waitUntil(5, { model.viewport?.isAttached == true && model.projectName == name }),
                let view = model.viewport, let window = view.window,
                let player = model.snapshot?.scene.objects.first(where: { $0.components["PlayerInput"] != nil }),
                let camera = model.snapshot?.scene.objects.first(where: { $0.components[cameraComponent] != nil })
            else {
                check("a \(title) project is created", false, controller.lastReportedError ?? "")
                continue
            }
            NSApp.activate(ignoringOtherApps: true)
            window.makeKeyAndOrderFront(nil)
            await pause(0.5)
            check(
                "a \(title) project opens with its player selected", model.selection == [player.id],
                "\(model.snapshot?.scene.objects.count ?? 0) objects, selected “\(model.primaryObject?.name ?? "none")”")
            savePicture(of: window, named: "studio-\(templateID)-inspector.png")

            func place(_ id: UUID) -> SIMD3<Double> {
                SIMD3(
                    liveNumber(id, "Transform", ["position", "0"]) ?? .nan,
                    liveNumber(id, "Transform", ["position", "1"]) ?? .nan,
                    liveNumber(id, "Transform", ["position", "2"]) ?? .nan)
            }
            func speed() -> Double { liveNumber(player.id, "CharacterMotor", ["speed"]) ?? -1 }
            func facing() -> Double { liveNumber(player.id, "AimController", ["facing"]) ?? .nan }
            func settle(_ seconds: Double) async {
                await pause(seconds)
                if let session = model.session { model.live.read(from: session) }
            }
            func length(_ v: SIMD3<Double>) -> Double { (v * v).sum().squareRoot() }

            commands.perform("run.play")
            guard await waitUntil(3, { model.edit.play == .playing }) else {
                check("the \(title) project plays", false, controller.lastReportedError ?? "")
                continue
            }
            NSApp.activate(ignoringOtherApps: true)
            window.makeKeyAndOrderFront(nil)
            window.makeFirstResponder(view)
            _ = await waitUntil(2) { NSApp.isActive && window.isKeyWindow }
            await settle(0.8)
            let start = place(player.id)

            if templateID == "third-person" {
                let pivot = start + SIMD3(0, 0.6, 0)  // 1.5 m above the feet, 0.9 m under the origin
                let eye = place(camera.id)
                check(
                    "Third Person: the camera sits 4 m behind the player and the game asks for the pointer",
                    abs(length(eye - pivot) - 4) < 0.1 && eye.z > pivot.z + 3 && model.edit.wantsPointer,
                    String(format: "%.2f m, wants pointer: %@", length(eye - pivot), "\(model.edit.wantsPointer)"))

                gameKey(13, down: true, in: window)
                await settle(0.8)
                let walking = speed()
                gameKey(13, down: false, in: window)
                await settle(0.4)
                let walked = place(player.id)
                check(
                    "Third Person: W walks away from the camera at 4 m/s", abs(walking - 4) < 0.2 && walked.z < start.z - 2,
                    String(format: "%.2f m/s, z %.2f -> %.2f", walking, start.z, walked.z))

                // D: to the right of the screen, and the character turns to face it.
                gameKey(2, down: true, in: window)
                await settle(0.8)
                gameKey(2, down: false, in: window)
                await settle(0.4)
                let side = place(player.id)
                check(
                    "Third Person: D goes right and the character faces where it goes",
                    side.x > walked.x + 2 && abs(facing() + 90) < 2,
                    String(format: "x %.2f -> %.2f, facing %.1f°", walked.x, side.x, facing()))

                // A click takes the pointer; a quarter turn of the mouse orbits the camera.
                if let down = mouseEvent(.leftMouseDown, view, x: view.bounds.midX, y: view.bounds.midY) {
                    view.mouseDown(with: down)
                }
                await pause(0.2)
                let captured = view.isPointerCaptured
                if let move = CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: .zero, mouseButton: .left) {
                    move.setIntegerValueField(.mouseEventDeltaX, value: 628)
                    move.setIntegerValueField(.mouseEventDeltaY, value: 0)
                    if let event = NSEvent(cgEvent: move) { view.mouseMoved(with: event) }
                }
                await settle(0.5)
                let orbit = place(camera.id) - (place(player.id) + SIMD3(0, 0.6, 0))
                check(
                    "Third Person: a click captures the pointer and the mouse orbits the camera around the player",
                    captured && orbit.x < -3 && abs(length(orbit) - 4) < 0.15,
                    String(format: "captured: %@, camera at x %+.2f z %+.2f from the player", "\(captured)", orbit.x, orbit.z))
                gameKey(53, down: true, in: window)
                await settle(0.3)
            } else {
                let eye = place(camera.id) - start
                check(
                    "Top Down: the camera is 12 m above the player and the pointer stays free",
                    abs(eye.y - 12) < 0.1 && eye.z > 7 && abs(eye.x) < 0.1 && !model.edit.wantsPointer,
                    String(format: "camera %+.2f %+.2f %+.2f from the player, wants pointer: %@", eye.x, eye.y, eye.z, "\(model.edit.wantsPointer)"))
                if let down = mouseEvent(.leftMouseDown, view, x: view.bounds.midX, y: view.bounds.midY) {
                    view.mouseDown(with: down)
                }
                await pause(0.2)
                check("Top Down: a click does not take the pointer", !view.isPointerCaptured)

                // The pointer to the right of the player, then above it on the screen.
                var readings: [Double] = []
                for (dx, dy) in [(220.0, 0.0), (0.0, -200.0), (-220.0, 0.0)] {
                    if let move = mouseEvent(.mouseMoved, view, x: view.bounds.midX + dx, y: view.bounds.midY + dy) {
                        view.mouseMoved(with: move)
                    }
                    await settle(0.5)
                    readings.append(facing())
                }
                // The camera looks at the player's center from an angle, so the middle of the
                // screen is not exactly the player: sideways is within a few degrees of 90.
                check(
                    "Top Down: the character faces the point of the ground under the pointer",
                    abs(readings[0] + 90) < 12 && abs(readings[1]) < 5 && abs(readings[2] - 90) < 12,
                    String(format: "right %.1f°, up %.1f°, left %.1f°", readings[0], readings[1], readings[2]))

                gameKey(13, down: true, in: window)
                gameKey(2, down: true, in: window)
                await settle(0.8)
                let walking = speed()
                let aimed = facing()
                gameKey(13, down: false, in: window)
                gameKey(2, down: false, in: window)
                await settle(0.8)
                let walked = place(player.id)
                let follow = place(camera.id) - walked
                check(
                    "Top Down: W and D go up and right at 5 m/s, no faster on a diagonal, and the camera follows",
                    abs(walking - 5) < 0.25 && walked.x > start.x + 1.5 && walked.z < start.z - 1.5
                        && length(follow - eye) < 0.1,
                    String(format: "%.2f m/s, moved %+.2f %+.2f, camera offset off by %.2f m", walking, walked.x - start.x, walked.z - start.z, length(follow - eye)))
                check(
                    "Top Down: moving does not turn the character away from the pointer", !aimed.isNaN && abs(aimed - 90) < 40,
                    String(format: "facing %.1f° while moving", aimed))
            }
            commands.perform("run.stop")
            _ = await waitUntil(3) { model.edit.play == .stopped }
            check("\(title): Stop leaves the pointer free", !view.isPointerCaptured)
        }
    }

    /// Creates a project from the First Person template and plays it with
    /// real key and mouse events sent to the viewport.
    private func firstPersonChecks(original: URL) async {
        let commands = controller.commands
        guard let template = controller.templates.available.first(where: { $0.id == "first-person" }) else {
            check("the First Person template is available", false, "\(controller.templates.available.map(\.id))")
            return
        }
        let scratch = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-fp-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer {
            model.viewport?.releasePointer()
            if model.edit.isPlaying { model.stop() }
            controller.unsavedAnswerWithoutDialog = .discard
            controller.openProject(at: original)
            try? FileManager.default.removeItem(at: scratch)
        }
        controller.unsavedAnswerWithoutDialog = .discard
        do {
            try controller.createProject(name: "FP Test", in: scratch, template: template)
        } catch {
            check("a First Person project is created", false, "\(error)")
            return
        }
        guard await waitUntil(5, { model.viewport?.isAttached == true && model.projectName == "FP Test" }),
            let view = model.viewport, let window = view.window,
            let player = model.snapshot?.scene.objects.first(where: { $0.components["FirstPersonController"] != nil }),
            let camera = model.snapshot?.scene.objects.first(where: { $0.components["Camera"] != nil })
        else {
            check("a First Person project is created", false, controller.lastReportedError ?? "")
            return
        }
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        await pause(0.5)
        check(
            "a First Person project opens with its player selected",
            model.selection == [player.id]
                && player.components["FirstPersonController"]?.value(at: ["preset"])?.string == "modern",
            "\(model.snapshot?.scene.objects.count ?? 0) objects, selected “\(model.primaryObject?.name ?? "none")”")

        // The inspector of the controller, to look at: preset menu and sections.
        savePicture(of: window, named: "studio-first-person-inspector.png")

        func place() -> SIMD3<Double> {
            SIMD3(
                liveNumber(player.id, "Transform", ["position", "0"]) ?? .nan,
                liveNumber(player.id, "Transform", ["position", "1"]) ?? .nan,
                liveNumber(player.id, "Transform", ["position", "2"]) ?? .nan)
        }
        func speed() -> Double { liveNumber(player.id, "FirstPersonController", ["speed"]) ?? -1 }
        func live(_ key: String) -> Bool? {
            model.live.values[player.id]?["FirstPersonController"]?.value(at: [key])?.bool
        }
        func setting(_ path: [String]) -> JSONValue? {
            model.snapshot?.object(player.id)?.components["FirstPersonController"]?.value(at: path)
        }
        func settle(_ seconds: Double) async {
            await pause(seconds)
            if let session = model.session { model.live.read(from: session) }
        }
        commands.perform("run.play")
        guard await waitUntil(3, { model.edit.play == .playing }) else {
            check("the First Person project plays", false, controller.lastReportedError ?? "")
            return
        }
        await settle(0.8)
        let start = place()
        check(
            "the game takes the keyboard and asks for the pointer",
            window.firstResponder === view && model.edit.wantsPointer && !view.isPointerCaptured,
            "wants pointer: \(model.edit.wantsPointer)")
        check(
            "the player stands on the floor",
            abs(start.y - 0.92) < 0.05 && live("grounded") == true,
            String(format: "y %.3f", start.y))

        // The game releases every key when its window loses the keyboard:
        // these checks need Studio in front.
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        window.makeFirstResponder(view)
        _ = await waitUntil(2) { NSApp.isActive && window.isKeyWindow }

        // W: forward, toward the doorway (-Z), at the walking speed of the Modern preset.
        gameKey(13, down: true, in: window)
        await settle(0.8)
        let walking = speed()
        let walked = place()
        check(
            "W walks forward at 5 m/s", abs(walking - 5) < 0.2 && walked.z < start.z - 2.5 && abs(walked.x - start.x) < 0.1,
            String(format: "%.2f m/s, z %.2f -> %.2f; ", walking, start.z, walked.z) + windowState(window))

        // Shift arrives as a modifier change, not as a key.
        modifierKey(56, flags: .shift, in: window)
        await settle(0.5)
        let sprinting = speed()
        modifierKey(56, flags: [], in: window)
        await settle(0.4)
        check(
            "Shift sprints at 7.5 m/s and releasing it walks again", abs(sprinting - 7.5) < 0.3 && abs(speed() - 5) < 0.3,
            String(format: "%.2f m/s then %.2f m/s", sprinting, speed()))

        // C: lower and slower, and back up when it is released.
        gameKey(8, down: true, in: window)
        await settle(0.5)
        let crouching = speed()
        let crouched = live("crouched")
        gameKey(8, down: false, in: window)
        await settle(0.4)
        check(
            "C crouches at 2 m/s and releasing it stands up again",
            abs(crouching - 2) < 0.2 && crouched == true && live("crouched") == false && abs(speed() - 5) < 0.3,
            String(format: "%.2f m/s crouched: %@, then %.2f m/s", crouching, "\(crouched ?? false)", speed()))
        gameKey(13, down: false, in: window)
        await settle(0.5)
        check("releasing W stops the player", speed() < 0.05, String(format: "%.2f m/s", speed()))

        // Back into the open room. Walking, sprinting and crouching end near
        // the doorway, whose lintel is 2.2 m high: a jump there hits it.
        gameKey(1, down: true, in: window)
        await settle(0.8)
        gameKey(1, down: false, in: window)
        await settle(0.5)

        // Space: the jump of the Modern preset, 5.5² / (2 × 20) = 0.76 m.
        let ground = place().y
        let jumpedAt = place().z
        gameKey(49, down: true, in: window)
        var top = ground
        for _ in 0..<40 {
            await pause(0.02)
            if let session = model.session { model.live.read(from: session) }
            top = max(top, place().y)
        }
        gameKey(49, down: false, in: window)
        await settle(0.6)
        check(
            "Space jumps 0.76 m and the player lands",
            top - ground > 0.66 && top - ground < 0.8 && abs(place().y - ground) < 0.05,
            String(format: "rose %.2f m at z %.2f (the lintel spans z -2.2 to -1.8)", top - ground, jumpedAt))

        // A click takes the pointer; the mouse then turns the view.
        if let down = mouseEvent(.leftMouseDown, view, x: view.bounds.midX, y: view.bounds.midY) {
            view.mouseDown(with: down)
        }
        await pause(0.2)
        let captured = view.isPointerCaptured
        if let up = mouseEvent(.leftMouseUp, view, x: view.bounds.midX, y: view.bounds.midY) { view.mouseUp(with: up) }
        await settle(0.3)
        // Captured: the next click is the game's, and keeps the pointer.
        if let down = mouseEvent(.leftMouseDown, view, x: view.bounds.midX, y: view.bounds.midY) { view.mouseDown(with: down) }
        await pause(0.05)
        if let up = mouseEvent(.leftMouseUp, view, x: view.bounds.midX, y: view.bounds.midY) { view.mouseUp(with: up) }
        await settle(0.3)
        check(
            "first person: a click takes the pointer and the next one keeps it",
            captured && view.isPointerCaptured, "captured: \(captured), then \(view.isPointerCaptured)")
        // A quarter turn to the right: 90 degrees at 0.0025 rad per point.
        if let move = CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: .zero, mouseButton: .left) {
            move.setIntegerValueField(.mouseEventDeltaX, value: 628)
            move.setIntegerValueField(.mouseEventDeltaY, value: 0)
            if let event = NSEvent(cgEvent: move) { view.mouseMoved(with: event) }
        }
        await settle(0.3)
        let beforeTurnWalk = place()
        gameKey(13, down: true, in: window)
        await settle(0.8)
        gameKey(13, down: false, in: window)
        let afterTurnWalk = place()
        check(
            "a click captures the pointer and the mouse turns the view",
            captured && afterTurnWalk.x > beforeTurnWalk.x + 2 && abs(afterTurnWalk.z - beforeTurnWalk.z) < 0.3,
            String(format: "captured: %@, moved x %+.2f z %+.2f", "\(captured)", afterTurnWalk.x - beforeTurnWalk.x, afterTurnWalk.z - beforeTurnWalk.z))

        // Escape gives the pointer back and holds nothing down.
        gameKey(13, down: true, in: window)
        await pause(0.2)
        gameKey(53, down: true, in: window)
        await settle(0.6)
        check(
            "Escape releases the pointer and every key", !view.isPointerCaptured && speed() < 0.05 && model.edit.play == .playing,
            String(format: "captured: %@, %.2f m/s", "\(view.isPointerCaptured)", speed()))
        gameKey(13, down: false, in: window)

        // Stop. A preset is one step of history; a value changed by hand makes it Custom.
        commands.perform("run.stop")
        _ = await waitUntil(3) { model.edit.play == .stopped }
        check("Stop leaves the pointer free", !view.isPointerCaptured)
        model.select(ordered: [player.id])
        // Only Modern can be chosen for now: a preset announced as coming soon is refused.
        model.setProperty(component: "FirstPersonController", path: ["preset"], value: .string("arena"), label: "Change Preset")
        await pause(0.2)
        check(
            "a preset announced as coming soon is refused and changes nothing",
            setting(["preset"])?.string == "modern" && setting(["movement", "walkSpeed"])?.number == 5
                && (controller.lastReportedError ?? "").contains("coming soon"),
            controller.lastReportedError ?? "no error reported")
        model.setProperty(
            component: "FirstPersonController", path: ["movement", "walkSpeed"], value: .number(2), label: "Change Walk Speed")
        await pause(0.2)
        check(
            "a value changed by hand turns the preset into Custom and keeps the others",
            setting(["preset"])?.string == "custom" && setting(["basedOn"])?.string == "modern"
                && setting(["movement", "sprintSpeed"])?.number == 7.5,
            "preset: \(setting(["preset"])?.string ?? "none")")
        commands.perform("run.play")
        _ = await waitUntil(3) { model.edit.play == .playing }
        await settle(0.6)
        gameKey(13, down: true, in: window)
        await settle(0.8)
        let slow = speed()
        gameKey(13, down: false, in: window)
        check("a speed changed in the inspector is the speed in the game", abs(slow - 2) < 0.15, String(format: "%.2f m/s", slow))
        commands.perform("run.stop")
        _ = await waitUntil(3) { model.edit.play == .stopped }

        // Back to Modern, as Reset to Preset does: every value of the preset in
        // one step, the camera kept, and one Undo brings the hand-made values back.
        model.setProperty(component: "FirstPersonController", path: ["preset"], value: .string("modern"), label: "Change Preset")
        await pause(0.2)
        let modern = setting(["movement", "walkSpeed"])?.number
        let keptCamera = setting(["camera"])?.string == camera.id.uuidString.lowercased()
        commands.perform("edit.undo")
        await pause(0.2)
        check(
            "choosing a preset writes its values, keeps the camera, and one Undo brings the old ones back",
            modern == 5 && keptCamera && setting(["movement", "walkSpeed"])?.number == 2
                && setting(["preset"])?.string == "custom",
            "Modern walk speed \(modern ?? -1), camera kept: \(keptCamera), after Undo \(setting(["movement", "walkSpeed"])?.number ?? -1)")

        // A controller whose camera is gone: Play says so instead of doing nothing.
        // The scene keeps its own camera, so that this is the only thing wrong.
        if let crate = model.snapshot?.scene.objects.first(where: { $0.name == "Crate" }) {
            model.setProperty(
                component: "FirstPersonController", path: ["camera"], value: .string(crate.id.uuidString.lowercased()),
                label: "Change Camera")
            model.perform("Delete", [.deleteObjects([crate.id])])
        }
        await pause(0.2)
        commands.perform("run.play")
        await pause(0.3)
        check(
            "Play is refused when a behavior points at a deleted object",
            model.edit.play == .stopped && (controller.lastReportedError ?? "").contains("was deleted"),
            controller.lastReportedError ?? "")
        commands.perform("edit.undo")
        commands.perform("edit.undo")
        await pause(0.2)
        check("the keyboard is back with the editor after Stop", commands.isEnabled("object.new.cube"))
    }

    // MARK: Export

    /// Exports the open project, moves the game somewhere else and runs it
    /// there: it must work without Studio and without the project folder.
    private func exportChecks(scratch: URL, body: SceneObject) async {
        guard controller.runtimeURL != nil else {
            report.notes.append("export checks skipped: this build of Studio has no runtime inside (debug build)")
            return
        }
        let app = scratch.appendingPathComponent("Exported/Play Test.app")
        try? FileManager.default.createDirectory(at: app.deletingLastPathComponent(), withIntermediateDirectories: true)
        let files = FileManager.default

        // A model the scene uses goes missing, with its identity: the export
        // stops before writing anything and names it (ADR 0007).
        let closureNow = { () -> ProjectClosure? in
            guard let project = self.model.projectURL else { return nil }
            return (try? EngineSession.projectClosureJSON(at: project)).flatMap {
                try? JSONDecoder().decode(ProjectClosure.self, from: Data($0.utf8))
            }
        }
        if let project = model.projectURL,
            let used = closureNow()?.files.first(where: { $0.hasPrefix("assets/") && $0.hasSuffix(".glb") })
        {
            let aside = scratch.appendingPathComponent("Set Aside")
            try? files.createDirectory(at: aside, withIntermediateDirectories: true)
            let name = (used as NSString).lastPathComponent
            for suffix in ["", ".meta.json"] {
                try? files.moveItem(
                    at: project.appendingPathComponent(used + suffix), to: aside.appendingPathComponent(name + suffix))
            }
            let blocked = scratch.appendingPathComponent("Exported/Blocked.app")
            controller.unsavedAnswerWithoutDialog = .save
            let refused = !controller.exportGame(to: blocked) && !files.fileExists(atPath: blocked.path)
            let message = controller.lastReportedError ?? ""
            for suffix in ["", ".meta.json"] {
                try? files.moveItem(
                    at: aside.appendingPathComponent(name + suffix), to: project.appendingPathComponent(used + suffix))
            }
            check(
                "Export refuses a game whose model is missing and names it",
                refused && message.contains(name), message)
        } else {
            check("Export refuses a game whose model is missing and names it", false, "the scene uses no model to remove")
        }
        // A file the game does not use must stay out of it.
        if let project = model.projectURL {
            try? files.createDirectory(at: project.appendingPathComponent("notes"), withIntermediateDirectories: true)
            try? "private".write(to: project.appendingPathComponent("notes/private.txt"), atomically: true, encoding: .utf8)
        }
        // The scene has unsaved changes (a Score on the body): they must be in the game.
        controller.unsavedAnswerWithoutDialog = .save
        let start = CFAbsoluteTimeGetCurrent()
        let exported = controller.exportGame(to: app)
        report.measurements["export_ms"] = (CFAbsoluteTimeGetCurrent() - start) * 1000
        // The executable is named after the project, not after its folder.
        let executableName = GameExporter.slug(model.projectName ?? "")
        let executable = app.appendingPathComponent("Contents/MacOS/\(executableName)")
        check(
            "Export Game builds a standalone application and saves the scene first",
            exported && FileManager.default.isExecutableFile(atPath: executable.path)
                && FileManager.default.fileExists(atPath: app.appendingPathComponent("Contents/Resources/project/project.json").path)
                && GameExporter.isExportedGame(app) && !model.edit.modified,
            "executable “\(executableName)”")
        guard exported else { return }
        let shipped = app.appendingPathComponent("Contents/Resources/project")
        let inGame = Set((files.enumerator(at: shipped, includingPropertiesForKeys: [.isRegularFileKey])?.allObjects as? [URL] ?? [])
            .filter { (try? $0.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true }
            .map { String($0.standardizedFileURL.path.dropFirst(shipped.standardizedFileURL.path.count + 1)) })
        let wanted = Set(closureNow()?.files ?? [])
        check(
            "the exported game holds the files its scene uses, with their identities, and nothing else",
            !wanted.isEmpty && inGame == wanted && wanted.contains { $0.hasSuffix(".meta.json") }
                && !inGame.contains("notes/private.txt"),
            "extra: \(inGame.subtracting(wanted).sorted()), missing: \(wanted.subtracting(inGame).sorted())")
        if let size = try? FileManager.default.subpathsOfDirectory(atPath: app.path).reduce(0, { total, path in
            total + ((try? FileManager.default.attributesOfItem(atPath: app.appendingPathComponent(path).path)[.size] as? Int) ?? 0)
        }) {
            report.measurements["exported_game_mib"] = Double(size) / 1_048_576
        }

        // Far from the project and from Studio.
        let elsewhere = FileManager.default.temporaryDirectory.appendingPathComponent("d2o-game-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: elsewhere) }
        let moved = elsewhere.appendingPathComponent("Play Test.app")
        do {
            try FileManager.default.createDirectory(at: elsewhere, withIntermediateDirectories: true)
            try FileManager.default.moveItem(at: app, to: moved)
        } catch {
            check("the exported game runs on its own, away from the project", false, "\(error)")
            return
        }
        let process = Process()
        process.executableURL = moved.appendingPathComponent("Contents/MacOS/\(executableName)")
        process.arguments = ["--smoke-frames", "120"]
        process.currentDirectoryURL = elsewhere
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = FileHandle.nullDevice
        var output = ""
        do {
            try process.run()
            let finished = await waitUntil(40) { !process.isRunning }
            if !finished { process.terminate() }
            output = String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
            check(
                "the exported game runs on its own, away from the project",
                finished && process.terminationStatus == 0 && output.contains("SMOKE PASS main scene loaded")
                    && output.contains("SMOKE PASS fixed simulation ran"),
                "exit \(process.terminationStatus)")
            check(
                "the exported game runs the same behaviors with the saved settings",
                output.contains("SMOKE score \(body.name) value=40"),
                output.split(separator: "\n").first { $0.contains("score") }.map(String.init) ?? "no score line")
        } catch {
            check("the exported game runs on its own, away from the project", false, "\(error)")
        }
        // The game took the front: come back before the checks that need it.
        NSApp.activate(ignoringOtherApps: true)
        model.viewport?.window?.makeKeyAndOrderFront(nil)
        _ = await waitUntil(3) { NSApp.isActive }
    }

    private func finish() {
        let failed = report.checks.filter { !$0.passed }.count
        #if DEBUG
            report.notes.append("build: debug")
        #else
            report.notes.append("build: release")
        #endif
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        if let data = try? encoder.encode(report) {
            try? data.write(to: reportURL, options: .atomic)
        }
        for (name, value) in report.measurements.sorted(by: { $0.key < $1.key }) {
            print(String(format: "SELFTEST measure %@ = %.2f", name, value))
        }
        print("SELFTEST \(report.checks.count - failed)/\(report.checks.count) checks passed")
        model.viewport?.releasePointer()  // never leave the pointer hidden
        controller.prepareToTerminate()
        exit(failed == 0 ? 0 : 1)
    }
}
