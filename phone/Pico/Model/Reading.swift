// How things read, as the Mac reads them: a long question as a headline and points, and Slack
// links for the Slack app (a message, or a DM with whoever sent it).

import Foundation

enum Question {
    /// A long question as a headline and the rest: "Which cleanup should I run? (1) Delete … (2) …"
    /// becomes "Which cleanup should I run?" with the explanation below it, one numbered point per
    /// line. A short question stays whole (the Mac's `splitQuestion`).
    static func split(_ question: String) -> (title: String, rest: String?) {
        let q = question.split(whereSeparator: \.isWhitespace).joined(separator: " ")
        guard q.count > 110 else { return (q, nil) }
        // The first sentence that ends in "?" (or failing that "." or ":"), if it's short enough.
        let chars = Array(q)
        func end(_ marks: Set<Character>) -> Int? {
            chars.indices.first { marks.contains(chars[$0]) && ($0 + 1 == chars.count || chars[$0 + 1] == " ") }
        }
        let cut: Int
        if let mark = end(["?"]), mark < 160 {
            cut = mark + 1
        } else if let mark = end([".", ":"]) {
            cut = mark + 1
        } else {
            return (q, nil)
        }
        guard cut <= 160, cut < chars.count else { return (q, nil) }
        let rest = String(chars[cut...])
            .replacing(#/\s*\((\d+)\)\s+/#) { "\n(\($0.1)) " }
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return (String(chars[..<cut]), rest.isEmpty ? nil : rest)
    }
}

extension Decision {
    /// What it asks, in a line or two (a long question's first sentence).
    var headline: String { Question.split(question).title }

    /// Why it needs you: the rest of a long question, one point a line, then its context.
    var why: String? {
        let parts = [Question.split(question).rest, context].compactMap { $0?.isEmpty == false ? $0 : nil }
        return parts.isEmpty ? nil : parts.joined(separator: "\n\n")
    }
}

enum SlackLink {
    /// The Slack app's link for `url` (a message, a thread's reply, a channel, or someone: a DM
    /// with them), given the workspace's id; nil when it isn't a Slack link to one of those
    /// (the Mac's `slackAppLink`).
    static func app(_ url: URL, team: String) -> URL? {
        guard url.host()?.hasSuffix(".slack.com") == true else { return nil }
        let parts = url.pathComponents.filter { $0 != "/" }
        guard parts.count >= 2 else { return nil }
        var app = URLComponents()
        app.scheme = "slack"
        // Someone (`/team/U123`): a DM with them.
        if parts[0] == "team", parts[1].wholeMatch(of: #/[UW][A-Z0-9]+/#) != nil {
            app.host = "user"
            app.queryItems = [URLQueryItem(name: "team", value: team), URLQueryItem(name: "id", value: parts[1])]
            return app.url
        }
        guard parts[0] == "archives", parts[1].wholeMatch(of: #/[CDG][A-Z0-9]+/#) != nil else { return nil }
        app.host = "channel"
        var query = [URLQueryItem(name: "team", value: team), URLQueryItem(name: "id", value: parts[1])]
        if parts.count > 2, let digits = parts[2].wholeMatch(of: #/p(\d{7,})/#)?.1 {
            let ts = "\(digits.dropLast(6)).\(digits.suffix(6))"
            query.append(URLQueryItem(name: "message", value: ts))
            let thread = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems?.first { $0.name == "thread_ts" }?.value
            if let thread, thread != ts { query.append(URLQueryItem(name: "thread_ts", value: thread)) }
        }
        app.queryItems = query
        return app.url
    }

    /// Where a card's Slack message came from, as links in its workspace: who said it (a DM with
    /// them) and where (the conversation). Nil without a link to the message itself.
    static func places(_ source: CardSource) -> (person: URL?, place: URL?) {
        guard let url = source.url.flatMap(URL.init(string:)), let host = url.host(), host.hasSuffix(".slack.com") else {
            return (nil, nil)
        }
        return (
            source.fromId.flatMap { URL(string: "https://\(host)/team/\($0)") },
            source.channel.flatMap { URL(string: "https://\(host)/archives/\($0)") }
        )
    }
}
