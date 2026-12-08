// The prompt's shield (what work may do without asking you) and the gauge by the gear (how much
// usage is left), as on the Mac.

import SwiftUI

extension Access {
    var title: LocalizedStringKey {
        switch self {
        case .ask: "Ask for Approval"
        case .edits: "Accept Edits"
        case .lead: "Approve for Me"
        case .full: "Full Access"
        }
    }

    var detail: LocalizedStringKey {
        switch self {
        case .ask: "Edits and commands ask you; reading never does"
        case .edits: "Changes to its own files go ahead; commands ask"
        case .lead: "Pico allows what shows no sign of harm; the rest asks"
        case .full: "Everything goes ahead, without asking"
        }
    }

    var symbol: String {
        switch self {
        case .ask: "hand.raised"
        case .edits: "pencil.line"
        case .lead: "checkmark.shield"
        case .full: "exclamationmark.shield"
        }
    }
}

/// The shield by the prompt: how much work may do without asking you, from now on (work
/// already running too). Full access stands out: the one choice that never asks.
struct AccessMenu: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        if let access = model.settings?.access {
            Menu {
                Section("Work may") {
                    ForEach(Access.allCases.reversed()) { a in
                        Button {
                            Task { await model.setAccess(a) }
                        } label: {
                            Text(a.title)
                            Text(a.detail)
                            Image(systemName: a == access ? "checkmark" : a.symbol)
                        }
                    }
                }
            } label: {
                Image(systemName: access.symbol)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(access == .full ? AnyShapeStyle(.amber) : AnyShapeStyle(.muted))
                    .frame(width: 34, height: 34)
                    .contentShape(.circle)
            }
            .accessibilityLabel(Text("What work may do: \(Text(access.title))"))
            .accessibilityIdentifier("access")
        }
    }
}

/// How much usage is used (or left: Settings → Usage), of the account Pico works on (its tighter
/// window), as a ring around the gear (the phone has no room for the Mac's "28%" beside it): quiet
/// while there's plenty left, yellow when it runs low, red when it's nearly out or every account
/// is. Settings → Usage says it in numbers.
struct UsageRing: View {
    let usage: AgentsUsage?
    var shows: UsageShows = .used

    var body: some View {
        if let usage, usage.agents.contains(where: { $0.kind == "claude" }) {
            let left = usage.allOut ? 0 : Double(usage.percentLeft ?? 100) / 100
            ZStack {
                Circle().stroke(.hairline, lineWidth: 2.5)
                Circle()
                    .trim(from: 0, to: shows == .used ? 1 - left : left)
                    .stroke(Self.color(usage), style: StrokeStyle(lineWidth: 2.5, lineCap: .round))
                    .rotationEffect(.degrees(-90))
            }
            .allowsHitTesting(false)
            .accessibilityHidden(true)
        }
    }

    /// How much is used or left, in a few words: "28% used", "72% left"; once it's all used, how
    /// long until it's back: "Back in 2h 10m".
    nonisolated static func short(_ usage: AgentsUsage?, shows: UsageShows, now: Date = .now) -> String? {
        if let at = usage?.backAt { return String(localized: "Back in \(AgentsUsage.until(at, now: now))") }
        guard let left = usage?.percentLeft else { return nil }
        return shows == .used ? String(localized: "\(100 - left)% used") : String(localized: "\(left)% left")
    }

    /// "Usage: 28% used", for VoiceOver (and the tests).
    nonisolated static func spoken(_ usage: AgentsUsage?, shows: UsageShows = .used, now: Date = .now) -> String? {
        guard let usage, usage.agents.contains(where: { $0.kind == "claude" }) else { return nil }
        if let at = usage.backAt {
            let back = AgentsUsage.until(at, now: now)
            return usage.allOut ? String(localized: "Out of usage, back in \(back)") : String(localized: "Usage: all used, back in \(back)")
        }
        if usage.allOut { return String(localized: "Out of usage") }
        guard let words = short(usage, shows: shows) else { return String(localized: "Usage not reported yet") }
        return String(localized: "Usage: \(words)")
    }

    static func color(_ usage: AgentsUsage) -> Color {
        if usage.allOut { return .red }
        guard let left = usage.percentLeft else { return .dim }
        return left < 10 ? .red : left < 25 ? .amber : .muted
    }
}
