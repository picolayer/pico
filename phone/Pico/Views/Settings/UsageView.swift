// Settings → Usage: each agent account's plan (its 5-hour and weekly windows, as the agent last
// said) and what Pico used of it: the lead's steps and the workers' turns. Looked at again while
// it's open.

import SwiftUI

struct UsageView: View {
    @Environment(AppModel.self) private var model
    @Bindable private var look = Appearance.shared
    @State private var days = 7
    @State private var by = SpendBy.projects

    var body: some View {
        Form {
            Section {
                Picker("Around the gear", selection: $look.usageShows) {
                    ForEach(UsageShows.allCases) { Text($0.title).tag($0) }
                }
                .pickerStyle(.segmented)
                .listRowBackground(Color.clear)
                .listRowInsets(EdgeInsets())
                .accessibilityIdentifier("usage-shows")
            } header: {
                Text("Around the gear")
            } footer: {
                Text("How much of the plan is used, or how much is left. It turns yellow, then red, when little is left either way.")
            }
            if let usage = model.usage {
                if usage.agents.isEmpty {
                    Text("No agents yet.").foregroundStyle(.muted)
                }
                ForEach(usage.agents) { agent in
                    Section {
                        ForEach(windows(agent), id: \.label) { window in
                            WindowRow(label: window.label, window: window.window)
                        }
                        if windows(agent).isEmpty {
                            Text(agent.kind == "claude"
                                ? "Its plan shows once it has worked: Claude Code says how much is used with each answer."
                                : "Its plan isn't read yet.")
                                .font(.footnote)
                                .foregroundStyle(.muted)
                        }
                        LabeledContent("24 hours", value: Self.spent(agent.day))
                        LabeledContent("7 days", value: Self.spent(agent.week))
                    } header: {
                        HStack {
                            Text(agent.name)
                            if let account = agent.account { Text("as \(account)").foregroundStyle(.dim) }
                            Spacer()
                            if let limit = agent.limit {
                                Group {
                                    if let at = limit.resetsAt {
                                        Text("Out, back \(at, format: .relative(presentation: .named))")
                                    } else {
                                        Text("Out of usage")
                                    }
                                }
                                .foregroundStyle(.red)
                            } else if let seen = agent.seenAt {
                                Text("as of \(seen, format: .relative(presentation: .named))").foregroundStyle(.dim)
                            }
                        }
                        .textCase(nil)
                    }
                }
            } else {
                ProgressView()
            }
            Section {} footer: {
                Text("Each agent's plan, as the agent last said, and what Pico used of it. Costs are at API prices; a plan covers them.")
            }
            WhereItWent(days: $days, by: $by)
        }
        .navigationTitle("Usage")
        .navigationBarTitleDisplayMode(.inline)
        .refreshable {
            await model.loadUsage()
            await model.loadSpend(days: days)
        }
        .task {
            while !Task.isCancelled {
                await model.loadUsage()
                try? await Task.sleep(for: .seconds(30))
            }
        }
        .task(id: days) {
            while !Task.isCancelled {
                await model.loadSpend(days: days)
                try? await Task.sleep(for: .seconds(60))
            }
        }
    }

    private func windows(_ a: AgentUsage) -> [(label: String, window: PlanWindow)] {
        [
            (String(localized: "5-hour"), a.fiveHour),
            (String(localized: "Weekly"), a.sevenDay),
            (String(localized: "Weekly, past the plan"), a.sevenDayOverage),
        ].compactMap { label, w in w.map { (label, $0) } }
    }

    /// "$18.42 · 3.4M tokens (85% cached) · 148 steps".
    static func spent(_ s: Spent) -> String {
        guard s.steps > 0 else { return String(localized: "nothing") }
        let cached = s.tokens > 0 && s.cachedTokens > 0 ? " (\(Int((Double(s.cachedTokens) / Double(s.tokens) * 100).rounded()))% cached)" : ""
        let steps = s.steps == 1 ? String(localized: "1 step") : String(localized: "\(s.steps) steps")
        return "\(s.costUsd.formatted(.currency(code: "USD"))) · \(count(s.tokens)) tokens\(cached) · \(steps)"
    }

    /// 1234 → "1.2k", 3400000 → "3.4M".
    static func count(_ n: Int) -> String {
        if n < 1000 { return "\(n)" }
        if n < 1_000_000 { return String(format: "%.1fk", Double(n) / 1000) }
        return String(format: "%.1fM", Double(n) / 1_000_000)
    }
}

enum SpendBy: String, CaseIterable, Identifiable {
    case projects, refs, tasks, cards
    var id: Self { self }

    var title: String {
        switch self {
        case .projects: String(localized: "Projects")
        case .refs: String(localized: "PRs")
        case .tasks: String(localized: "Tasks")
        case .cards: String(localized: "Cards")
        }
    }

    func items(_ r: SpendReport) -> [SpendItem] {
        switch self {
        case .projects: r.projects
        case .refs: r.refs
        case .tasks: r.tasks
        case .cards: r.cards
        }
    }
}

/// Where the tokens and the time went, as on the Mac: per project, PR or issue, task and card,
/// and what a System-1 model (a fast classifier) could have done instead.
private struct WhereItWent: View {
    @Environment(AppModel.self) private var model
    @Binding var days: Int
    @Binding var by: SpendBy

