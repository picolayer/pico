// What you handled, and how: cards put away, decisions made, replies sent. By day, newest first.

import SwiftUI

struct HistoryView: View {
    @Environment(AppModel.self) private var model
    /// What you're looking for: every word in a title, project or what became of it.
    @State private var query = ""

    var body: some View {
        Group {
            if let history = model.history {
                let shown = HistoryItem.matching(query, in: history)
                List {
                    if !history.isEmpty {
                        HStack(spacing: 6) {
                            Image(systemName: "magnifyingglass").foregroundStyle(.dim)
                            TextField("Find in history", text: $query)
                                .textInputAutocapitalization(.never)
                                .autocorrectionDisabled()
                                .submitLabel(.search)
                        }
                        .font(.subheadline)
                        .padding(.horizontal, 12)
                        .frame(minHeight: 36)
                        .background(.raised, in: .capsule)
                        .picoRow()
                        if shown.isEmpty {
                            Text("Nothing you handled matches “\(query.trimmingCharacters(in: .whitespaces))”.")
                                .font(.subheadline)
                                .foregroundStyle(.muted)
                                .picoRow()
                        }
                    }
                    ForEach(days(shown), id: \.day) { day in
                        Section {
                            ForEach(day.items) { item in
                                NavigationLink(value: Route.history(item.key)) {
                                    HistoryRow(item: item)
                                }
                                .picoRow()
                            }
                        } header: {
                            GroupHeader(text: Text(title(for: day.day)))
                        }
                    }
                }
                .picoList()
                .overlay {
                    if history.isEmpty {
                        Text("Cards you put away and decisions you make show up here.")
                            .font(.subheadline)
                            .foregroundStyle(.muted)
                            .multilineTextAlignment(.center)
                            .padding(40)
                    }
                }
            } else {
                ConnectingView()
            }
        }
        .refreshable { await model.loadHistory() }
        // Again whenever the brief changes: what you handle moves here.
        .task(id: model.brief?.cards.count ?? -1) { await model.loadHistory() }
    }

    private struct Day {
        var day: Date
        var items: [HistoryItem]
    }

    private func days(_ items: [HistoryItem]) -> [Day] {
        let calendar = Calendar.current
        let grouped = Dictionary(grouping: items) { calendar.startOfDay(for: $0.at) }
        return grouped.keys.sorted(by: >).map { Day(day: $0, items: grouped[$0]!.sorted { $0.at > $1.at }) }
    }

    private func title(for day: Date) -> String {
        let calendar = Calendar.current
        if calendar.isDateInToday(day) { return String(localized: "Today") }
        if calendar.isDateInYesterday(day) { return String(localized: "Yesterday") }
        return day.formatted(.dateTime.weekday(.wide).month(.wide).day())
    }
}

private struct HistoryRow: View {
    let item: HistoryItem

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            Image(systemName: item.symbol)
                .foregroundStyle(.dim)
                .frame(width: 20)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 5) {
                Text(item.title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
                Text(item.outcome)
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .lineLimit(2)
                HStack(spacing: 8) {
                    if let project = item.project {
                        ProjectChip(name: project)
                    }
                    Spacer(minLength: 0)
                    DevId(id: item.key)
                    Text(item.at, format: .relative(presentation: .named))
                        .font(.caption)
                        .foregroundStyle(.dim)
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

extension HistoryItem {
    /// How it went, as an icon: a decision, sent, not needed, started, went on its own, done.
    var symbol: String {
        let o = outcome.lowercased()
        if key.hasPrefix("d") { return "arrow.triangle.branch" }
        if o.hasPrefix("sent") || o.hasPrefix("reacted") { return "paperplane" }
        if o.hasPrefix("not needed") { return "xmark.bin" }
        if o.hasPrefix("started") { return "play.circle" }
        if o.hasPrefix("went on its own") { return "arrow.uturn.right" }
        return "checkmark.circle"
    }
}

#Preview {
    NavigationStack {
        HistoryView()
    }
    .environment(AppModel.preview())
}

extension HistoryItem {
    /// The items with every word of `query` in their title, project or what became of them (as
    /// the Mac's history finds them).
    static func matching(_ query: String, in items: [HistoryItem]) -> [HistoryItem] {
        let words = query.lowercased().split(whereSeparator: \.isWhitespace)
        guard !words.isEmpty else { return items }
        return items.filter { item in
            let text = [item.title, item.project ?? "", item.outcome].joined(separator: " ").lowercased()
            return words.allSatisfy { text.contains($0) }
        }
    }
}
