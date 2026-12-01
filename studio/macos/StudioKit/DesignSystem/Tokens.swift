import AppKit
import SwiftUI

/// Design tokens of Hydro Studio (docs/HYDRO_STUDIO_COLOR_PALETTE.md).
///
/// Every color of the interface is here, and every one is a macOS semantic
/// color: it follows the appearance, Increase Contrast and the accent the
/// user chose, at drawing time, and keeps up with new versions of macOS.
/// Views never write a color value themselves. The brand colors of the logo
/// are not interface colors and are not here.
public enum DS {
    /// A color of the interface, resolved by macOS when it is drawn.
    public struct SemanticColor {
        public let nsColor: NSColor

        public init(_ nsColor: NSColor) {
            self.nsColor = nsColor
        }

        public var color: SwiftUI.Color { SwiftUI.Color(nsColor: nsColor) }

        /// The sRGB value in an appearance. A translucent color is laid over
        /// `background` (sRGB, black when nil) first, as it would be on screen.
        public func resolved(in appearance: NSAppearance.Name, over background: UInt32? = nil) -> UInt32 {
            var value: UInt32 = 0
            NSAppearance(named: appearance)?.performAsCurrentDrawingAppearance {
                func rgba(_ color: NSColor) -> (Double, Double, Double, Double) {
                    let c = color.usingColorSpace(.sRGB) ?? .black
                    return (c.redComponent, c.greenComponent, c.blueComponent, c.alphaComponent)
                }
                let top = rgba(nsColor)
                let b = background ?? 0
                let bottom = (Double(b >> 16 & 0xFF) / 255, Double(b >> 8 & 0xFF) / 255, Double(b & 0xFF) / 255, 1.0)
                let a = top.3
                let mix = [top.0 * a + bottom.0 * (1 - a), top.1 * a + bottom.1 * (1 - a), top.2 * a + bottom.2 * (1 - a)]
                value = mix.reduce(UInt32(0)) { $0 << 8 | UInt32((min(max($1, 0), 1) * 255).rounded()) }
            }
            return value
        }
    }

    public enum Color {
        public static var window: SemanticColor { SemanticColor(.windowBackgroundColor) }
        /// Navigator, inspector, assets, diagnostics, palette.
        public static var panel: SemanticColor { SemanticColor(.controlBackgroundColor) }
        /// Fields and controls Studio draws itself.
        public static var control: SemanticColor { SemanticColor(.quaternarySystemFill) }
        public static var separator: SemanticColor { SemanticColor(.separatorColor) }
        public static var textPrimary: SemanticColor { SemanticColor(.labelColor) }
        /// The secondary label of macOS, never lighter than #6E6E73 on white
        /// in the light appearance. There the native one only reaches 3.9:1,
        /// under the 4.5:1 of WCAG AA; the palette's reference reaches 5.1:1.
        /// When macOS's own is darker (Increase Contrast), it is kept.
        public static var textSecondary: SemanticColor {
            SemanticColor(
                NSColor(name: nil) { appearance in
                    guard appearance.bestMatch(from: [.darkAqua, .aqua]) == .aqua else { return .secondaryLabelColor }
                    let floor = NSColor.black.withAlphaComponent(0.57)
                    var native = NSColor.secondaryLabelColor
                    appearance.performAsCurrentDrawingAppearance {
                        native = NSColor.secondaryLabelColor.usingColorSpace(.sRGB) ?? native
                    }
                    // On white, the darker of the two is the one with the lower gray.
                    func grayOnWhite(_ color: NSColor) -> CGFloat {
                        let c = color.usingColorSpace(.sRGB) ?? color
                        let mean = (c.redComponent + c.greenComponent + c.blueComponent) / 3
                        return mean * c.alphaComponent + (1 - c.alphaComponent)
                    }
                    return grayOnWhite(native) <= grayOnWhite(floor) ? native : floor
                })
        }
        /// The accent chosen in System Settings, blue by default. Kept for
        /// what is active: selection, focus, drop targets, the game running.
        public static var accent: SemanticColor { SemanticColor(.controlAccentColor) }
        /// A selected row that has the focus, as macOS draws it: darker than
        /// the accent, so that its text stays readable.
        public static var selection: SemanticColor { SemanticColor(.selectedContentBackgroundColor) }
        /// Text and symbols on a selected row.
        public static var onSelection: SemanticColor { SemanticColor(.alternateSelectedControlTextColor) }
        /// A quiet fill in the accent, behind content: a drop target.
        public static var accentSubtle: SemanticColor {
            SemanticColor(NSColor(name: nil) { _ in NSColor.controlAccentColor.withAlphaComponent(0.2) })
        }
        /// States, always with an icon or words, never by color alone.
        public static var success: SemanticColor { SemanticColor(.systemGreen) }
        public static var warning: SemanticColor { SemanticColor(.systemYellow) }
        public static var error: SemanticColor { SemanticColor(.systemRed) }
    }

