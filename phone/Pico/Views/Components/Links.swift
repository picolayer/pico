// Links, read as what they are, as on the Mac (`ui/src/lib/mentions.ts`, `WebLink.svelte`): a
// PR or issue by its number, a Linear or Jira issue by its id, a Slack thread, a Better Stack
// incident, an AWS resource by its name, a Claude artifact by its title; any other page by its site and title, once the Mac has
// looked it up (it loads nothing from the site on the phone).

import SwiftUI
import UIKit

/// What a link is, in a word or two.
struct LinkName: Equatable, Sendable {
    enum Kind: String, Sendable { case pr, issue, linear, jira, slack, incident, aws, artifact }

    var kind: Kind
    var text: String
    /// Where it is: `example/storefront`, `Linear, acme`.
    var place: String

    /// The Mac's `mention`: a link to work, named; nil for any other page.
    static func of(_ url: String) -> LinkName? {
        guard let u = URL(string: url), let rawHost = u.host() else { return nil }
        let host = rawHost.hasPrefix("www.") ? String(rawHost.dropFirst(4)) : rawHost
        let path = u.path().split(separator: "/").map(String.init)
        if host == "github.com", path.count >= 4, path[3].allSatisfy(\.isNumber), !path[3].isEmpty {
            let place = "\(path[0])/\(path[1])"
            if path[2] == "pull" { return LinkName(kind: .pr, text: "#\(path[3])", place: place) }
            if path[2] == "issues" { return LinkName(kind: .issue, text: "#\(path[3])", place: place) }
        }
        if host == "linear.app", path.count >= 3, path[1] == "issue" {
            return LinkName(kind: .linear, text: path[2].uppercased(), place: "Linear, \(path[0])")
        }
        if host.hasSuffix(".atlassian.net"), path.count >= 2, path[0] == "browse" {
            return LinkName(kind: .jira, text: path[1].uppercased(), place: "Jira, \(host.split(separator: ".")[0])")
        }
        if host.hasSuffix("console.aws.amazon.com"), let name = awsName(u) {
            let service = host.hasPrefix("s3.") ? "s3" : (path.first ?? "aws")
            return LinkName(kind: .aws, text: name, place: "AWS \(service.uppercased())")
        }
        if host.hasSuffix("betterstack.com") || host.hasSuffix("betteruptime.com"),
           let at = path.firstIndex(where: { $0 == "incidents" || $0 == "errors" }), at + 1 < path.count {
            return LinkName(kind: .incident, text: "#\(path[at + 1])", place: path[at] == "errors" ? "Better Stack error" : "Better Stack incident")
        }
        if isArtifact(host: host, path: path) {
            return LinkName(kind: .artifact, text: artifact, place: artifact)
        }
        if host.hasSuffix(".slack.com"), path.count >= 2, path[0] == "archives" {
            return LinkName(kind: .slack, text: path.count >= 3 ? "Slack thread" : "Slack channel", place: "Slack, \(host.split(separator: ".")[0])")
        }
        return nil
    }

    /// What a Claude artifact is called when nothing better is known.
    static let artifact = "Claude artifact"

    /// A Claude artifact: `claude.ai/artifact/<id>`, `claude.ai/public/artifacts/<id>`,
    /// `claude.site/artifacts/<id>`.
    private static func isArtifact(host: String, path: [String]) -> Bool {
        if host == "claude.ai" {
            return (path.count >= 2 && path[0] == "artifact") || (path.count >= 3 && path[0] == "public" && path[1] == "artifacts")
        }
        if host == "claude.site" || host.hasSuffix(".claude.site") { return path.count >= 2 && path[0] == "artifacts" }
        return false
    }

