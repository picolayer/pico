// What cards and messages show: Markdown, facts, checks, trees.

import SwiftUI

/// Markdown, block by block: headings, lists (nested), quotes, code, tables (also as a database
/// prints them), rules, and paragraphs with inline styles (bold, code, links). Bare links read as
/// what they are (`#518`, `ENG-12`, a Slack thread, a site), and task ids Pico knows (`t24`) open
/// the task. With a `title` (shown over it already), a first heading that only says it again goes.
struct MarkdownView: View {
    @Environment(AppModel.self) private var model: AppModel?
    let blocks: [MarkdownBlock]

    init(_ text: String, title: String? = nil) {
        blocks = MarkdownBlock.withoutTitle(MarkdownBlock.parse(text), title)
    }

    var body: some View {
        let tasks = Set(model?.brief.map { ($0.inProgress + $0.blocked + $0.done).map(\.taskId) } ?? [])
        VStack(alignment: .leading, spacing: 10) {
            ForEach(blocks) { block in
                switch block.kind {
                case .heading(let level):
                    Text(Inline.text(block.text, tasks: tasks))
                        .font(level == 1 ? .title2.bold() : level == 2 ? .title3.bold() : .headline)
                        .padding(.top, 4)
                case .bullet(let marker):
                    HStack(alignment: .firstTextBaseline, spacing: 8) {
                        Text(block.indent > 0 && marker == "•" ? "◦" : marker).foregroundStyle(.muted).monospacedDigit()
                        Text(Inline.text(block.text, tasks: tasks))
                    }
                    .padding(.leading, CGFloat(block.indent) * 18)
                case .quote:
                    Text(Inline.text(block.text, tasks: tasks))
                        .foregroundStyle(.muted)
                        .padding(.leading, 12)
                        .overlay(alignment: .leading) {
                            Capsule().fill(.hairlineStrong).frame(width: 3)
                        }
                case .code:
                    ScrollView(.horizontal) {
                        Text(block.text)
                            .font(.callout.monospaced())
                            .textSelection(.enabled)
                            .padding(12)
                    }
                    .scrollIndicators(.hidden)
                    .background(.raised, in: .rect(cornerRadius: 12))
                case .rule:
                    Rectangle().fill(.hairlineStrong).frame(height: 1).padding(.vertical, 4)
                case .table(let table):
                    TableView(table: table, tasks: tasks)
                case .paragraph:
                    Text(Inline.text(block.text, tasks: tasks))
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// A Markdown table: its header, then its rows, each column aligned as written; a wide one
/// scrolls sideways. One a database printed is values, not prose: its numbers line up.
private struct TableView: View {
    let table: MarkdownTable
    let tasks: Set<Int>

    var body: some View {
        ScrollView(.horizontal) {
            Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 8) {
                GridRow {
                    ForEach(Array(table.header.enumerated()), id: \.offset) { i, cell in
                        Text(Inline.text(cell, tasks: tasks))
                            .fontWeight(.semibold)
                            .gridColumnAlignment(table.alignment(i))
                    }
                }
                Rectangle().fill(.hairline).frame(height: 1).gridCellUnsizedAxes(.horizontal)
                ForEach(Array(table.rows.enumerated()), id: \.offset) { _, row in
                    GridRow {
                        ForEach(Array(row.enumerated()), id: \.offset) { _, cell in
                            Text(Inline.text(cell, tasks: tasks))
                        }
                    }
                }
            }
            .font(.subheadline)
            .monospacedDigit()
            .fixedSize()
            .padding(12)
        }
        .scrollIndicators(.hidden)
        .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(.hairline, lineWidth: 1))
    }
}

struct MarkdownTable: Equatable, Sendable {
    enum Align: Equatable, Sendable { case leading, center, trailing }

    var header: [String]
    var aligns: [Align]
    var rows: [[String]]
    /// As a database printed it (`psql`, MySQL), not written in Markdown.
    var printed = false

    func alignment(_ column: Int) -> HorizontalAlignment {
        switch aligns.indices.contains(column) ? aligns[column] : .leading {
        case .leading: .leading
        case .center: .center
        case .trailing: .trailing
        }
    }

    /// `| a | b |` → ["a", "b"]. Without `outer` (psql prints no pipes at the ends), a pipe at
    /// the start is an empty first cell.
    static func cells(_ line: String, outer: Bool = true) -> [String] {
        var line = line.trimmingCharacters(in: .whitespaces)
        if outer, line.hasPrefix("|") { line.removeFirst() }
        if outer, line.hasSuffix("|") { line.removeLast() }
        return line.split(separator: "|", omittingEmptySubsequences: false).map { $0.trimmingCharacters(in: .whitespaces) }
    }

    /// `----+----` (psql) or `+----+----+` (MySQL and others): a table's rule as a database prints it.
    static func isPrintedRule(_ line: String) -> Bool {
        line.trimmingCharacters(in: .whitespaces).wholeMatch(of: #/\+?-+(\+-+)+\+?/#) != nil
    }

    /// A number as a database prints one (right-aligned, so the digits line up).
    static func isNumber(_ cell: String) -> Bool {
        cell.wholeMatch(of: #/[-+]?(\d[\d,]*)?\.?\d+([eE][-+]?\d+)?%?/#) != nil
    }

    /// A table as a database prints it, from `lines[start]`: psql's header over `---+---`, or one
    /// boxed in `+---+---+`. Its rows run to a blank line or one without a `|`; nil when it
    /// isn't one. Also the line after it.
    static func printed(_ lines: [String], at start: Int) -> (table: MarkdownTable, next: Int)? {
        func at(_ k: Int) -> String { k < lines.count ? lines[k] : "" }
        let boxed = isPrintedRule(at(start)) && at(start + 1).contains("|") && isPrintedRule(at(start + 2))
        guard boxed || at(start).contains("|") && isPrintedRule(at(start + 1)) else { return nil }
        let headerLine = boxed ? start + 1 : start
        let header = cells(at(headerLine), outer: boxed)
        var rows: [[String]] = []
        var i = headerLine + 2
        while i < lines.count, !at(i).trimmingCharacters(in: .whitespaces).isEmpty {
            if isPrintedRule(at(i)) {
                i += 1
                continue
            }
            guard at(i).contains("|") else { break }
            let row = cells(at(i), outer: boxed)
            rows.append(header.indices.map { $0 < row.count ? row[$0] : "" })
            i += 1
        }
        let aligns: [Align] = header.indices.map { k in
            let column = rows.map { $0[k] }.filter { !$0.isEmpty }
            return !column.isEmpty && column.allSatisfy(isNumber) ? .trailing : .leading
        }
        return (MarkdownTable(header: header, aligns: aligns, rows: rows, printed: true), i)
    }

    /// `|---|:--:|--:|`: how each column aligns; nil when it isn't a table's second line.
    static func aligns(_ line: String) -> [Align]? {
        let cells = cells(line)
        guard !cells.isEmpty, line.contains("-"), line.contains("|") || cells.count > 1 else { return nil }
        var out: [Align] = []
        for cell in cells {
            guard !cell.isEmpty, cell.allSatisfy({ $0 == "-" || $0 == ":" }), cell.contains("-") else { return nil }
            out.append(cell.hasPrefix(":") && cell.hasSuffix(":") ? .center : cell.hasSuffix(":") ? .trailing : .leading)
        }
        return out
    }
}

/// Text in a line: Markdown's inline styles, bare links named, task ids linked.
enum Inline {
    static func text(_ text: String, tasks: Set<Int> = []) -> AttributedString {
        let text = breaks(text)
        let marked = linkTasks(linkBare(text), known: tasks)
        guard var out = try? AttributedString(markdown: marked, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace)) else {
            return AttributedString(text)
        }
        // Links in the ink, as everything is, but underlined: they read as links.
        for run in out.runs where run.link != nil {
            out[run.range].underlineStyle = .single
        }
        return out
    }

    /// A Slack message's emphasis as Markdown: `*bold*` → `**bold**`, `~struck~` → `~~struck~~`
    /// (`_italic_` is Markdown's too). Only around words (`snake_case` and `2 * 3` stay as they
    /// are), and never inside `code` or a link, though it can be around them.
    static func slack(_ text: String) -> String {
        let ns = text as NSString
        let all = NSRange(location: 0, length: ns.length)
        // Where emphasis can't be: code and links, filled in so they match nothing.
        let masked = NSMutableString(string: text)
        for m in slackCode.matches(in: text, range: all) {
            let inner = NSRange(location: m.range.location + 1, length: m.range.length - 2)
            masked.replaceCharacters(in: inner, with: String(repeating: "x", count: inner.length))
        }
        let shown = masked as String
        for m in slackLink.matches(in: shown, range: all) {
            masked.replaceCharacters(in: m.range, with: String(repeating: "x", count: m.range.length))
        }
        // Each mark, from the end, so the places before it stay put.
        var marks: [(at: Int, mark: String)] = []
        for (regex, mark) in [(slackBold, "**"), (slackStrike, "~~")] {
            for m in regex.matches(in: masked as String, range: all) {
                marks.append((m.range.location, mark))
                marks.append((m.range.location + m.range.length - 1, mark))
            }
        }
        let out = NSMutableString(string: text)
        for (at, mark) in marks.sorted(by: { $0.at > $1.at }) {
            out.replaceCharacters(in: NSRange(location: at, length: 1), with: mark)
        }
        return out as String
    }

    private static let slackCode = try! NSRegularExpression(pattern: #"`[^`\n]+`"#)
    private static let slackLink = try! NSRegularExpression(pattern: #"https?://[^\s<>"'`]+[^\s<>"'`.,;:!?)\]*]|<[^>\s]+>"#)
    private static let slackBold = try! NSRegularExpression(pattern: #"(?<![\w*])\*(?=[^\s*])[^\n]*?[^\s*]\*(?![\w*])"#)
    private static let slackStrike = try! NSRegularExpression(pattern: #"(?<![\w~])~(?=[^\s~])[^\n]*?[^\s~]~(?![\w~])"#)

    private static let bare = try! NSRegularExpression(pattern: #"(?<![(<\[])https?://[^\s<>)\]]+"#)
    private static let task = try! NSRegularExpression(pattern: #"(?<![\w./#@\[-])t(\d{1,6})(?![\w-]|\.\w|/|\])"#)

    /// Bare links as Markdown links, named for what they are (outside `code`, and not ones that
    /// are already a link's target).
    static func linkBare(_ text: String) -> String {
        outsideCode(text) { part in
            replace(bare, in: part) { match in
                var url = match[0]
                var tail = ""
                while let last = url.last, ".,;:!?'\"".contains(last) {
                    tail = String(last) + tail
                    url.removeLast()
                }
                return "[\(LinkName.short(url))](\(url))\(tail)"
            }
        }
    }

    /// `<br>` (`<br/>`, `<br />`) as the line break workers mean by it, outside code; none at the
    /// ends. It's the one HTML tag read: anything else shows as written.
    static func breaks(_ text: String) -> String {
        let out = outsideCode(text) { part in replace(lineBreak, in: part) { _ in "\n" } }
        return out == text ? text : out.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    /// A line that's only `<br>`s: nothing, as a blank line is.
    static func onlyBreaks(_ line: String) -> Bool {
        let ns = line as NSString
        return !line.isEmpty && lineBreak.stringByReplacingMatches(in: line, range: NSRange(location: 0, length: ns.length), withTemplate: "")
            .trimmingCharacters(in: .whitespaces).isEmpty
    }

    private static let lineBreak = try! NSRegularExpression(pattern: "<br\\s*/?>", options: .caseInsensitive)

    /// `t24`, when Pico knows task 24, as a link that opens it.
    static func linkTasks(_ text: String, known: Set<Int>) -> String {
        guard !known.isEmpty else { return text }
        return outsideCode(text) { part in
            replace(task, in: part) { match in
                guard let n = Int(match[1]), known.contains(n) else { return match[0] }
                return "[t\(n)](pico://task/\(n))"
            }
        }
    }

    /// Each match of `regex` in `text` replaced by what `with` makes of its groups.
    private static func replace(_ regex: NSRegularExpression, in text: String, with: ([String]) -> String) -> String {
        let ns = text as NSString
        var out = ""
        var at = 0
        for m in regex.matches(in: text, range: NSRange(location: 0, length: ns.length)) {
            out += ns.substring(with: NSRange(location: at, length: m.range.location - at))
            let groups = (0..<m.numberOfRanges).map { m.range(at: $0).location == NSNotFound ? "" : ns.substring(with: m.range(at: $0)) }
            out += with(groups)
            at = m.range.location + m.range.length
        }
        return out + ns.substring(from: at)
    }

    /// `change` applied to the parts of `text` outside backticks.
    private static func outsideCode(_ text: String, _ change: (String) -> String) -> String {
        let parts = text.split(separator: "`", omittingEmptySubsequences: false)
        guard parts.count > 1 else { return change(text) }
        return parts.enumerated().map { i, p in i.isMultiple(of: 2) ? change(String(p)) : String(p) }.joined(separator: "`")
    }
}

struct MarkdownBlock: Identifiable, Equatable, Sendable {
    enum Kind: Equatable, Sendable {
        case heading(Int)
        case bullet(String)
        case quote
        case code
        case rule
        case table(MarkdownTable)
        case paragraph
    }

    var id: Int
    var kind: Kind
    var text: String
    /// How deep a list item is nested.
    var indent = 0

    static func parse(_ text: String) -> [MarkdownBlock] {
        var blocks: [MarkdownBlock] = []
        var paragraph: [String] = []
        var code: [String]?
        func add(_ kind: Kind, _ text: String, indent: Int = 0) {
            blocks.append(MarkdownBlock(id: blocks.count, kind: kind, text: text, indent: indent))
        }
        func flush() {
            if !paragraph.isEmpty {
                add(.paragraph, paragraph.joined(separator: "\n"))
                paragraph = []
            }
        }
        let lines = text.components(separatedBy: "\n")
        var i = 0
        while i < lines.count {
            let raw = lines[i]
            i += 1
            let line = raw.trimmingCharacters(in: .whitespaces)
            let indent = raw.prefix(while: { $0 == " " || $0 == "\t" }).reduce(0) { $0 + ($1 == "\t" ? 4 : 1) } / 2
            if line.hasPrefix("```") {
                if let lines = code {
                    add(.code, lines.joined(separator: "\n"))
                    code = nil
                } else {
                    flush()
                    code = []
                }
                continue
            }
            if code != nil {
                code?.append(raw)
                continue
            }
            if let printed = MarkdownTable.printed(lines, at: i - 1) {
                flush()
                add(.table(printed.table), line)
                i = printed.next
            } else if line.isEmpty || Inline.onlyBreaks(line) {
                flush()
            } else if line.contains("|"), i < lines.count, let aligns = MarkdownTable.aligns(lines[i]) {
                flush()
                var rows: [[String]] = []
                i += 1
                while i < lines.count, lines[i].contains("|"), !lines[i].trimmingCharacters(in: .whitespaces).isEmpty {
                    rows.append(MarkdownTable.cells(lines[i]))
                    i += 1
                }
                add(.table(MarkdownTable(header: MarkdownTable.cells(line), aligns: aligns, rows: rows)), line)
            } else if line.count >= 3, Set(line.filter { $0 != " " }).count == 1, let c = line.first, "-*_".contains(c) {
                flush()
                add(.rule, "")
            } else if let hashes = line.firstIndex(where: { $0 != "#" }), line.hasPrefix("#"),
                      line[hashes] == " ", line.distance(from: line.startIndex, to: hashes) <= 6 {
                flush()
                add(.heading(line.distance(from: line.startIndex, to: hashes)), String(line[hashes...]).trimmingCharacters(in: .whitespaces))
            } else if line.hasPrefix("- ") || line.hasPrefix("* ") || line.hasPrefix("• ") {
                flush()
                add(.bullet("•"), String(line.dropFirst(2)), indent: indent)
            } else if let dot = line.firstIndex(of: "."), line[..<dot].allSatisfy(\.isNumber), !line[..<dot].isEmpty,
                      line[line.index(after: dot)...].hasPrefix(" ") {
                flush()
                add(.bullet(String(line[...dot])), String(line[line.index(dot, offsetBy: 2)...]), indent: indent)
            } else if line.hasPrefix(">") {
                flush()
                add(.quote, String(line.dropFirst()).trimmingCharacters(in: .whitespaces))
            } else {
                paragraph.append(line)
            }
        }
        if let lines = code { add(.code, lines.joined(separator: "\n")) }
        flush()
        return blocks
    }

    /// `blocks` without their first heading when it only says `title` again (it's shown over
    /// them already).
    static func withoutTitle(_ blocks: [MarkdownBlock], _ title: String?) -> [MarkdownBlock] {
        guard let title, let first = blocks.first, case .heading = first.kind else { return blocks }
        func plain(_ s: String) -> String {
            s.lowercased().split { !$0.isLetter && !$0.isNumber }.joined(separator: " ")
        }
        let heading = String(Inline.text(first.text).characters)
        return plain(heading) == plain(title) ? Array(blocks.dropFirst()) : blocks
    }
}

/// Key facts to scan: label on the left, value on the right, coloured by how it reads.
struct FactsView: View {
    let facts: [Fact]

    var body: some View {
        Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 8) {
            ForEach(facts, id: \.self) { fact in
                GridRow {
                    Text(fact.label)
                        .foregroundStyle(.muted)
                    Text(fact.value)
                        .fontWeight(.medium)
                        .foregroundStyle(fact.tone.color)
                        .gridColumnAlignment(.trailing)
                        .frame(maxWidth: .infinity, alignment: .trailing)
                }
                .font(.subheadline)
            }
        }
        .padding(14)
        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairline, lineWidth: 1))
    }
}

/// A tree the lead drew instead of describing it.
struct TreeView: View {
    let rows: [TreeRow]

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
                HStack(spacing: 6) {
                    Image(systemName: row.depth == 0 ? "folder" : "arrow.turn.down.right")
                        .imageScale(.small)
                        .foregroundStyle(.dim)
                    Text(row.label)
                        .foregroundStyle(row.tone.color)
                    if let note = row.note {
                        Text(note).foregroundStyle(.muted)
                    }
                }
                .font(.subheadline)
                .padding(.leading, CGFloat(row.depth) * 16)
            }
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairline, lineWidth: 1))
    }
}

struct VisualView: View {
    let visual: Visual

    var body: some View {
        switch visual {
        case .tree(let rows): TreeView(rows: rows)
        case .facts(let facts): FactsView(facts: facts)
        }
    }
}

/// What was verified: each check with its result; the evidence on a tap.
struct ChecksView: View {
    let checks: [Check]

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(checks.enumerated()), id: \.offset) { i, check in
                if i > 0 { Rectangle().fill(.hairline).frame(height: 1).padding(.leading, 32) }
                CheckRow(check: check)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 4)
        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairline, lineWidth: 1))
    }
}

