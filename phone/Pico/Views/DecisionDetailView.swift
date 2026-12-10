// A decision, laid out so you can decide without asking: why it needs you, each option with
// what it does, its pros and cons, and whether it can be undone. Ask about it first if you like.

import SwiftUI

struct DecisionDetailView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @Environment(\.stepOn) private var stepOn
    let id: Int
    /// The card to show once this one's handled.
    @State private var upcoming: Route?
    @State private var question = ""
    @State private var asking = false
    @State private var confirming: String?
    @State private var answering = false
    @State private var laterOpen = false
    @State private var weighing: Weighing?
    @State private var answered = 0
    @State private var ask: ItemAsk?
    @FocusState private var askFocused: Bool
    /// The thread it's in, for what came before it.
    @State private var thread: PicoThread?

    var body: some View {
        if let decision = model.brief?.needsYou.first(where: { $0.decisionId == id }) {
            content(decision)
                .onAppear {
                    model.markOpened("d\(id)")
                    model.looking(at: AttentionTarget(taskId: decision.taskId, decisionId: id))
                }
                .onDisappear {
                    model.looking(at: nil)
                    model.closed("d\(id)")
                }
        } else {
            ContentUnavailableView("Decided", systemImage: "checkmark.circle", description: Text("This doesn't need you any more."))
        }
    }

    private func content(_ decision: Decision) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                VStack(alignment: .leading, spacing: 10) {
                    if let source = decision.source {
                        SourceLink(source: source)
                    }
                    HStack(alignment: .firstTextBaseline, spacing: 8) {
                        PriorityMark(priorities: InboxSettings.shared.priorities, of: decision.priority)
                        Text(decision.headline)
                            .font(.title3.weight(.bold))
                            .foregroundStyle(.ink)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    HStack(spacing: 8) {
                        ChipsLine(project: decision.project, space: decision.space, refs: decision.refs, people: model.people(in: .decision(decision)))
                        Spacer(minLength: 0)
                        DevId(id: "d\(decision.decisionId)")
                        if let task = decision.taskId { DevId(id: "t\(task)") }
                    }
                }
                if let call = decision.kind.call {
                    VStack(alignment: .leading, spacing: 8) {
                        Label("Wants to run", systemImage: "lock.shield")
                            .font(.subheadline.weight(.medium))
                            .foregroundStyle(.amber)
                        Text(call)
                            .font(.callout.monospaced())
                            .foregroundStyle(.ink)
                            .textSelection(.enabled)
                            .fixedSize(horizontal: false, vertical: true)
                            .padding(12)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background(.raised, in: .rect(cornerRadius: 12))
                        if let reason = decision.kind.reason {
                            Text(reason).font(.subheadline).foregroundStyle(.muted)
                        }
                    }
                }
                // A long question's points, then why it needs you.
                if let why = decision.why {
                    MarkdownView(why)
                        .foregroundStyle(.ink)
                }
                if let task = decision.taskTitle {
                    Label("For \(task)", systemImage: "arrow.turn.down.right")
                        .font(.footnote)
                        .foregroundStyle(.muted)
                }

                VStack(spacing: 10) {
                    ForEach(decision.ordered, id: \.option) { choice in
                        let suggested = choice.option == decision.recommendation
                        OptionRow(
                            choice: choice,
                            suggested: suggested,
                            why: suggested ? decision.recommendationReason : nil,
                            busy: answering,
                            weigh: choice.hasMore || suggested && decision.recommendationReason != nil
                                ? { weighing = Weighing(choice: choice, reason: suggested ? decision.recommendationReason : nil) }
                                : nil
                        ) {
                            choose(decision, choice.option)
                        }
                    }
                }

                if !decision.asked.isEmpty {
                    DetailSection(title: "You asked") {
                        VStack(alignment: .leading, spacing: 16) {
                            ForEach(decision.asked, id: \.askedAt) { asked in
                                AskedView(asked: asked)
                            }
                        }
                    }
                }
                EarlierInThread(key: "d\(decision.decisionId)", thread: thread)
            }
            .padding(.horizontal, 20)
            .padding(.top, 4)
            .padding(.bottom, 24)
            .frame(maxWidth: 700, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .background(.canvas)
        .threadOf("d\(decision.decisionId)", into: $thread)
        .scrollDismissesKeyboard(.interactively)
        .dismissesKeyboard($askFocused)
        .navigationBarTitleDisplayMode(.inline)
        // An inset, not a bar: a field in `safeAreaBar` keeps the keyboard up after sending.
        .safeAreaInset(edge: .bottom) {
            askBar(decision)
        }
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Button("Later", systemImage: "clock") { laterOpen = true }
            }
            ToolbarItem(placement: .topBarTrailing) {
                Menu("More", systemImage: "ellipsis") {
                    DecisionMenu(decision: decision, ask: $ask) { askFocused = true }
                }
                .accessibilityIdentifier("decision-more")
            }
        }
        .nextCard(after: .decision(id), into: $upcoming)
        .goingOnTop()
        .itemAsks($ask) { dismiss() }
        .sheet(item: $weighing) { weighing in
            WeighSheet(weighing: weighing) { option in
                choose(decision, option)
            }
        }
        .confirmationDialog("Bring it back", isPresented: $laterOpen, titleVisibility: .visible) {
            ForEach(LaterTime.choices()) { time in
                Button(time.label) {
                    Task {
                        await model.later(decision, until: time.at)
                        leave()
                    }
                }
            }
        }
        .confirmationDialog(
            "This can't easily be undone.",
            isPresented: Binding(get: { confirming != nil }, set: { if !$0 { confirming = nil } }),
            titleVisibility: .visible,
            presenting: confirming
        ) { option in
            Button("Choose “\(option)”", role: .destructive) {
                Task { await answer(decision, option) }
            }
        }
        .sensoryFeedback(.success, trigger: answered)
    }

    /// Ask about it, or answer it in your words: a question goes to its chat (below), anything
    /// else is the answer.
    private func askBar(_ decision: Decision) -> some View {
        VStack(spacing: 8) {
            Composer(
                text: $question,
                placeholder: decision.kind.type == "permission"
                    ? String(localized: "Ask about it, or say what to do instead")
                    : String(localized: "Ask about it, or answer in your words"),
                focus: $askFocused,
                busy: asking,
                sendLabel: AppModel.isQuestion(question) ? "Ask" : "Answer"
            ) {
                respond(decision)
            }
            .suggestions(for: $question)
            .onChange(of: question) { old, new in
                if !new.isEmpty, new != old { model.attention.typed() }
            }
        }
        .padding(.horizontal, 12)
        .padding(.bottom, 6)
    }

    private func respond(_ decision: Decision) {
        let text = question
        guard !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        model.attention.wrote(AttentionTarget(taskId: decision.taskId, decisionId: decision.decisionId))
        Task {
            asking = true
            defer { asking = false }
            switch await model.respond(to: decision, text) {
            case .asked:
                question = ""
            case .answered:
                question = ""
                answered += 1
                leave()
            case .failed:
                break
            }
        }
    }

    private func choose(_ decision: Decision, _ option: String) {
        if decision.choices.first(where: { $0.option == option })?.oneWay == true {
            confirming = option
        } else {
            Task { await answer(decision, option) }
        }
    }

    private func answer(_ decision: Decision, _ option: String) async {
        answering = true
        defer { answering = false }
        if await model.answer(decision, with: option) {
            answered += 1
            leave()
        }
    }

    /// Handled: the next card in this one's place (when the display options say so), or back to
    /// the list.
    private func leave() {
        if InboxSettings.shared.display.openNext, let stepOn, let upcoming { stepOn(upcoming) } else { dismiss() }
    }
}

