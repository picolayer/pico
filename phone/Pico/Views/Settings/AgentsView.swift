// Settings → Agents, as on the Mac: what the lead and its workers run on (harness, model,
// effort); what happens to work when an agent runs out of usage (it
// waits instead of failing; when usage is back it resumes on its own, most important first, or,
// with that off, waits for you to resume it from its card); the usage kept back for critical
// work; and the projects each agent is kept to.

import SwiftUI

struct AgentsView: View {
    @Environment(AppModel.self) private var model
    @State private var contexts: [String] = []

    var body: some View {
        Form {
            if let models = model.settings?.models {
                let now = model.settings?.modelsInUse
                ModelSection(lead: true, choice: models.lead, now: now?.lead, agents: model.usage?.agents ?? [])
                ModelSection(lead: false, choice: models.workers, now: now?.workers, agents: model.usage?.agents ?? [])
            }
            if let on = model.settings?.autoResume {
                Section {
                    Toggle("Resume on Its Own", isOn: Binding(get: { on }, set: { new in Task { await model.setAutoResume(new) } }))
                        .accessibilityIdentifier("auto-resume")
                } header: {
                    Text("When Usage Runs Out")
                } footer: {
                    Text("Work on an agent that's out of usage waits instead of failing. When usage is back, it carries on by itself, most important first. Off, it waits for you to resume it, from its card.")
                }
            } else {
                Section {
                    Text("Your Mac's Pico always resumes work when usage is back; update it to choose.")
                        .foregroundStyle(.secondary)
                }
            }
            if let reserve = model.settings?.reserve {
                ReserveSection(reserve: reserve, projects: projectOptions, contexts: contexts)
            }
            if let kept = model.settings?.agentProjects, let agents = model.usage?.agents, !agents.isEmpty {
                Section {
                    ForEach(agents) { a in
                        NavigationLink {
                            NamesView(
                                title: a.name,
                                add: String(localized: "Add a Project"),
                                names: kept.first { $0.agent == a.name }?.projects ?? [],
                                options: projectOptions
                            ) { projects in Task { await model.setAgentProjects(a.name, projects) } }
                        } label: {
                            LabeledContent(a.name, value: listed(kept.first { $0.agent == a.name }?.projects ?? [], none: String(localized: "Any project")))
                        }
                        .accessibilityIdentifier("agent-projects-\(a.name)")
                    }
                } header: {
                    Text("Projects")
                } footer: {
                    Text("Keep an agent to some projects: it takes no other work, and Pico gives that to another agent. With none, it takes any.")
                }
            }
        }
        .navigationTitle("Agents")
        .navigationBarTitleDisplayMode(.inline)
        .task { contexts = ((try? await model.contexts()) ?? []).map(\.name).filter { !$0.isEmpty } }
    }

    /// The projects to pick from: those on what's showing, and those already picked.
    private var projectOptions: [String] {
        let picked = (model.settings?.reserve?.projects ?? []) + (model.settings?.agentProjects ?? []).flatMap(\.projects)
        return Set(model.projects + picked).sorted { $0.localizedCompare($1) == .orderedAscending }
    }
}

/// "monorepo, pico", or `none`.
private func listed(_ names: [String], none: String) -> String {
    names.isEmpty ? none : names.formatted(.list(type: .and, width: .narrow))
}

/// What the lead, or the workers, run on: the harness (for workers, the agent new work goes to),
/// the model and the effort.
private struct ModelSection: View {
    @Environment(AppModel.self) private var model
    let lead: Bool
    let choice: ModelChoice
    /// What it runs on now, the defaults worked out; nil when not known.
    let now: ModelChoice?
    let agents: [AgentUsage]
    @State private var typed = ""

    var body: some View {
        Section {
            Picker(lead ? "Harness" : "Agent", selection: Binding(get: { choice.harness ?? "" }, set: { h in save { $0.harness = h.isEmpty ? nil : h } })) {
                if lead {
                    Text(defaulted(String(localized: "Automatic"), now?.harness.map(harnessName), applies: choice.harness == nil)).tag("")
                    Text("Claude Code").tag("claude-code")
                    Text("Claude API").tag("api")
                } else {
                    Text(defaulted(String(localized: "Default Agent"), now?.harness, applies: choice.harness == nil)).tag("")
                    ForEach(agents) { a in Text(a.name).tag(a.name) }
                }
            }
            .accessibilityIdentifier(lead ? "lead-harness" : "workers-agent")
            LabeledContent("Model") {
                HStack {
                    TextField(defaulted(String(localized: "Default"), now.map { $0.model ?? String(localized: "the agent's own") }, applies: true), text: $typed)
                        .multilineTextAlignment(.trailing)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .submitLabel(.done)
                        .onSubmit { saveModel() }
                    Menu {
                        ForEach(suggestions, id: \.self) { m in Button(m) { typed = m; saveModel() } }
                    } label: {
                        Image(systemName: "chevron.up.chevron.down")
                    }
                    .accessibilityLabel(Text("Models"))
                }
            }
            .accessibilityIdentifier(lead ? "lead-model" : "workers-model")
            Picker("Effort", selection: Binding(get: { choice.effort }, set: { e in save { $0.effort = e } })) {
                Text(defaulted(String(localized: "Default"), now.map { n in n.effort.map { String(localized: $0.label) } ?? ownEffort }, applies: choice.effort == nil)).tag(Effort?.none)
                ForEach(Effort.allCases, id: \.self) { e in Text(e.label).tag(Effort?.some(e)) }
            }
            .accessibilityIdentifier(lead ? "lead-effort" : "workers-effort")
        } header: {
            Text(lead ? "Lead" : "Workers")
        } footer: {
            if lead {
                Text("What the lead plans, decides and talks to you with. Automatic is the Claude API when an API key is set, else your Claude Code login. On the default, it goes by the Mac's config, else the harness's own; in brackets, what that is now. More effort is slower and uses more.")
            } else {
                Text("New work goes to this agent, with this model and effort; the model goes to agents of the same kind.")
            }
        }
        .onAppear { typed = choice.model ?? "" }
        .onChange(of: choice.model) { _, m in typed = m ?? "" }
    }

