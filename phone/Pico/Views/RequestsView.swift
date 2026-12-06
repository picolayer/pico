// What you just asked, right over the prompt: what pico is doing about it, then its answer.
// It settles after a while (or when you close it); the whole conversation is in Chat.

import SwiftUI

struct RequestsView: View {
    @Environment(AppModel.self) private var model
    let openChat: () -> Void

    var body: some View {
        let shown = Array(model.requests.suffix(2))
        if !shown.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(shown) { request in
                    RequestRow(request: request, activity: model.activity(for: request), openChat: openChat)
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
    let openChat: () -> Void
    /// The answer's height, to scroll it only when it's long.
    @State private var answerHeight: CGFloat = 0

    /// How long an answer stays over the prompt before it settles into Chat.
    private static let settleAfter: Duration = .seconds(90)

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(alignment: .firstTextBaseline, spacing: 10) {
                Text(request.text)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.ink)
                    .lineLimit(2)
                Spacer(minLength: 0)
                if !request.pending || isFailed || request.state == .queued {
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
                    // Closing a share that wasn't sent discards it.
                    .accessibilityLabel(request.share != nil && request.pending ? "Discard" : "Close")
                }
            }
            switch request.state {
            case .queued:
                Label("Waiting for \(model.link?.mac ?? String(localized: "your Mac")). It goes when it answers.", systemImage: "clock")
                    .font(.footnote)
                    .foregroundStyle(.muted)
            case .sending:
                WorkingLine(words: String(localized: "Sending…"))
            case .sent:
                WorkingLine(words: activity?.words ?? String(localized: "Thinking…"))
            case .answered(let message):
                answer(message.text)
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
        .task(id: request.pending) {
            guard !request.pending else { return }
            // Cancelled (the row was drawn again, as while the app is still connecting): it isn't
            // time yet. With `try?` it closed at once, and an answer that came early was never seen.
            do { try await Task.sleep(for: Self.settleAfter) } catch { return }
            withAnimation(.smooth) { model.settle(request) }
        }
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

/// pico is on it: a point of light, and what it's doing.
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
    /// What pico is doing, in words: "Reading: the deploy logs".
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
