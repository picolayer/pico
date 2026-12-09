// People, as on the Mac: a pill on a card (photo or initials, and name); touch and hold shows who
// they are (position, Slack, GitHub); a tap opens all Pico knows about them, to change too.

import SwiftUI

/// Someone's photo, round; their initials when there's none.
struct Avatar: View {
    let name: String
    var url: String?
    var size: CGFloat = 16

    var body: some View {
        AsyncImage(url: url.flatMap(URL.init(string:))) { image in
            image.resizable().scaledToFill()
        } placeholder: {
            Text(verbatim: People.initials(name))
                .font(.system(size: size * 0.42, weight: .semibold))
                .foregroundStyle(.muted)
        }
        .frame(width: size, height: size)
        .background(Color.dim.opacity(0.25), in: .circle)
        .clipShape(.circle)
        .accessibilityHidden(true)
    }
}

/// Someone on a card, as a quiet pill.
struct PersonPill: View {
    let name: String
    private var people = People.shared

    init(name: String) {
        self.name = name
    }

    var body: some View {
        let person = people.find(name)
        let shown = person?.name ?? name
        HStack(spacing: 4) {
            Avatar(name: shown, url: person?.avatar, size: 14)
            Text(verbatim: shown).lineLimit(1)
        }
        .font(.caption.weight(.medium))
        .foregroundStyle(.muted)
        .padding(.leading, 3)
        .padding(.trailing, 8)
        .frame(minHeight: 22)
        .overlay(Capsule().strokeBorder(Color.dim.opacity(0.5)))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: [shown, person?.title].compactMap { $0 }.joined(separator: ", ")))
    }
}

/// A pill that opens the person, with who they are on touch and hold.
struct PersonLink: View {
    let name: String
    private var people = People.shared

    init(name: String) {
        self.name = name
    }

    var body: some View {
        if let person = people.find(name) {
            NavigationLink {
                PersonView(id: person.id)
            } label: {
                PersonPill(name: name)
            }
            .buttonStyle(.plain)
            .contextMenu {
                if let h = person.slackHandle { Text(verbatim: "Slack @\(h)") }
                if let g = person.github {
                    Link(destination: URL(string: "https://github.com/\(g)")!) { Label("GitHub \(g)", systemImage: "chevron.left.forwardslash.chevron.right") }
                }
            } preview: {
                PersonCard(person: person).frame(width: 280)
            }
            .accessibilityIdentifier("person-\(person.id)")
        } else {
            PersonPill(name: name)
        }
    }
}

/// Who someone is, in short: what touch and hold shows.
struct PersonCard: View {
    let person: Person

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 10) {
                Avatar(name: person.name, url: person.avatar, size: 36)
                VStack(alignment: .leading, spacing: 2) {
                    Text(verbatim: person.name).font(.headline)
                    if let t = person.title { Text(verbatim: t).font(.subheadline).foregroundStyle(.secondary) }
                }
            }
            if let h = person.slackHandle { Text(verbatim: "Slack @\(h)").font(.footnote) }
            if let g = person.github { Text(verbatim: "GitHub \(g)").font(.footnote) }
            if let now = person.currentGoal { Text(verbatim: now).font(.footnote).foregroundStyle(.secondary) }
        }
        .padding()
    }
}

/// All Pico knows about someone, as on the Mac's reader; Edit changes it.
struct PersonView: View {
    @Environment(AppModel.self) private var model
    let id: Int
    @State private var editing = false
    @State private var draft = Person(id: 0, name: "")
    /// The lists as you type them, a line each (made lists on Save).
    @State private var listDrafts: [Int: String] = [:]
    @State private var accessDraft = ""
    private var people = People.shared

    init(id: Int) {
        self.id = id
    }

    /// What Pico learns, in the order it matters for working with them.
    private static let fields: [(key: WritableKeyPath<Person, String?>, title: LocalizedStringResource)] = [
        (\.title, "Position"), (\.goal, "Their Goal"), (\.currentGoal, "What They're After Now"), (\.style, "How You Write to Them"),
    ]
    private static let lists: [(key: WritableKeyPath<Person, [String]?>, title: LocalizedStringResource)] = [
        (\.focus, "What They Work On"), (\.expertise, "What They Know"), (\.prefers, "How They Like Things"),
        (\.delegate, "What You Can Hand Them"), (\.delegatesToYou, "What They Hand You"),
    ]

