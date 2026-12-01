import EngineBridge
import StudioKit
import SwiftUI

/// Bottom panel: numbers measured by the engine. Nothing here is estimated.
struct DiagnosticsView: View {
    @ObservedObject var diagnostics: DiagnosticsModel
    @ObservedObject var model: StudioModel

    var body: some View {
        VStack(spacing: 0) {
            ScrollView {
                VStack(alignment: .leading, spacing: DS.Space.m) {
                    if let message = model.errorMessage {
                        StatusIndicator(.error, "The engine stopped: \(message) Close the project and open it again.")
                    }
                    // As many columns as fit: the groups wrap instead of being cut.
                    LazyVGrid(
                        columns: [GridItem(.adaptive(minimum: 200, maximum: 320), spacing: DS.Space.xl, alignment: .top)],
                        alignment: .leading, spacing: DS.Space.l
                    ) {
                        group("Scene") {
                            DiagnosticRow("Objects", stats.map { "\($0.objects)" })
                        }
                        group("Viewport") {
                            DiagnosticRow("Drawable", stats.map { "\($0.viewportWidthPx) × \($0.viewportHeightPx) px" })
                            DiagnosticRow("Frames", stats.map { "\($0.ticks)" })
                        }
                        group("Frame cost on the main thread") {
                            DiagnosticRow("Median", stats.map { String(format: "%.2f ms", $0.tickMsP50) })
                            DiagnosticRow("95th percentile", stats.map { String(format: "%.2f ms", $0.tickMsP95) })
                            DiagnosticRow("Worst of last 240", stats.map { String(format: "%.2f ms", $0.tickMsMax) })
                        }
                    }
                }
                .padding(DS.Space.m)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .background(DS.Color.panel.color)
    }

    private var stats: EngineStats? { diagnostics.stats }

    private func group(_ title: String, @ViewBuilder rows: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(title).font(DS.Font.sectionTitle).padding(.bottom, DS.Space.xs)
            rows()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
