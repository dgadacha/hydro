import Foundation

/// Fuzzy search used by the command palette.
public enum FuzzyMatch {
    /// Score of `query` against `candidate`, or nil when the letters of the
    /// query do not appear in order. Higher is better. Letters at the start of
    /// a word and consecutive letters count more.
    public static func score(_ query: String, in candidate: String) -> Int? {
        let needle = Array(query.lowercased().filter { !$0.isWhitespace })
        guard !needle.isEmpty else { return 0 }
        let haystack = Array(candidate.lowercased())
        var score = 0
        var position = 0
        var previousMatch = -2
        for letter in needle {
            guard let found = haystack[position...].firstIndex(of: letter) else { return nil }
            score += 1
            if found == previousMatch + 1 { score += 4 }
            if found == 0 || !haystack[found - 1].isLetter { score += 6 }
            score -= min(found - position, 3)
            previousMatch = found
            position = found + 1
        }
        // Between equal matches, the shorter title wins.
        return score * 100 - haystack.count
    }

    /// The best `limit` items for `query`, best first. An empty query keeps
    /// the given order.
    public static func rank<Item>(_ items: [Item], query: String, limit: Int, text: (Item) -> String) -> [Item] {
        if query.allSatisfy(\.isWhitespace) { return Array(items.prefix(limit)) }
        return
            items.enumerated()
            .compactMap { offset, item in score(query, in: text(item)).map { (item, $0, offset) } }
            .sorted { $0.1 != $1.1 ? $0.1 > $1.1 : $0.2 < $1.2 }
            .prefix(limit)
            .map(\.0)
    }
}
