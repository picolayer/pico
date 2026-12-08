// Settings → Usage: each agent account's plan (its 5-hour and weekly windows, as the agent last
// said) and what Pico used of it: the lead's steps and the workers' turns. Looked at again while
// it's open.

import SwiftUI

struct UsageView: View {
    @Environment(AppModel.self) private var model
    @Bindable private var look = Appearance.shared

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
        }
        .navigationTitle("Usage")
        .navigationBarTitleDisplayMode(.inline)
        .refreshable { await model.loadUsage() }
        .task {
            while !Task.isCancelled {
                await model.loadUsage()
                try? await Task.sleep(for: .seconds(30))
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

/// A window of a plan: how full, as a bar and a share, and when it resets.
private struct WindowRow: View {
    let label: String
    let window: PlanWindow

    var body: some View {
        let pct = Int((window.used * 100).rounded())
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(label)
                Spacer()
                Text("\(pct)%").monospacedDigit().foregroundStyle(.muted)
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
        .accessibilityValue("\(pct)% used")
    }
}

#Preview {
    NavigationStack { UsageView() }
        .environment(AppModel.preview())
}
