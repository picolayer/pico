// What cards and messages show: Markdown, facts, checks, trees.

import SwiftUI

/// Markdown, block by block: headings, lists, quotes, code, and paragraphs with inline styles
/// (bold, code, links).
struct MarkdownView: View {
    let blocks: [MarkdownBlock]

    init(_ text: String) {
        blocks = MarkdownBlock.parse(text)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            ForEach(blocks) { block in
                switch block.kind {
                case .heading(let level):
                    Text(inline(block.text))
                        .font(level == 1 ? .title2.bold() : level == 2 ? .title3.bold() : .headline)
                        .padding(.top, 4)
                case .bullet(let marker):
                    HStack(alignment: .firstTextBaseline, spacing: 8) {
                        Text(marker).foregroundStyle(.muted).monospacedDigit()
                        Text(inline(block.text))
                    }
                case .quote:
                    Text(inline(block.text))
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
                case .paragraph:
                    Text(inline(block.text))
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func inline(_ text: String) -> AttributedString {
        (try? AttributedString(markdown: text, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace)))
            ?? AttributedString(text)
    }
}

struct MarkdownBlock: Identifiable, Equatable, Sendable {
    enum Kind: Equatable, Sendable {
        case heading(Int)
        case bullet(String)
        case quote
        case code
        case paragraph
    }

    var id: Int
    var kind: Kind
    var text: String

    static func parse(_ text: String) -> [MarkdownBlock] {
        var blocks: [MarkdownBlock] = []
        var paragraph: [String] = []
        var code: [String]?
        func add(_ kind: Kind, _ text: String) {
            blocks.append(MarkdownBlock(id: blocks.count, kind: kind, text: text))
        }
        func flush() {
            if !paragraph.isEmpty {
                add(.paragraph, paragraph.joined(separator: "\n"))
                paragraph = []
            }
        }
        for raw in text.components(separatedBy: "\n") {
            let line = raw.trimmingCharacters(in: .whitespaces)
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
            if line.isEmpty {
                flush()
            } else if let hashes = line.firstIndex(where: { $0 != "#" }), line.hasPrefix("#"),
                      line[hashes] == " ", line.distance(from: line.startIndex, to: hashes) <= 6 {
                flush()
                add(.heading(line.distance(from: line.startIndex, to: hashes)), String(line[hashes...]).trimmingCharacters(in: .whitespaces))
            } else if line.hasPrefix("- ") || line.hasPrefix("* ") || line.hasPrefix("• ") {
                flush()
                add(.bullet("•"), String(line.dropFirst(2)))
            } else if let dot = line.firstIndex(of: "."), line[..<dot].allSatisfy(\.isNumber), !line[..<dot].isEmpty,
                      line[line.index(after: dot)...].hasPrefix(" ") {
                flush()
                add(.bullet(String(line[...dot])), String(line[line.index(dot, offsetBy: 2)...]))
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
            TreeView(rows: [TreeRow(depth: 0, label: "code", note: "3 repos"), TreeRow(depth: 1, label: "monism", note: "git repo")])
        }
        .padding()
    }
}
