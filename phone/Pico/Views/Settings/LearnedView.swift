// Settings → Learned, as on the Mac: what Pico learned about how you want things, and how your
// team works. Rules the lead, workers and the chat follow; change them, delete them, or add one.

import SwiftUI

struct LearnedView: View {
    @Environment(AppModel.self) private var model
    @State private var saved: [Learned]?
    @State private var rules: [Learned] = []
    @State private var problem: String?
    @State private var saving = false

    var body: some View {
        Form {
            if saved != nil {
                group(team: false)
                group(team: true)
            } else {
                ProgressView()
            }
            if let problem {
                Section { Text(problem).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Learned")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .confirmationAction) {
                Button(saving ? "Saving…" : "Save") { save() }
                    .disabled(saving || saved == nil || rules == saved)
            }
        }
        .task {
            do {
                let now = try await model.learned()
                saved = now
                rules = now
            } catch {
                problem = error.localizedDescription
            }
        }
    }

    private func group(team: Bool) -> some View {
        Section {
            ForEach(rules.indices.filter { rules[$0].team == team }, id: \.self) { i in
                VStack(alignment: .leading, spacing: 4) {
                    TextField(team ? "A rule of your team" : "A rule of yours", text: $rules[i].rule, axis: .vertical)
                        .lineLimit(1...6)
                    if let from = rules[i].from {
                        Text(from).font(.caption).foregroundStyle(.dim)
                    }
                }
                .swipeActions {
                    Button("Delete", role: .destructive) { rules.remove(at: i) }
                }
            }
            if !rules.contains(where: { $0.team == team }) {
                Text("Nothing yet.").foregroundStyle(.muted)
            }
            Button(team ? "Add a Team Rule" : "Add a Rule for You", systemImage: "plus") {
                rules.append(Learned(id: 0, rule: "", team: team, learnedAt: .now))
            }
        } header: {
            Text(team ? "Your team" : "You")
        } footer: {
            if team {
                Text("How your team works: which channel is for what, how PRs are named, who owns what. Swipe one to delete it.")
            }
        }
    }

    private func save() {
        Task {
            saving = true
            defer { saving = false }
            do {
                let kept = rules.filter { !$0.rule.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
                let now = try await model.save(learned: kept)
                saved = now
                rules = now
                problem = nil
            } catch {
                problem = error.localizedDescription
            }
        }
    }
}

#Preview {
    NavigationStack { LearnedView() }
        .environment(AppModel.preview())
}
