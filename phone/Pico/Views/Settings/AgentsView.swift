// Settings → Agents, as on the Mac: what happens to work when an agent runs out of usage (it
// waits instead of failing; when usage is back it resumes on its own, most important first, or,
// with that off, waits for you to resume it from its card); the usage kept back for critical
// work; and the projects each agent is kept to.

import SwiftUI

struct AgentsView: View {
    @Environment(AppModel.self) private var model
    @State private var contexts: [String] = []

    var body: some View {
        Form {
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