    /// 4 / 8 / 12 / 16 / 24 pt grid.
    public enum Space {
        public static let xs: CGFloat = 4
        public static let s: CGFloat = 8
        public static let m: CGFloat = 12
        public static let l: CGFloat = 16
        public static let xl: CGFloat = 24
    }

    public enum Radius {
        public static let control: CGFloat = 6
        public static let popover: CGFloat = 10
    }

    public enum Size {
        public static let row: CGFloat = 24
        public static let icon: CGFloat = 16
    }

    public enum Font {
        public static let body = SwiftUI.Font.system(size: 13)
        public static let secondary = SwiftUI.Font.system(size: 11)
        public static let panelTitle = SwiftUI.Font.system(size: 12, weight: .semibold)
        public static let sectionTitle = SwiftUI.Font.system(size: 13, weight: .semibold)
        public static let welcomeTitle = SwiftUI.Font.system(size: 26, weight: .semibold)
        public static let mono = SwiftUI.Font.system(size: 12, design: .monospaced)
    }

    public enum Motion {
        /// Duration of panel and popover transitions; zero under Reduce Motion.
        @MainActor public static var standard: TimeInterval {
            NSWorkspace.shared.accessibilityDisplayShouldReduceMotion ? 0 : 0.16
        }
    }

    /// Scene values are written with a decimal point whatever the region of
    /// the Mac, like the scene files and the scripts that use them.
    public static let numberLocale = Locale(identifier: "en_US_POSIX")

    /// A scene number as text: at most three decimals, no thousands
    /// separator, never "-0".
    public static func formatNumber(_ value: Double) -> String {
        let rounded = (value * 1000).rounded() / 1000
        return (rounded == 0 ? 0 : rounded).formatted(
            .number.precision(.fractionLength(0...3)).grouping(.never).locale(numberLocale))
    }

    /// Reads a number typed by the user. A decimal comma is accepted, since
    /// many keyboards type one; anything else that is not a finite number is nil.
    public static func parseNumber(_ text: String) -> Double? {
        let cleaned = text.trimmingCharacters(in: .whitespaces).replacingOccurrences(of: ",", with: ".")
        guard !cleaned.isEmpty, let value = Double(cleaned), value.isFinite else { return nil }
        return value
    }

    /// WCAG 2 contrast ratio between two sRGB colors, from 1 to 21.
    public static func contrast(_ a: UInt32, _ b: UInt32) -> Double {
        func luminance(_ hex: UInt32) -> Double {
            func channel(_ value: UInt32) -> Double {
                let c = Double(value) / 255
                return c <= 0.03928 ? c / 12.92 : pow((c + 0.055) / 1.055, 2.4)
            }
            return 0.2126 * channel(hex >> 16 & 0xFF) + 0.7152 * channel(hex >> 8 & 0xFF)
                + 0.0722 * channel(hex & 0xFF)
        }
        let la = luminance(a), lb = luminance(b)
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
    }
}
