// Over the inbox, as on the Mac: what's filtered (each field a chip, × drops it), then unread
// only, the filter menu and how the cards show. The phone's own menus, the Mac's choices.

import SwiftUI

struct InboxBar: View {
    let brief: Brief
    /// Cards the filters (or unread only) hide.
    let hidden: Int
    private var inbox = InboxSettings.shared

    init(brief: Brief, hidden: Int) {
        self.brief = brief
        self.hidden = hidden
    }

    private var items: [InboxItem] { brief.needsYou.map(InboxItem.decision) + brief.cards.map(InboxItem.card) }

    /// Each field's values among the cards (and any picked that none has now), "" last.
    private func distinct(_ values: [String?], _ picked: [String]) -> [String] {
        Array(Set(values.map { $0 ?? "" } + picked)).sorted { a, b in a.isEmpty != b.isEmpty ? b.isEmpty : a < b }
    }

    private var kinds: [InboxKind] { InboxKind.allCases.filter { k in items.contains { $0.kind == k } || inbox.filters.kind.contains(k) } }
    private var froms: [String] { distinct(items.map(\.from), inbox.filters.from) }
    private var projects: [String] { distinct(items.map(\.project), inbox.filters.project) }
    /// Everyone in the cards: who sent them, who else is in their group DMs, who they mention.
    private var people: [String] {
        let known = InboxItem.aliases(items)
        return distinct(items.flatMap { $0.people(known: known) }, inbox.filters.involved)
    }

    var body: some View {
        VStack(spacing: 6) {
            if inbox.finding { findField }
            bar
        }
    }

    @FocusState private var findFocused: Bool

    /// "Find in inbox…": only cards with every word typed show.
    private var findField: some View {
        @Bindable var inbox = inbox
        return HStack(spacing: 8) {
            Image(systemName: "magnifyingglass").foregroundStyle(.dim)
            TextField("Find in inbox…", text: $inbox.query)
                .focused($findFocused)
                .submitLabel(.search)
                .autocorrectionDisabled()
                .textInputAutocapitalization(.never)
                .accessibilityIdentifier("inbox-find")
            Button {
                inbox.query = ""
                inbox.finding = false
            } label: {
                Image(systemName: "xmark").font(.caption.weight(.semibold)).foregroundStyle(.dim).frame(width: 28, height: 28)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Stop Finding")
        }
        .font(.subheadline)
        .padding(.leading, 12)
        .padding(.trailing, 4)
        .frame(height: 38)
        .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(Color.accentMark, lineWidth: 1))
        .onAppear { findFocused = true }
    }

