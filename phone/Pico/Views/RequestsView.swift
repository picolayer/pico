// What you just asked, right over the prompt: what Pico is doing about it, then its answer.
// It settles after a while (or when you close it); the whole conversation is in Chat.

import SwiftUI

struct RequestsView: View {
    @Environment(AppModel.self) private var model
    /// Open a task or card it started.
    var open: (Route) -> Void = { _ in }
    let openChat: () -> Void

    var body: some View {
        let shown = Array(model.requests.suffix(2))
        if !shown.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(shown) { request in
                    RequestRow(request: request, activity: model.activity(for: request), open: open, openChat: openChat)
                    if request.id != shown.last?.id {
                        Rectangle().fill(.hairline).frame(height: 1)
                    }
                }
            }
            .glassEffect(in: .rect(cornerRadius: 22))
            .transition(.opacity)
        }
    }
}

private struct RequestRow: View {
    @Environment(AppModel.self) private var model
    let request: Request
    let activity: LeadActivity?
    let open: (Route) -> Void
    let openChat: () -> Void
    /// The answer's height, to scroll it only when it's long.
    @State private var answerHeight: CGFloat = 0

    /// How long an answer stays over the prompt before it settles into Chat.
    private static let settleAfter: Duration = .seconds(90)

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(alignment: .firstTextBaseline, spacing: 10) {
                VStack(alignment: .leading, spacing: 2) {
                    if let about = request.about {
                        Text("Re: \(about)")
                            .font(.caption)
                            .foregroundStyle(.dim)
                            .lineLimit(1)
                    }
                    Text(request.text)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(.ink)
                        .lineLimit(2)
                    if !request.files.isEmpty {
                        Label(request.files.count == 1 ? request.files[0] : String(localized: "\(request.files.count) files"), systemImage: "paperclip")
                            .font(.caption)
                            .foregroundStyle(.dim)
                            .lineLimit(1)
                    }
                }
                Spacer(minLength: 0)
                if case .sent(let signal) = request.state { DevId(id: "s\(signal)") }
                if !request.pending || isFailed {
                    Button {
                        withAnimation(.smooth) { model.settle(request) }
                    } label: {
                        Image(systemName: "xmark")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(.dim)
                            .frame(width: 28, height: 28)
                            .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel("Close")
                }
            }
            switch request.state {
            case .sending:
                WorkingLine(words: String(localized: "Sending…"))
            case .sent(let signal) where model.brief?.answering.contains(signal) == true:
                // A quick question: answered beside the lead, not queued behind it.
                WorkingLine(words: String(localized: "Looking it up…"))
            case .sent(let signal):
                WorkingLine(words: activity?.words ?? status(signal))
                StartedChips(signal: signal, open: open)
            case .answered(let message):
                answer(message.text)
                if let signal = message.signalId { StartedChips(signal: signal, open: open) }
            case .failed(let why):
                VStack(alignment: .leading, spacing: 8) {
                    Label("Not sent: \(why)", systemImage: "exclamationmark.circle")
                        .font(.footnote)
                        .foregroundStyle(.red)
                    Button("Try Again") { Task { await model.retry(request) } }
                        .buttonStyle(OutlineButtonStyle())
                }
            }
        }
        .padding(.leading, 16)
        .padding(.trailing, 8)
        .padding(.vertical, 12)
        .task(id: Settle(pending: request.pending, going: model.going(for: request))) {
            // While the work it started is at it (or needs you), it stays, so nothing looks
            // dropped; as on the Mac.
            guard !request.pending, !model.going(for: request) else { return }
            try? await Task.sleep(for: Self.settleAfter)
            withAnimation(.smooth) { model.settle(request) }
        }
    }

    /// What's happening to it when the lead isn't on it this moment: queued behind usage, its
    /// work going, or waiting on you.
    private func status(_ signal: Int) -> String {
        guard let brief = model.brief else { return String(localized: "Thinking…") }
        let tasks = (brief.inProgress + brief.blocked).filter { $0.signalId == signal }
        if tasks.contains(where: { $0.status == .awaitingDecision }) { return String(localized: "Waiting on you") }
        if !tasks.isEmpty { return String(localized: "Working (\(tasks.count) tasks)") }
        if brief.pending.contains(signal), let out = brief.usage.first(where: { $0.agent == "lead" }) {
            if let at = out.resetsAt {
                return String(localized: "Queued: Pico is out of usage until \(at.formatted(date: .omitted, time: .shortened))")
            }
            return String(localized: "Queued: Pico is out of usage")
        }
        return String(localized: "Thinking…")
    }

    private var isFailed: Bool {
        if case .failed = request.state { true } else { false }
    }

    /// The answer, whole when it's short; a long one scrolls in place, and a tap opens Chat.
    private func answer(_ text: String) -> some View {
        ScrollView {
            MarkdownView(text)
                .font(.subheadline)
                .foregroundStyle(.ink)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.trailing, 8)
                .onGeometryChange(for: CGFloat.self, of: \.size.height) { answerHeight = $0 }
        }
        .frame(height: min(max(answerHeight, 20), 220))
        .scrollBounceBehavior(.basedOnSize)
        .contentShape(.rect)
        .onTapGesture(perform: openChat)
        .accessibilityAction(named: "Open in Chat", openChat)
    }
}