    var body: some View {
        if let person = people.all.first(where: { $0.id == id }) {
            Form {
                Section {
                    HStack(spacing: 12) {
                        Avatar(name: person.name, url: person.avatar, size: 48)
                        VStack(alignment: .leading, spacing: 4) {
                            if let h = person.slackHandle { Text(verbatim: "Slack @\(h)").font(.subheadline) }
                            if let g = person.github, let url = URL(string: "https://github.com/\(g)") {
                                Link(destination: url) { Text(verbatim: "GitHub \(g)").font(.subheadline) }
                            }
                        }
                    }
                }
                if editing { form } else { read(person) }
            }
            .navigationTitle(Text(verbatim: person.name))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    if editing {
                        Button("Save") {
                            let next = saved()
                            Task { if await model.setPerson(next) { editing = false } }
                        }
                    } else {
                        Button("Edit") {
                            draft = person
                            for (i, f) in Self.lists.enumerated() { listDrafts[i] = (person[keyPath: f.key] ?? []).joined(separator: "\n") }
                            accessDraft = (person.access ?? []).map { "\($0.system): \($0.level)" }.joined(separator: "\n")
                            editing = true
                        }
                    }
                }
            }
        } else {
            ContentUnavailableView("Pico doesn't know them any more.", systemImage: "person.crop.circle.badge.questionmark")
        }
    }

    @ViewBuilder private func read(_ p: Person) -> some View {
        ForEach(Self.fields, id: \.key) { f in
            if let v = p[keyPath: f.key], !v.isEmpty { Section(String(localized: f.title)) { Text(verbatim: v) } }
        }
        ForEach(Self.lists, id: \.key) { f in
            if let v = p[keyPath: f.key], !v.isEmpty {
                Section(String(localized: f.title)) { ForEach(v, id: \.self) { Text(verbatim: $0) } }
            }
        }
        if let access = p.access, !access.isEmpty {
            Section("What They May Do") {
                ForEach(access, id: \.self) { a in LabeledContent(a.system, value: a.level) }
            }
        }
        let unknown = Self.fields.filter { (p[keyPath: $0.key] ?? "").isEmpty }.map { String(localized: $0.title) }
            + Self.lists.filter { (p[keyPath: $0.key] ?? []).isEmpty }.map { String(localized: $0.title) }
        if !unknown.isEmpty {
            Section {
                Text("Not known yet: \(unknown.joined(separator: ", ").lowercased()). Pico learns as it goes; tell it, or Edit.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
    }

    @ViewBuilder private var form: some View {
        Section("GitHub") {
            TextField("Login", text: text(\.github)).textInputAutocapitalization(.never).autocorrectionDisabled()
        }
        ForEach(Self.fields, id: \.key) { f in
            Section(String(localized: f.title)) { TextField(String(localized: f.title), text: text(f.key), axis: .vertical) }
        }
        ForEach(Array(Self.lists.enumerated()), id: \.offset) { i, f in
            Section {
                TextField(String(localized: f.title), text: Binding(get: { listDrafts[i] ?? "" }, set: { listDrafts[i] = $0 }), axis: .vertical)
            } header: {
                Text(f.title)
            } footer: {
                Text("One per line.")
            }
        }
        Section {
            TextField("AWS prod: read only", text: $accessDraft, axis: .vertical)
        } header: {
            Text("What They May Do")
        } footer: {
            Text("One per line: the system, then what they may do there.")
        }
    }

    private func text(_ key: WritableKeyPath<Person, String?>) -> Binding<String> {
        Binding(get: { draft[keyPath: key] ?? "" }, set: { draft[keyPath: key] = $0.isEmpty ? nil : $0 })
    }

    /// The person as edited: each list a line per item, what they may do "system: level".
    private func saved() -> Person {
        var p = draft
        let split = { (s: String) in s.split(separator: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty } }
        for (i, f) in Self.lists.enumerated() { p[keyPath: f.key] = split(listDrafts[i] ?? "") }
        p.access = split(accessDraft).compactMap { line in
            guard let at = line.firstIndex(of: ":") else { return nil }
            let system = line[..<at].trimmingCharacters(in: .whitespaces)
            let level = line[line.index(after: at)...].trimmingCharacters(in: .whitespaces)
            return system.isEmpty || level.isEmpty ? nil : PersonAccess(system: system, level: level)
        }
        return p
    }
}