private struct CheckRow: View {
    let check: Check
    @State private var open = false

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Button {
                withAnimation(.snappy) { open.toggle() }
            } label: {
                HStack(alignment: .firstTextBaseline, spacing: 10) {
                    Image(systemName: symbol)
                        .foregroundStyle(color)
                        .frame(width: 22)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(check.name).font(.subheadline.weight(.medium))
                        if let summary = check.summary {
                            Text(summary).font(.footnote).foregroundStyle(.muted)
                        }
                        if let fix = check.fix, check.status == .fail {
                            Text(fix).font(.footnote).foregroundStyle(.amber)
                        }
                    }
                    Spacer(minLength: 0)
                    if check.detail != nil {
                        Image(systemName: "chevron.right")
                            .font(.footnote.weight(.semibold))
                            .foregroundStyle(.dim)
                            .rotationEffect(.degrees(open ? 90 : 0))
                    }
                }
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .disabled(check.detail == nil)
            .accessibilityHint(check.detail == nil ? Text("") : Text("Shows the evidence"))

            if open, let detail = check.detail {
                ScrollView(.horizontal) {
                    Text(detail)
                        .font(.caption.monospaced())
                        .textSelection(.enabled)
                        .padding(10)
                }
                .scrollIndicators(.hidden)
                .background(.raised, in: .rect(cornerRadius: 10))
                if let url = check.url.flatMap(URL.init(string:)) {
                    Link(destination: url) {
                        Label("Full run", systemImage: "arrow.up.right.square")
                    }
                    .font(.footnote)
                }
            }
        }
        .padding(.vertical, 10)
    }

    private var symbol: String {
        switch check.status {
        case .pass: "checkmark.circle.fill"
        case .fail: "xmark.circle.fill"
        case .skip: "minus.circle"
        }
    }

    private var color: Color {
        switch check.status {
        case .pass: .green
        case .fail: .red
        case .skip: .dim
        }
    }
}

/// A section of a detail screen: a small heading over its content.
struct DetailSection<Content: View>: View {
    let title: LocalizedStringKey
    @ViewBuilder var content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(title)
                .font(.footnote.weight(.semibold))
                .foregroundStyle(.muted)
                .accessibilityAddTraits(.isHeader)
            content
        }
    }
}

#Preview {
    ScrollView {
        VStack(alignment: .leading, spacing: 20) {
            MarkdownView("# Heading\nSome **bold** and `code`.\n\n- one\n- two\n\n1. first\n2. second\n\n> quoted\n\n```\nlet x = 1\n```")
            FactsView(facts: [Fact(label: "CI on main", value: "passing", tone: .ok), Fact(label: "5xx rate", value: "2.3%", tone: .bad)])
            ChecksView(checks: [Check(name: "cargo test", status: .pass, summary: "228 passed", detail: "test result: ok")])
            TreeView(rows: [TreeRow(depth: 0, label: "code", note: "3 repos"), TreeRow(depth: 1, label: "pico", note: "git repo")])
        }
        .padding()
    }
}