    /// The Mac's `mentionTitled`: a Claude artifact named by `title` when it says more than its
    /// address or a generic "Claude Artifact"; other links as `of`.
    static func titled(_ url: String, _ title: String?) -> LinkName? {
        guard var name = of(url), name.kind == .artifact else { return of(url) }
        let t = (title ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        let generic = t.range(of: #"^(claude\s+)?artifacts?$"#, options: [.regularExpression, .caseInsensitive]) != nil
        let address = t.range(of: #"^(https?://)?(www\.)?claude\.(ai|site)/"#, options: [.regularExpression, .caseInsensitive]) != nil
        if !t.isEmpty, !generic, !address, !url.contains(t) { name.text = t }
        return name
    }

    private static func awsName(_ u: URL) -> String? {
        let route = (u.fragment(percentEncoded: false) ?? "").trimmingPrefix("/")
        let source = route.isEmpty ? u.path() : String(route)
        let parts = source.split(whereSeparator: { $0 == "/" || $0 == ":" })
            .map { $0.split(separator: "?").first.map(String.init)?.trimmingCharacters(in: .whitespaces) ?? "" }
            .filter { !$0.isEmpty }
        let generic: Set = ["home", "v3", "v2", "dashboard", "buckets", "queues", "functions", "alarm", "alarmsV2"]
        guard let last = parts.last, !generic.contains(last), !last.contains(".amazonaws.com") else { return nil }
        return last
    }

    /// A link in a word or two: what it is, or its site and path, shortened.
    static func short(_ url: String) -> String {
        if let name = of(url) { return name.text }
        guard let u = URL(string: url), let host = u.host() else { return url }
        let site = host.hasPrefix("www.") ? String(host.dropFirst(4)) : host
        let path = u.path()
        guard path.count > 1 else { return site }
        let shown = site + path
        return shown.count > 40 ? String(shown.prefix(39)) + "…" : shown
    }

    var symbol: String {
        switch kind {
        case .pr: "arrow.triangle.pull"
        case .issue, .linear, .jira: "smallcircle.filled.circle"
        case .slack: "number"
        case .incident: "exclamationmark.triangle"
        case .aws: "cloud"
        case .artifact: "asterisk"
        }
    }

    /// The mark's colour: Claude's orange for an artifact, else quiet.
    var tint: Color { kind == .artifact ? .claude : .muted }
}

/// A link on a card: what it is (named, or the page's title and site), opening it.
struct LinkRow: View {
    @Environment(AppModel.self) private var model
    let url: URL
    /// What the link was called where it came from (an artifact's title), if anything.
    var title: String? = nil

    var body: some View {
        Link(destination: url) {
            HStack(spacing: 10) {
                icon
                    .frame(width: 18, height: 18)
                VStack(alignment: .leading, spacing: 1) {
                    Text(shown)
                        .font(.subheadline.weight(.medium))
                        .foregroundStyle(.ink)
                    if let place {
                        Text(place)
                            .font(.caption)
                            .foregroundStyle(.dim)
                    }
                }
                .lineLimit(1)
                Spacer(minLength: 0)
                Image(systemName: "arrow.up.right")
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(.dim)
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .task { if needsPreview { await model.preview(url.absoluteString) } }
    }

    /// Any other page, or an artifact with no title of its own: ask the Mac what it is.
    private var needsPreview: Bool {
        guard let plain = LinkName.of(url.absoluteString) else { return true }
        return plain.kind == .artifact && LinkName.titled(url.absoluteString, title)?.text == plain.text
    }

    private var name: LinkName? { LinkName.titled(url.absoluteString, title ?? preview?.title) }

    private var preview: LinkPreview? { model.previews[url.absoluteString] ?? nil }

    private var shown: String {
        if let name { return name.text }
        return preview?.title ?? LinkName.short(url.absoluteString)
    }

    private var place: String? {
        if let name { return name.text == name.place ? nil : name.place }
        guard let preview else { return nil }
        return preview.title == nil ? nil : preview.site
    }

    @ViewBuilder private var icon: some View {
        if let name {
            Image(systemName: name.symbol).foregroundStyle(name.tint)
        } else if let data = preview?.icon.flatMap(Self.decode), let image = UIImage(data: data) {
            Image(uiImage: image).resizable().scaledToFit().clipShape(.rect(cornerRadius: 3))
        } else {
            Image(systemName: "globe").foregroundStyle(.muted)
        }
    }

    /// A `data:` URL's bytes.
    static func decode(_ dataURL: String) -> Data? {
        guard dataURL.hasPrefix("data:"), let comma = dataURL.firstIndex(of: ",") else { return nil }
        let meta = dataURL[..<comma]
        let body = String(dataURL[dataURL.index(after: comma)...])
        return meta.hasSuffix(";base64") ? Data(base64Encoded: body) : body.removingPercentEncoding.map { Data($0.utf8) }
    }
}

/// The links in what you're typing, as chips over the prompt: a link to work by its short name
/// (`#518`, `ENG-12`), any other page by its title and icon once the Mac has looked it up. As on
/// the Mac, a link becomes a chip once you've typed on past it; it's sent as you typed it.
struct LinksStrip: View {
    let text: String

    var body: some View {
        let links = Self.links(in: text)
        if !links.isEmpty {
            ScrollView(.horizontal) {
                HStack(spacing: 6) {
                    ForEach(links, id: \.self) { LinkChip(url: $0) }
                }
                .padding(.horizontal, 2)
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
            .accessibilityElement(children: .contain)
            .accessibilityLabel("Links in your message")
        }
    }

    private static let link = try! NSRegularExpression(pattern: #"https?://[^\s<>"'`]+[^\s<>"'`.,;:!?)\]]"#)

    /// The links in `text` you've typed on past (one at the very end may not be whole yet), each once.
    static func links(in text: String) -> [String] {
        let ns = text as NSString
        var out: [String] = []
        for m in link.matches(in: text, range: NSRange(location: 0, length: ns.length)) {
            let end = m.range.location + m.range.length
            guard end < ns.length else { continue }
            let url = ns.substring(with: m.range)
            if !out.contains(url) { out.append(url) }
        }
        return out
    }
}

/// One link in what you're typing: what it is, in a word or two.
private struct LinkChip: View {
    @Environment(AppModel.self) private var model
    let url: String

    var body: some View {
        HStack(spacing: 5) {
            icon.frame(width: 14, height: 14)
            Text(title)
                .font(.footnote.weight(.medium))
                .foregroundStyle(.ink)
                .lineLimit(1)
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 6)
        .frame(maxWidth: 240)
        .glassEffect(in: .capsule)
        .task { if LinkName.of(url).map({ $0.kind == .artifact }) ?? true { await model.preview(url) } }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(title)
        .accessibilityIdentifier("link-chip")
    }

    private var preview: LinkPreview? { model.previews[url] ?? nil }

    private var title: String {
        if let name = LinkName.titled(url, preview?.title) { return name.text }
        return preview?.title ?? LinkName.short(url)
    }

    @ViewBuilder private var icon: some View {
        if let name = LinkName.of(url) {
            Image(systemName: name.symbol).font(.caption2).foregroundStyle(name.tint)
        } else if let data = preview?.icon.flatMap(LinkRow.decode), let image = UIImage(data: data) {
            Image(uiImage: image).resizable().scaledToFit().clipShape(.rect(cornerRadius: 3))
        } else {
            Image(systemName: "globe").font(.caption2).foregroundStyle(.muted)
        }
    }
}