/// The tasks and cards a request started: a tap opens each.
/// When a request's row may settle: once it's answered and the work it started has ended.
private struct Settle: Hashable {
    var pending: Bool
    var going: Bool
}

private struct StartedChips: View {
    @Environment(AppModel.self) private var model
    let signal: Int
    let open: (Route) -> Void

    var body: some View {
        let brief = model.brief
        let tasks = ((brief?.inProgress ?? []) + (brief?.blocked ?? []) + (brief?.done ?? [])).filter { $0.signalId == signal }
        let cards = (brief?.cards ?? []).filter { $0.signalId == signal }
        if !tasks.isEmpty || !cards.isEmpty {
            ScrollView(.horizontal) {
                HStack(spacing: 6) {
                    ForEach(tasks) { task in
                        Button { open(.task(task.taskId)) } label: {
                            HStack(spacing: 4) {
                                StatusMark(status: task.status).font(.caption).frame(width: 14)
                                Text(task.title).lineLimit(1)
                            }
                            .chip()
                        }
                        .buttonStyle(.plain)
                    }
                    ForEach(cards) { card in
                        Button { open(.card(card.id)) } label: {
                            HStack(spacing: 4) {
                                Circle().fill(.amber).frame(width: 6, height: 6)
                                Text(card.title).lineLimit(1)
                            }
                            .chip()
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
            .scrollIndicators(.hidden)
        }
    }
}

extension View {
    /// A small outlined pill.
    func chip() -> some View {
        font(.caption.weight(.medium))
            .foregroundStyle(.muted)
            .padding(.horizontal, 8)
            .frame(minHeight: 24)
            .overlay(Capsule().strokeBorder(.hairlineStrong, lineWidth: 1))
            .contentShape(.capsule)
    }
}

/// Pico is on it: a point of light, and what it's doing.
private struct WorkingLine: View {
    let words: String

    var body: some View {
        HStack(spacing: 8) {
            Image(systemName: "circle.fill")
                .font(.system(size: 7))
                .foregroundStyle(Color.accentMark)
                .symbolEffect(.pulse, options: .repeating)
            Text(words)
                .font(.footnote)
                .foregroundStyle(.muted)
                .lineLimit(1)
        }
        .accessibilityElement(children: .combine)
    }
}

extension LeadActivity {
    /// What Pico is doing, in words: "Reading: the deploy logs".
    var words: String {
        let doing: String = switch kind {
        case .thinking: String(localized: "Thinking")
        case .reading: String(localized: "Reading")
        case .searching: String(localized: "Searching")
        case .handingOff: String(localized: "Handing it off")
        case .carding: String(localized: "Putting up a card")
        case .asking: String(localized: "Asking")
        case .retrying: String(localized: "Trying again")
        }
        return detail.map { "\(doing): \($0)" } ?? "\(doing)…"
    }
}
