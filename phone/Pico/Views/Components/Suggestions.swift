// Suggestions while you type, as on the Mac: `@` and a name for someone in Slack, `#` and a
// number for a PR or issue on your cards, `#` and a name for a Slack channel, a path for a file
// on your Mac, and three letters or more for a project. A tap takes one: it goes in as the Mac
// sends it ("Sam Lee (@sam on Slack)"), so Pico knows exactly who or what you mean.

import SwiftUI

/// The word being typed (the last one: the phone types at the end) that a suggestion could
/// complete.
struct TypedWord: Equatable, Sendable {
    /// Where it is in the text.
    var range: Range<String.Index>
    var text: String

    /// The last word of `text`, if it's still being typed (no space after it) and worth
    /// suggesting for.
    static func last(in text: String) -> TypedWord? {
        guard let last = text.last, !last.isWhitespace else { return nil }
        let start = text.lastIndex(where: \.isWhitespace).map(text.index(after:)) ?? text.startIndex
        let word = String(text[start...])
        guard worth(word) else { return nil }
        return TypedWord(range: start..<text.endIndex, text: word)
    }

    /// `@` a name, `#` a PR, issue or channel, a path, or a word of three letters or more (a
    /// project). The Mac's `worth`.
    static func worth(_ w: String) -> Bool {
        if w.hasPrefix("@") || w.hasPrefix("#") { return w.count >= 2 }
        if w.contains("/") || w.hasPrefix("~") { return true }
        guard w.count >= 3, let first = w.unicodeScalars.first, CharacterSet.letters.contains(first) else { return false }
        return w.unicodeScalars.allSatisfy { CharacterSet.alphanumerics.contains($0) || "._-".unicodeScalars.contains($0) }
    }

    /// `#` and a number: a PR or issue on the cards, found here without asking the Mac.
    var isRef: Bool { text.count >= 2 && text.hasPrefix("#") && text.dropFirst().first?.isNumber == true }
}

enum Mentions {
    /// PRs and issues on what's showing whose number starts with what's typed (`#51`).
    static func refs(_ word: TypedWord, in brief: Brief?) -> [Suggestion] {
        guard word.isRef, let brief else { return [] }
        var seen = Set<String>()
        var out: [Suggestion] = []
        func add(_ ref: WorkRef, _ about: String) {
            guard let url = ref.url, !seen.contains(url), ref.id.lowercased().hasPrefix(word.text.lowercased()) else { return }
            seen.insert(url)
            out.append(Suggestion(kind: .path, label: ref.id, detail: [ref.repo, about].compactMap { $0 }.joined(separator: " · "), value: url, avatar: nil))
        }
        for d in brief.needsYou { for r in d.refs { add(r, d.question) } }
        for c in brief.cards { for r in c.refs { add(r, c.title) } }
        return Array(out.prefix(6))
    }

    /// Of what the Mac suggests, what fits: people only after `@` (a plain word is a word).
    static func fitting(_ found: [Suggestion], for word: TypedWord) -> [Suggestion] {
        found.filter { $0.kind != .person || word.text.hasPrefix("@") }
    }

    /// `text` with `word` replaced by what `s` puts in a message, and whether to keep suggesting
    /// (a folder: what's in it next).
    static func take(_ s: Suggestion, for word: TypedWord, in text: String) -> (text: String, more: Bool) {
        let insert: String
        var more = false
        switch s.kind {
        case .person:
            insert = "\(s.label) (\(s.value) on Slack) "
        case .channel:
            insert = "\(s.label) (Slack channel \(s.value)) "
        case .path where s.value.hasSuffix("/"):
            // A folder: keep going into it. `~Ap` (no slash yet) is your home folder's.
            let typed = word.text
            let prefix = typed.lastIndex(of: "/").map { String(typed[...$0]) } ?? (typed.hasPrefix("~") ? "~/" : "")
            insert = prefix + s.label
            more = true
        case .path, .project:
            insert = "\(s.value) "
        }
        var out = text
        out.replaceSubrange(word.range, with: insert)
        return (out, more)
    }
}

extension View {
    /// What the word being typed in `text` could be, in a row over this (or under it, `edge`
    /// `.bottom`) while there's something to suggest: a tap takes one.
    func suggestions(for text: Binding<String>, edge: VerticalEdge = .top) -> some View {
        WithSuggestions(text: text, edge: edge, content: self)
    }
}

private struct WithSuggestions<Content: View>: View {
    @Environment(AppModel.self) private var model
    @Binding var text: String
    let edge: VerticalEdge
    let content: Content
    @State private var offers: [Suggestion] = []
    /// The word they're for.
    @State private var shown: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if edge == .top, !offers.isEmpty { strip }
            content
                .task(id: text) { await lookUp() }
            if edge == .bottom, !offers.isEmpty { strip }
        }
        .animation(.snappy(duration: 0.2), value: offers)
    }

    private var strip: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(offers) { offer in
                    Button {
                        take(offer)
                    } label: {
                        SuggestionLabel(offer: offer)
                    }
                    .buttonStyle(.plain)
                    .accessibilityIdentifier("suggestion-\(offer.label)")
                }
            }
            .padding(.horizontal, 4)
            .padding(.vertical, 2)
        }
        .scrollIndicators(.hidden)
        .transition(.opacity)
    }

    private func lookUp() async {
        guard let word = TypedWord.last(in: text) else {
            offers = []
            shown = nil
            return
        }
        let local = Mentions.refs(word, in: model.brief)
        // Typing on in the same word narrows what's shown at once, while the rest is asked for.
        if let shown, word.text.hasPrefix(shown), local.isEmpty {
            let typed = word.text.trimmingPrefix(while: { $0 == "@" || $0 == "~" }).lowercased()
            offers = offers.filter { "\($0.label) \($0.value)".lowercased().contains(typed) }
        } else {
            offers = local
        }
        shown = word.text
        if word.isRef { return }
        try? await Task.sleep(for: .milliseconds(120))
        guard !Task.isCancelled else { return }
        let found = await model.suggest(word.text)
        guard !Task.isCancelled, TypedWord.last(in: text)?.text == word.text else { return }
        offers = Array((local + Mentions.fitting(found, for: word)).prefix(8))
    }

    private func take(_ offer: Suggestion) {
        guard let word = TypedWord.last(in: text) else { return }
        let (next, more) = Mentions.take(offer, for: word, in: text)
        if !more { offers = [] }
        text = next
    }
}

private struct SuggestionLabel: View {
    let offer: Suggestion

    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: symbol)
                .imageScale(.small)
                .foregroundStyle(.muted)
            VStack(alignment: .leading, spacing: 0) {
                Text(offer.label)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.ink)
                if let detail = offer.detail {
                    Text(detail)
                        .font(.caption2)
                        .foregroundStyle(.dim)
                }
            }
            .lineLimit(1)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 7)
        .glassEffect(.regular.interactive(), in: .capsule)
        .accessibilityElement(children: .combine)
    }

    private var symbol: String {
        switch offer.kind {
        case .person: "person.crop.circle"
        case .channel: "number"
        case .project: "folder"
        case .path: offer.value.hasPrefix("http") ? "arrow.triangle.pull" : offer.value.hasSuffix("/") ? "folder" : "doc"
        }
    }
}