    private var bar: some View {
        HStack(spacing: 4) {
            ScrollView(.horizontal) {
                HStack(spacing: 6) {
                    chips
                    if inbox.display.unreadOnly || inbox.filters.any || !inbox.query.isEmpty {
                        Text(hidden == 0 ? "none hidden" : "\(hidden) hidden")
                            .font(.caption)
                            .foregroundStyle(.dim)
                    }
                }
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
            find
            unread
            filter
            display
        }
        .font(.subheadline.weight(.medium))
        .padding(.vertical, 2)
    }

    // MARK: What's filtered

    @ViewBuilder private var chips: some View {
        let f = inbox.filters
        if !f.kind.isEmpty {
            chip("Type", f.kind.map(\.title), symbol: "circle.dashed") { inbox.filters.kind = [] }
        }
        if !f.from.isEmpty {
            chip("From", f.from.map { $0.isEmpty ? "Pico" : $0 }, symbol: "person") { inbox.filters.from = [] }
        }
        if !f.involved.isEmpty {
            chip("Involved", f.involved, symbol: "person.2") { inbox.filters.involved = [] }
        }
        if !f.project.isEmpty {
            chip("Project", f.project.map { $0.isEmpty ? String(localized: "No project") : $0 }, symbol: "shippingbox") { inbox.filters.project = [] }
        }
        if !f.priority.isEmpty {
            chip("Priority", f.priority.sorted().map { inbox.priorities.name($0) }, symbol: "chart.bar") { inbox.filters.priority = [] }
        }
    }

    private func chip(_ field: LocalizedStringResource, _ values: [String], symbol: String, clear: @escaping () -> Void) -> some View {
        let field = String(localized: field)
        return HStack(spacing: 4) {
            Image(systemName: symbol).font(.caption2)
            Text("\(field): \(values.formatted(.list(type: .or)))").lineLimit(1)
            Button {
                clear()
            } label: {
                Image(systemName: "xmark").font(.caption2.weight(.semibold)).padding(4).contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Stop filtering by \(field.lowercased())")
        }
        .font(.caption)
        .foregroundStyle(.muted)
        .padding(.leading, 8)
        .padding(.trailing, 2)
        .frame(height: 24)
        .overlay(Capsule().strokeBorder(Color.dim.opacity(0.5)))
    }

    // MARK: The three buttons

    private var find: some View {
        Button {
            if inbox.finding {
                inbox.query = ""
                inbox.finding = false
            } else {
                inbox.finding = true
            }
        } label: {
            tool("magnifyingglass", on: inbox.finding)
        }
        .buttonStyle(.plain)
        .keyboardShortcut("f", modifiers: .command)
        .accessibilityLabel("Find in Inbox")
        .accessibilityIdentifier("inbox-find-button")
    }

    private var unread: some View {
        Button {
            inbox.display.unreadOnly.toggle()
        } label: {
            Image(systemName: "tray")
                .overlay(alignment: .topTrailing) {
                    Circle().fill(Color.accentMark).frame(width: 6, height: 6).offset(x: 2, y: -1)
                }
                .foregroundStyle(inbox.display.unreadOnly ? .ink : .dim)
                .frame(width: 34, height: 32)
                .background(inbox.display.unreadOnly ? Color.dim.opacity(0.25) : .clear, in: .rect(cornerRadius: 8))
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Show unread only")
        .accessibilityAddTraits(inbox.display.unreadOnly ? .isSelected : [])
        .accessibilityIdentifier("inbox-unread")
    }

    private var filter: some View {
        Menu {
            Menu {
                ForEach(kinds) { k in
                    Toggle(isOn: binding(inbox.filters.kind.contains(k)) { inbox.toggle(kind: k) }) { Label(k.title, systemImage: k.symbol) }
                }
            } label: { Label("Type", systemImage: "circle.dashed") }
            Menu {
                ForEach(froms, id: \.self) { v in
                    Toggle(v.isEmpty ? "Pico" : v, isOn: binding(inbox.filters.from.contains(v)) { inbox.toggle(from: v) })
                }
            } label: { Label("From", systemImage: "person") }
            .disabled(froms.isEmpty)
            Menu {
                ForEach(people, id: \.self) { v in
                    Toggle(v, isOn: binding(inbox.filters.involved.contains(v)) { inbox.toggle(involved: v) })
                }
            } label: { Label("Involved", systemImage: "person.2") }
            .disabled(people.isEmpty)
            Menu {
                ForEach(projects, id: \.self) { v in
                    Toggle(isOn: binding(inbox.filters.project.contains(v)) { inbox.toggle(project: v) }) {
                        if v.isEmpty {
                            Text("No project")
                        } else {
                            Label(v, systemImage: ProjectLooks.shared.symbol(v) ?? "shippingbox")
                        }
                    }
                }
            } label: { Label("Project", systemImage: "shippingbox") }
            .disabled(projects.isEmpty)
            Menu {
                ForEach(Array(inbox.priorities.names.enumerated()), id: \.offset) { i, name in
                    Toggle(name, isOn: binding(inbox.filters.priority.contains(i)) { inbox.toggle(level: i) })
                }
            } label: { Label("Priority", systemImage: "chart.bar") }
            if inbox.filters.any {
                Divider()
                Button("Clear Filters", systemImage: "xmark") { inbox.filters = InboxFilters() }
            }
        } label: {
            tool("line.3.horizontal.decrease", on: inbox.filters.any)
        }
        .menuActionDismissBehavior(.disabled)
        .accessibilityLabel("Filter")
        .accessibilityIdentifier("inbox-filter")
    }

    private var display: some View {
        @Bindable var inbox = inbox
        return Menu {
            Picker(selection: $inbox.display.groupBy) {
                ForEach(GroupBy.allCases) { Text($0.title).tag($0) }
            } label: {
                Label("Group By", systemImage: "square.stack")
                Text(inbox.display.groupBy.title)
            }
            .pickerStyle(.menu)
            Picker(selection: $inbox.display.order) {
                ForEach(InboxOrder.allCases) { Text($0.title).tag($0) }
            } label: {
                Label("Ordering", systemImage: "arrow.up.arrow.down")
                Text(inbox.display.order.title)
            }
            .pickerStyle(.menu)
            Divider()
            Toggle("Show Unread First", isOn: $inbox.display.unreadFirst)
            Toggle("Show What's Put Off", isOn: $inbox.display.showLater)
            Toggle("Open the Next Card After Acting", isOn: $inbox.display.openNext)
        } label: {
            tool("slider.horizontal.3", on: false)
        }
        .accessibilityLabel("Display Options")
        .accessibilityIdentifier("inbox-display")
    }

    private func tool(_ symbol: String, on: Bool) -> some View {
        Image(systemName: symbol)
            .foregroundStyle(on ? .ink : .dim)
            .frame(width: 34, height: 32)
            .contentShape(.rect)
    }

    private func binding(_ on: Bool, toggle: @escaping () -> Void) -> Binding<Bool> {
        Binding(get: { on }, set: { _ in toggle() })
    }
}
