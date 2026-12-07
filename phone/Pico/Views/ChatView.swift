// The conversation with pico: what you said, what it answered, and what it's doing now. The
// prompt is the home screen's, under it.

import SwiftUI

struct ChatView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 18) {
                ForEach(rows) { row in
                    switch row.kind {
                    case .you(let text, let request):
                        YouBubble(text: text, request: request) { item in
                            Task { await model.retry(item) }
                        }
                    case .lead(let message):
                        LeadBubble(text: message.text, visual: message.visual, at: message.createdAt)
                    }
                }
                if let activity = model.activity {
                    ActivityLine(words: activity.words)
                        .id("activity")
                }
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 12)
        }
        .defaultScrollAnchor(.bottom, for: .initialOffset)
        .defaultScrollAnchor(.bottom, for: .sizeChanges)
        .overlay {
            if rows.isEmpty, model.activity == nil {
                Text("Say what you want done, or ask what's going on. Answers come here; anything to look at comes up as a card.")
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .multilineTextAlignment(.center)
                    .padding(40)
            }
        }
    }

    /// Messages in order, each reply under what you said (once per thing you said), with what
    /// you asked from here that hasn't been answered yet in its place in time.
    private var rows: [ChatRow] {
        var out: [(at: Date, row: ChatRow)] = []
        var lastSignal: Int?
        for message in model.messages {
            if let said = message.replyTo, message.signalId == nil || message.signalId != lastSignal {
                out.append((message.createdAt, ChatRow(id: "said-\(message.id)", kind: .you(said, nil))))
            }
            lastSignal = message.signalId
            out.append((message.createdAt, ChatRow(id: "m-\(message.id)", kind: .lead(message))))
        }
        for item in model.requests where item.pending {
            out.append((item.at, ChatRow(id: item.id.uuidString, kind: .you(item.text, item))))
        }
        // Stable: a reply stays after what it answers.
        return out.enumerated().sorted { ($0.element.at, $0.offset) < ($1.element.at, $1.offset) }.map(\.element.row)
    }
}

private struct ChatRow: Identifiable {
    enum Kind {
        /// What you said; with the request when it was said from here and isn't answered yet.
        case you(String, Request?)
        case lead(LeadMessage)
    }

    var id: String
    var kind: Kind
}

private struct YouBubble: View {
    let text: String
    let request: Request?
    let retry: (Request) -> Void

    var body: some View {
        VStack(alignment: .trailing, spacing: 4) {
            Text(text)
                .foregroundStyle(.ink)
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(.raised, in: .rect(cornerRadius: 18))
                .overlay(RoundedRectangle(cornerRadius: 18).strokeBorder(.hairline, lineWidth: 1))
                .textSelection(.enabled)
            if let request, !request.files.isEmpty {
                Label(request.files.joined(separator: ", "), systemImage: "paperclip")
                    .font(.caption)
                    .foregroundStyle(.dim)
                    .lineLimit(1)
            }
            if let request {
                switch request.state {
                case .sending:
                    Text("Sending…").font(.caption).foregroundStyle(.dim)
                case .sent, .answered:
                    EmptyView()
                case .failed(let why):
                    Button {
                        retry(request)
                    } label: {
                        Label("Not sent: \(why). Tap to try again.", systemImage: "exclamationmark.circle")
                            .font(.caption)
                            .foregroundStyle(.red)
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .trailing)
        .padding(.leading, 48)
    }
}

private struct LeadBubble: View {
    let text: String
    let visual: Visual?
    let at: Date

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            MarkdownView(text)
                .foregroundStyle(.ink)
                .textSelection(.enabled)
            if let visual {
                VisualView(visual: visual)
            }
            Text(at, format: .dateTime.hour().minute())
                .font(.caption2)
                .foregroundStyle(.dim)
        }
        .padding(.trailing, 32)
    }
}

/// What Pico is doing right now, as it does it.
private struct ActivityLine: View {
    let words: String

    var body: some View {
        HStack(spacing: 8) {
            Image(systemName: "circle.fill")
                .font(.system(size: 7))
                .foregroundStyle(Color.accentMark)
                .symbolEffect(.pulse, options: .repeating)
            Text(words)
                .font(.subheadline)
                .foregroundStyle(.muted)
                .lineLimit(1)
        }
        .accessibilityElement(children: .combine)
    }
}

#Preview {
    ChatView()
        .environment(AppModel.preview())
}
