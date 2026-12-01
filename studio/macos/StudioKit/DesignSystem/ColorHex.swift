import Foundation

/// sRGB colors written as hex codes, the way the inspector shows and reads
/// them: `#RRGGBB`, plus `AA` for a color whose opacity is not full.
public enum ColorHex {
    /// `#RRGGBB`, or `#RRGGBBAA` when `alpha` is true and the color is not opaque.
    public static func format(_ components: [Double], alpha: Bool) -> String {
        let shown = alpha && components.count > 3 && byte(components[3]) < 255 ? 4 : 3
        return "#" + components.prefix(shown).map { String(format: "%02X", byte($0)) }.joined()
    }

    /// The components for `text`, or nil when it is not a color. Accepts an
    /// optional `#`, then 3 digits (`#F80`), 6 (`#FF8800`) or, when `alpha`
    /// is true, 8 (`#FF880080`). Without its own opacity, a color keeps
    /// `currentAlpha`. Values are rounded to 3 decimals, as the color picker writes them.
    public static func parse(_ text: String, alpha: Bool, currentAlpha: Double = 1) -> [Double]? {
        var digits = text.trimmingCharacters(in: .whitespaces)
        if digits.hasPrefix("#") { digits.removeFirst() }
        guard digits.allSatisfy(\.isHexDigit) else { return nil }
        switch digits.count {
        case 3: digits = digits.map { "\($0)\($0)" }.joined()
        case 6: break
        case 8 where alpha: break
        default: return nil
        }
        var values: [Double] = []
        var index = digits.startIndex
        while index < digits.endIndex {
            let next = digits.index(index, offsetBy: 2)
            guard let byte = UInt8(digits[index..<next], radix: 16) else { return nil }
            values.append(rounded(Double(byte) / 255))
            index = next
        }
        if alpha && values.count == 3 { values.append(currentAlpha) }
        return values
    }

    private static func byte(_ value: Double) -> Int {
        Int((min(max(value, 0), 1) * 255).rounded())
    }

    private static func rounded(_ value: Double) -> Double {
        (value * 1000).rounded() / 1000
    }
}