    /// A default, and what it is now, when that's known and it's what applies.
    private func defaulted(_ label: String, _ now: String?, applies: Bool) -> String {
        guard applies, let now else { return label }
        return "\(label) (\(now))"
    }

    private func harnessName(_ h: String) -> String {
        switch h {
        case "claude-code": String(localized: "Claude Code")
        case "api": String(localized: "Claude API")
        default: h
        }
    }

    /// An effort left out: the harness's own.
    private var ownEffort: String {
        lead && now?.harness == "claude-code" ? String(localized: "Claude Code's own") : String(localized: "the agent's own")
    }

    /// Model names as the harness knows them.
    private var suggestions: [String] {
        if lead && choice.harness == "api" { return ["claude-fable-5-2", "claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"] }
        let kind = lead ? "claude" : (agents.first { $0.name == choice.harness } ?? agents.first)?.kind
        return kind == "codex" ? ["gpt-5-codex"] : ["fable", "opus", "sonnet", "haiku"]
    }

    private func saveModel() {
        let m = typed.trimmingCharacters(in: .whitespaces)
        save { $0.model = m.isEmpty ? nil : m }
    }

    private func save(_ change: (inout ModelChoice) -> Void) {
        var next = choice
        change(&next)
        Task { await model.setModels(lead: lead, next) }
    }
}

/// The usage kept back for critical work, and what's critical.
private struct ReserveSection: View {
    @Environment(AppModel.self) private var model
    let reserve: Reserve
    let projects: [String]
    let contexts: [String]

    var body: some View {
        Section {
            Picker("Keep Back", selection: Binding(get: { reserve.percent }, set: { p in save { $0.percent = p } })) {
                Text("None").tag(0)
                ForEach([10, 20, 30, 50], id: \.self) { p in Text("\(p)%").tag(p) }
            }
            .accessibilityIdentifier("reserve-percent")
            if reserve.percent > 0 {
                Picker("Critical Situations", selection: Binding(get: { reserve.priority == .p0 ? Priority.p0 : .p1 }, set: { p in save { $0.priority = p } })) {
                    Text("P0").tag(Priority.p0)
                    Text("P0 and P1").tag(Priority.p1)
                }
                NavigationLink {
                    NamesView(title: String(localized: "Critical Projects"), add: String(localized: "Add a Project"), names: reserve.projects, options: projects) { names in
                        save { $0.projects = names }
                    }
                } label: {
                    LabeledContent("Critical Projects", value: listed(reserve.projects, none: String(localized: "None")))
                }
                .accessibilityIdentifier("reserve-projects")
                NavigationLink {
                    NamesView(title: String(localized: "Critical Contexts"), add: String(localized: "Add a Context"), names: reserve.contexts, options: contexts) { names in
                        save { $0.contexts = names }
                    }
                } label: {
                    LabeledContent("Critical Contexts", value: listed(reserve.contexts, none: String(localized: "None")))
                }
            }
        } header: {
            Text("Reserved Usage")
        } footer: {
            Text("Keep the last of each agent's plan, 5-hour and weekly, for critical work. Once an agent is down to it, other work goes to an agent with more, or waits until its window resets.")
        }
    }

    private func save(_ change: (inout Reserve) -> Void) {
        var next = reserve
        change(&next)
        Task { await model.setReserve(next) }
    }
}

/// A few names (projects, contexts): the ones picked, to take off; the others there are, to add;
/// and any other, typed.
struct NamesView: View {
    let title: String
    let add: String
    @State var names: [String]
    let options: [String]
    let onchange: ([String]) -> Void
    @State private var typed = ""

    init(title: String, add: String, names: [String], options: [String], onchange: @escaping ([String]) -> Void) {
        self.title = title
        self.add = add
        self._names = State(initialValue: names)
        self.options = options
        self.onchange = onchange
    }

    var body: some View {
        Form {
            Section {
                ForEach(names, id: \.self) { n in Text(n) }
                    .onDelete { names.remove(atOffsets: $0); onchange(names) }
                TextField(add, text: $typed)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .submitLabel(.done)
                    .onSubmit { take(typed) }
                    .accessibilityIdentifier("names-add")
            }
            let rest = options.filter { o in !names.contains { $0.caseInsensitiveCompare(o) == .orderedSame } }
            if !rest.isEmpty {
                Section("Suggested") {
                    ForEach(rest, id: \.self) { o in
                        Button { take(o) } label: { Label(o, systemImage: "plus.circle") }
                    }
                }
            }
        }
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar { if !names.isEmpty { EditButton() } }
    }

    private func take(_ name: String) {
        let n = name.trimmingCharacters(in: .whitespaces)
        typed = ""
        guard !n.isEmpty, !names.contains(where: { $0.caseInsensitiveCompare(n) == .orderedSame }) else { return }
        names.append(n)
        onchange(names)
    }
}
