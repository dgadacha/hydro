import AppKit
import EngineBridge
import StudioKit
import SwiftUI

enum WorkspacePanel: CaseIterable {
    case navigator, inspector, drawer

    var title: String {
        switch self {
        case .navigator: "Navigator"
        case .inspector: "Inspector"
        case .drawer: "Bottom Panel"
        }
    }
}

/// Navigator | (viewport over bottom panel) | inspector, as native split
/// views. The viewport keeps its view for the whole life of the window:
/// hiding a panel collapses a split item and never recreates the surface.
@MainActor
final class WorkspaceSplitViewController: NSSplitViewController {
    private let model: StudioModel
    private var layout: WorkspaceLayout
    private let center = NSSplitViewController()
    private let navigatorItem: NSSplitViewItem
    private let inspectorItem: NSSplitViewItem
    private let centerItem: NSSplitViewItem
    private let viewportItem: NSSplitViewItem
    private let drawerItem: NSSplitViewItem
    private var appliedInitialLayout = false

    let viewport: MetalViewportView

    init(model: StudioModel, session: EngineSession, layout: WorkspaceLayout, commands: CommandRegistry) {
        self.model = model
        self.layout = layout.clamped

        viewport = MetalViewportView(session: session, model: model, commands: commands)
        let viewportController = NSViewController()
        viewportController.view = viewport
        viewport.setAccessibilityLabel("3D viewport")

        navigatorItem = NSSplitViewItem(viewController: Self.host(SceneNavigatorView(model: model, commands: commands)))
        inspectorItem = NSSplitViewItem(viewController: Self.host(InspectorView(model: model)))
        drawerItem = NSSplitViewItem(
            viewController: Self.host(BottomPanelView(model: model, commands: commands)))
        viewportItem = NSSplitViewItem(viewController: viewportController)
        centerItem = NSSplitViewItem(viewController: center)
        super.init(nibName: nil, bundle: nil)

        viewport.onFatalError = { [weak model] in model?.engineFailed($0) }
        model.register(viewport: viewport)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("WorkspaceSplitViewController is created in code")
    }

    /// A SwiftUI panel that takes the size the split view gives it.
    private static func host(_ view: some View) -> NSViewController {
        let controller = NSHostingController(rootView: view)
        controller.sizingOptions = []
        return controller
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        splitView.isVertical = true
        splitView.dividerStyle = .thin
        center.splitView.isVertical = false
        center.splitView.dividerStyle = .thin

        configure(navigatorItem, WorkspaceLayout.navigatorRange)
        configure(inspectorItem, WorkspaceLayout.inspectorRange)
        configure(drawerItem, WorkspaceLayout.drawerRange)
        // The viewport gives way last and takes all the extra room.
        centerItem.minimumThickness = WorkspaceLayout.viewportMinimum.width
        centerItem.holdingPriority = .defaultLow
        viewportItem.minimumThickness = WorkspaceLayout.viewportMinimum.height
        viewportItem.holdingPriority = .defaultLow

        center.addSplitViewItem(viewportItem)
        center.addSplitViewItem(drawerItem)
        addSplitViewItem(navigatorItem)
        addSplitViewItem(centerItem)
        addSplitViewItem(inspectorItem)
    }

    private func configure(_ item: NSSplitViewItem, _ range: ClosedRange<Double>) {
        item.minimumThickness = range.lowerBound
        item.maximumThickness = range.upperBound
        item.canCollapse = true
        item.holdingPriority = NSLayoutConstraint.Priority(260)
    }

    override func viewDidAppear() {
        super.viewDidAppear()
        guard !appliedInitialLayout else { return }
        appliedInitialLayout = true
        applySizes()
        navigatorItem.isCollapsed = !layout.navigatorVisible
        inspectorItem.isCollapsed = !layout.inspectorVisible
        drawerItem.isCollapsed = !layout.drawerVisible
    }

    /// Places the dividers from the stored sizes, with every panel open.
    private func applySizes() {
        view.layoutSubtreeIfNeeded()
        let width = splitView.bounds.width
        splitView.setPosition(layout.navigatorWidth, ofDividerAt: 0)
        splitView.setPosition(width - layout.inspectorWidth - splitView.dividerThickness, ofDividerAt: 1)
        center.view.layoutSubtreeIfNeeded()
        let height = center.splitView.bounds.height
        center.splitView.setPosition(
            height - layout.drawerHeight - center.splitView.dividerThickness, ofDividerAt: 0)
    }

    private func item(_ panel: WorkspacePanel) -> NSSplitViewItem {
        switch panel {
        case .navigator: navigatorItem
        case .inspector: inspectorItem
        case .drawer: drawerItem
        }
    }

    func isVisible(_ panel: WorkspacePanel) -> Bool {
        !item(panel).isCollapsed
    }

    func setVisible(_ panel: WorkspacePanel, _ visible: Bool, animated: Bool = true) {
        let item = item(panel)
        guard item.isCollapsed == visible else { return }
        if animated, DS.Motion.standard > 0 {
            NSAnimationContext.runAnimationGroup { context in
                context.duration = DS.Motion.standard
                item.animator().isCollapsed = !visible
            }
        } else {
            item.isCollapsed = !visible
        }
    }

    /// Size of a panel in points along its split axis, zero when hidden.
    func thickness(_ panel: WorkspacePanel) -> Double {
        let item = item(panel)
        guard !item.isCollapsed else { return 0 }
        let size = item.viewController.view.frame.size
        return panel == .drawer ? size.height : size.width
    }

    /// The layout as it is on screen. A hidden panel keeps its last size.
    func currentLayout() -> WorkspaceLayout {
        var result = layout
        result.navigatorVisible = isVisible(.navigator)
        result.inspectorVisible = isVisible(.inspector)
        result.drawerVisible = isVisible(.drawer)
        if result.navigatorVisible { result.navigatorWidth = thickness(.navigator) }
        if result.inspectorVisible { result.inspectorWidth = thickness(.inspector) }
        if result.drawerVisible { result.drawerHeight = thickness(.drawer) }
        layout = result.clamped
        return layout
    }
}