    var body: some View {
        Section {
            Picker("Over the last", selection: $days) {
                Text("24 hours").tag(1)
                Text("7 days").tag(7)
                Text("30 days").tag(30)
            }
            .pickerStyle(.segmented)
            .listRowBackground(Color.clear)
            .listRowInsets(EdgeInsets())
            .accessibilityIdentifier("spend-days")
            if let r = model.spend {
                SpendRow(title: String(localized: "All of it"), spend: r.total)
                LabeledContent("A System-1 model could do") {
                    Text("\(r.total.system1Percent)% · \(r.total.system1CostUsd.formatted(.currency(code: "USD"))) · \(UsageView.count(r.total.system1Tokens)) tokens")
                }
                .accessibilityIdentifier("spend-system1")
            } else {
                ProgressView()
            }
        } header: {
            Text("Where it went")
        } footer: {
            Text("A System-1 model could do the steps that only picked or sorted: nothing to do, put away, merged, recommended, moved. Your time is reading cards and writing to Pico, here and on the Mac.")
        }
        Section {
            Picker("By", selection: $by) {
                ForEach(SpendBy.allCases) { Text($0.title).tag($0) }
            }
            .pickerStyle(.segmented)
            .listRowBackground(Color.clear)
            .listRowInsets(EdgeInsets())
            .accessibilityIdentifier("spend-by")
            if let r = model.spend {
                let items = by.items(r)
                ForEach(items) { item in
                    SpendRow(
                        title: item.title.isEmpty ? item.id : item.title,
                        id: item.kind == "project" ? nil : item.id,
                        spend: item.spend,
                        signs: item.why?.signs ?? []
                    )
                }
                if items.isEmpty {
                    Text("Nothing yet in this time.").font(.footnote).foregroundStyle(.muted)
                }
            }
        } footer: {
            Text("Projects and tasks add up to the whole; a card or a PR counts all the work behind it, so they overlap.")
        }
        if by == .projects, let unowned = model.spend?.unowned, !unowned.isEmpty {
            Section {
                ForEach(unowned) { item in
                    SpendRow(title: item.title, id: SpendRow.each(item.spend), spend: item.spend)
                }
            } header: {
                Text("With no project")
            } footer: {
                Text("Work that ran in a whole code folder rather than one project, by folder; and steps that started no work, by what started them. With how many steps, and how big: a big step is a big context.")
            }
        }
    }
}

/// One thing and what it cost: money and tokens, then whose time it took.
struct SpendRow: View {
    let title: String
    var id: String?
    let spend: Spend
    /// Why it cost what it did, for a task: "started 3 subagents".
    var signs: [String] = []

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            HStack(alignment: .firstTextBaseline) {
                Text(title).lineLimit(1)
                Spacer()
                Text("\(spend.costUsd.formatted(.currency(code: "USD"))) · \(UsageView.count(spend.tokens))")
                    .monospacedDigit()
                    .foregroundStyle(.muted)
            }
            Text(Self.times(spend, id: id))
                .font(.caption)
                .foregroundStyle(.dim)
            if !signs.isEmpty {
                Text(signs.joined(separator: " · "))
                    .font(.caption)
                    .foregroundStyle(.muted)
            }
        }
        .accessibilityElement(children: .combine)
    }

    /// "t58 · agents 1h 04m · you 6m · waited on you 40m · 6% System-1".
    static func times(_ s: Spend, id: String? = nil) -> String {
        var parts = [String]()
        if let id { parts.append(id) }
        parts.append(String(localized: "agents \(duration(s.agentMs))"))
        parts.append(String(localized: "you \(duration(s.userMs))"))
        if s.waitedMs > 0 { parts.append(String(localized: "waited on you \(duration(s.waitedMs))")) }
        if s.system1Tokens > 0 { parts.append(String(localized: "\(s.system1Percent)% System-1")) }
        return parts.joined(separator: " · ")
    }

    /// "4 steps, 100.0k tokens each": how many steps, and how big, as on the Mac.
    static func each(_ s: Spend) -> String {
        guard s.steps > 0 else { return "" }
        let size = UsageView.count(Int((Double(s.tokens) / Double(s.steps)).rounded()))
        return s.steps == 1
            ? String(localized: "1 step, \(size) tokens each")
            : String(localized: "\(s.steps) steps, \(size) tokens each")
    }

    /// "1h 05m", "4m", "12s", as on the Mac.
    static func duration(_ ms: Int) -> String {
        let s = ms / 1000
        if s < 60 { return "\(s)s" }
        if s < 3600 { return "\(s / 60)m" }
        return "\(s / 3600)h \(String(format: "%02d", (s % 3600) / 60))m"
    }
}

/// A window of a plan: how full, as a bar and a share, and when it resets.
private struct WindowRow: View {
    let label: String
    let window: PlanWindow

    var body: some View {
        let pct = Int((window.used * 100).rounded())
        // All used: how long until it's back, not "100%".
        let back = pct >= 100 ? window.resetsAt.map { AgentsUsage.until($0) } : nil
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(label)
                Spacer()
                if let back {
                    Text(back).monospacedDigit().foregroundStyle(.red)
                } else {
                    Text("\(pct)%").monospacedDigit().foregroundStyle(.muted)
                }
            }
            ProgressView(value: min(window.used, 1))
                .tint(window.used >= 0.9 ? .red : window.used >= 0.7 ? .amber : .accentMark)
            if let at = window.resetsAt {
                Text("Resets \(at, format: .relative(presentation: .named))")
                    .font(.caption)
                    .foregroundStyle(.dim)
            }
        }
        .accessibilityElement(children: .combine)
        .accessibilityValue(back.map { "all used, back in \($0)" } ?? "\(pct)% used")
    }
}

#Preview {
    NavigationStack { UsageView() }
        .environment(AppModel.preview())
}
