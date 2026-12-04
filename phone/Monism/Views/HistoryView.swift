// What you handled, and how: cards put away, decisions made, replies sent. By day, newest first.

import SwiftUI

struct HistoryView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Group {
            if let history = model.history {
                List {
                    ForEach(days(history), id: \.day) { day in
                        Section {
                            ForEach(day.items) { item in
                                HistoryRow(title: item.title, outcome: item.outcome, project: item.project, at: item.at)
                                    .monismRow()
                            }
                        } header: {
                            GroupHeader(text: Text(title(for: day.day)))
                        }
                    }
                }
                .monismList()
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
    let title: String
    let outcome: String
    let project: String?
    let at: Date

    var body: some View {
        VStack(alignment: .leading, spacing: 5) {
            Text(title)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(.ink)
                .lineLimit(2)
            Text(outcome)
                .font(.subheadline)
                .foregroundStyle(.muted)
                .lineLimit(2)
            HStack(spacing: 8) {
                if let project {
                    ProjectChip(name: project)
                }
                Spacer(minLength: 0)
                Text(at, format: .dateTime.hour().minute())
                    .font(.caption)
                    .foregroundStyle(.dim)
            }
        }
        .accessibilityElement(children: .combine)
    }
}

#Preview {
    NavigationStack {
        HistoryView()
    }
    .environment(AppModel.preview())
}