extension Decision {
    /// The options laid out: the choices when the lead wrote them, else each option bare; the
    /// suggested one first.
    var ordered: [Choice] {
        let all = choices.isEmpty ? options.map { Choice(option: $0, does: "") } : choices
        guard let recommendation, let i = all.firstIndex(where: { $0.option == recommendation }) else { return all }
        var out = all
        out.insert(out.remove(at: i), at: 0)
        return out
    }
}

extension Choice {
    /// Has more to weigh than its one line: pros, cons, or that it can't be undone.
    var hasMore: Bool { !pros.isEmpty || !cons.isEmpty || oneWay }
}

/// One option, on one line: what it is and what it does. A tap picks it; ± opens what's good and
/// bad about it.
private struct OptionRow: View {
    let choice: Choice
    let suggested: Bool
    /// Why it's the one to pick, in a few words (the suggested one): in sight, not only in the sheet.
    let why: String?
    let busy: Bool
    let weigh: (() -> Void)?
    let choose: () -> Void

    var body: some View {
        HStack(alignment: .center, spacing: 4) {
            Button(action: choose) {
                VStack(alignment: .leading, spacing: 3) {
                    HStack(alignment: .firstTextBaseline, spacing: 6) {
                        Text(choice.option)
                            .font(.callout.weight(.semibold))
                            .foregroundStyle(.ink)
                        if suggested {
                            Image(systemName: "star.fill")
                                .font(.caption2)
                                .foregroundStyle(Color.accentMark)
                                .accessibilityLabel("Suggested")
                        }
                        if choice.oneWay {
                            Image(systemName: "exclamationmark.triangle.fill")
                                .font(.caption2)
                                .foregroundStyle(.amber)
                                .accessibilityLabel("Can't easily be undone")
                        }
                    }
                    if !choice.does.isEmpty {
                        Text(choice.does)
                            .font(.subheadline)
                            .foregroundStyle(.muted)
                            .lineLimit(2)
                    }
                    if let why, !why.isEmpty, why != choice.does {
                        Text(why)
                            .font(.footnote)
                            .foregroundStyle(.dim)
                            .lineLimit(2)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.vertical, 14)
                .padding(.leading, 16)
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .disabled(busy)
            .accessibilityHint("Chooses it")
            if let weigh {
                Button(action: weigh) {
                    Image(systemName: "plusminus.circle")
                        .font(.subheadline)
                        .foregroundStyle(.muted)
                        .frame(width: 44, height: 44)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .padding(.trailing, 4)
                .accessibilityLabel("Weigh “\(choice.option)”")
            }
        }
        .padding(.trailing, weigh == nil ? 16 : 0)
        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(suggested ? Color.hairlineStrong : .hairline, lineWidth: 1))
    }
}

/// An option to weigh: it, and why it's the suggested one when it is.
struct Weighing: Identifiable {
    let choice: Choice
    let reason: String?
    var id: String { choice.option }
}

/// What's good and bad about an option, and whether it can be undone, in a sheet over the
/// decision.
private struct WeighSheet: View {
    let weighing: Weighing
    /// Pick it, from here.
    let choose: (String) -> Void
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 18) {
                    if !weighing.choice.does.isEmpty {
                        Text(weighing.choice.does)
                            .foregroundStyle(.ink)
                    }
                    if let reason = weighing.reason {
                        Label {
                            Text(reason)
                        } icon: {
                            Image(systemName: "star.fill").foregroundStyle(Color.accentMark)
                        }
                        .font(.subheadline)
                        .foregroundStyle(.muted)
                    }
                    if !weighing.choice.pros.isEmpty || !weighing.choice.cons.isEmpty {
                        VStack(alignment: .leading, spacing: 10) {
                            ForEach(weighing.choice.pros, id: \.self) { pro in
                                Point(text: pro, symbol: "plus.circle.fill", color: .green)
                            }
                            ForEach(weighing.choice.cons, id: \.self) { con in
                                Point(text: con, symbol: "minus.circle.fill", color: .amber)
                            }
                        }
                    }
                    if weighing.choice.oneWay {
                        Label("Can't easily be undone", systemImage: "exclamationmark.triangle.fill")
                            .font(.subheadline.weight(.medium))
                            .foregroundStyle(.amber)
                    } else {
                        Label("Can be undone", systemImage: "arrow.uturn.backward")
                            .font(.subheadline)
                            .foregroundStyle(.muted)
                    }
                    Button("Choose “\(weighing.choice.option)”") {
                        dismiss()
                        choose(weighing.choice.option)
                    }
                    .buttonStyle(PrimaryButtonStyle())
                    .padding(.top, 6)
                }
                .padding(20)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .navigationTitle(weighing.choice.option)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done", systemImage: "checkmark") { dismiss() }
                }
            }
        }
        .presentationDetents([.medium, .large])
        .presentationDragIndicator(.visible)
    }
}

private struct Point: View {
    let text: String
    let symbol: String
    let color: Color

    var body: some View {
        Label {
            Text(text).font(.subheadline).foregroundStyle(.ink)
        } icon: {
            Image(systemName: symbol).foregroundStyle(color)
        }
    }
}

private struct AskedView: View {
    let asked: Asked

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(asked.question)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(.ink)
            if let answer = asked.answer {
                MarkdownView(answer)
                    .font(.subheadline)
                    .foregroundStyle(.ink)
            } else if let error = asked.error {
                Text(error).font(.footnote).foregroundStyle(.red)
            } else {
                HStack(spacing: 8) {
                    ProgressView().controlSize(.small)
                    Text("Looking into it…").font(.footnote).foregroundStyle(.muted)
                }
            }
        }
    }
}

#Preview {
    NavigationStack {
        DecisionDetailView(id: 12)
    }
    .environment(AppModel.preview())
}
