// Settings → Connectors → Slack, as on the Mac: whether it's connected and as whom, connecting
// it (Pico's Slack app from its manifest, then its two tokens), how you write (drafts follow it),
// what comes to Pico besides your DMs and mentions, and who's treated as adversarial.

import SwiftUI
import UIKit

struct SlackView: View {
    @Environment(AppModel.self) private var model
    @State private var status: SlackStatus?
    @State private var style: WritingStyle??
    @State private var groups: [SlackGroup]?
    @State private var channels = ""
    @State private var userToken = ""
    @State private var appToken = ""
    @State private var problem: String?
    @State private var working = false
    @State private var learning = false
    @State private var styleOpen = false
    @State private var disconnecting = false
    @State private var copied = false

    var body: some View {
        Form {
            Section {
                LabeledContent("Status") {
                    HStack(spacing: 6) {
                        Circle().fill(status?.connected == true ? Color.green : status?.configured == true ? .yellow : .secondary).frame(width: 8, height: 8)
                        Text(statusText)
                    }
                }
                if let error = status?.error {
                    Text(error).font(.footnote).foregroundStyle(.red)
                }
                if let last = status?.lastEvent {
                    LabeledContent("Last heard", value: last.formatted(.relative(presentation: .named)))
                }
            } header: {
                Text("Slack")
            } footer: {
                Text("Your DMs, @mentions and threads you're in come to Pico; it drafts replies, and sends one only when you say so.")
            }
            if let status {
                if status.configured {
                    Section {
                        manifestButton
                        Link("Your Slack Apps", destination: URL(string: "https://api.slack.com/apps")!)
                        Button("Disconnect", role: .destructive) { disconnecting = true }
                    } footer: {
                        Text("Pico stops watching Slack and forgets its tokens when you disconnect.")
                    }
                } else {
                    Section {
                        manifestButton
                        Link("Open Slack's Apps Page", destination: URL(string: "https://api.slack.com/apps?new_app=1")!)
                        SecureField("User OAuth Token (xoxp-…)", text: $userToken)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                        SecureField("App-Level Token (xapp-…)", text: $appToken)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                        Button(working ? "Connecting…" : "Connect") { connect() }
                            .disabled(working || userToken.isEmpty || appToken.isEmpty)
                    } header: {
                        Text("Connect")
                    } footer: {
                        Text("Make Pico's Slack app from its manifest (From a manifest, then paste it), install it, then paste its two tokens here.")
                    }
                }
            }
            if status?.connected == true {
                writingSection
                Section {
                    TextField("#incidents, #releases", text: $channels)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    Button("Save Channels") { saveChannels() }
                        .disabled(working || channelList == (status?.channels ?? []))
                    if let groups {
                        if groups.isEmpty {
                            Text("You're not in any Slack groups.").foregroundStyle(.muted)
                        }
                        ForEach(groups) { group in
                            Toggle(isOn: Binding(get: { group.followed }, set: { follow(group, $0) })) {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text("@\(group.handle)")
                                    Text(group.name != group.handle ? "\(group.name): its mentions come to you" : "Its mentions come to you")
                                        .font(.caption)
                                        .foregroundStyle(.muted)
                                }
                            }
                        }
                    }
                } header: {
                    Text("What comes to Pico")
                } footer: {
                    Text("Every message from these channels comes too, besides your DMs, mentions and threads. Ask Pico from Slack, only you see it: Ask Pico in a message's ⋯ menu, or /pico … in a channel.")
                }
            }
            if let adversaries = model.adversaries, !adversaries.isEmpty {
                Section {
                    ForEach(adversaries) { them in
                        HStack {
                            Text(them.name)
                            Spacer()
                            Button("Stop") { Task { await model.stopTreating(them) } }
                                .accessibilityLabel("Stop treating \(them.name) as adversarial")
                        }
                    }
                } header: {
                    Text("Treated as adversarial")
                } footer: {
                    Text("Everything from them goes to quarantine, never read by Pico or acted on.")
                }
            }
            if let problem {
                Section { Text(problem).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Connectors")
        .navigationBarTitleDisplayMode(.inline)
        .task { await load() }
        .refreshable { await load() }
        .confirmationDialog("Disconnect Slack?", isPresented: $disconnecting, titleVisibility: .visible) {
            Button("Disconnect", role: .destructive) { disconnect() }
        } message: {
            Text("Pico stops watching Slack and forgets its tokens.")
        }
    }

    @ViewBuilder private var writingSection: some View {
        Section {
            switch style {
            case .some(.some(let style)):
                LabeledContent("Learned from \(style.messages) of your messages", value: style.learnedAt.formatted(.relative(presentation: .named)))
                VStack(alignment: .leading, spacing: 6) {
                    MarkdownView(style.text)
                        .font(.subheadline)
                        .lineLimit(styleOpen ? nil : 3)
                        .frame(maxHeight: styleOpen ? nil : 64, alignment: .top)
                        .clipped()
                    Button(styleOpen ? "Show Less" : "Show All") { withAnimation { styleOpen.toggle() } }
                        .font(.footnote.weight(.semibold))
                }
                Button(learning ? "Learning…" : "Learn Again") { learn() }.disabled(learning)
            case .some(.none):
                Text("Pico reads your recent messages and writes drafts the way you do.").foregroundStyle(.muted)
                Button(learning ? "Learning…" : "Learn Now") { learn() }.disabled(learning)
            case .none:
                ProgressView()
            }
        } header: {
            Text("How you write")
        }
    }

    private var manifestButton: some View {
        Button(copied ? "Copied" : "Copy Manifest") {
            Task {
                do {
                    UIPasteboard.general.string = try await model.slackManifest()
                    copied = true
                } catch {
                    problem = error.localizedDescription
                }
            }
        }
    }

    private var statusText: String {
        guard let status else { return "…" }
        if status.connected {
            return [status.user.map { String(localized: "Connected as \($0)") } ?? String(localized: "Connected"), status.team.map { String(localized: "in \($0)") }]
                .compactMap { $0 }.joined(separator: " ")
        }
        return status.configured ? String(localized: "Not connected") : String(localized: "Not set up")
    }

    private var channelList: [String] {
        channels.split(whereSeparator: { $0 == "," || $0.isWhitespace }).map { $0.hasPrefix("#") ? String($0) : "#\($0)" }
    }

    private func load() async {
        do {
            let s = try await model.slack()
            status = s
            channels = s.channels.joined(separator: ", ")
            problem = nil
            if s.connected {
                async let style = model.slackStyle()
                async let groups = model.slackGroups()
                self.style = .some(try await style)
                self.groups = (try? await groups) ?? []
            }
        } catch {
            problem = error.localizedDescription
        }
        await model.loadAdversaries()
    }

    private func connect() {
        Task {
            working = true
            defer { working = false }
            do {
                status = try await model.connectSlack(userToken: userToken, appToken: appToken)
                userToken = ""
                appToken = ""
                await load()
            } catch {
                problem = error.localizedDescription
            }
        }
    }

    private func disconnect() {
        Task {
            do {
                status = try await model.disconnectSlack()
                style = nil
                groups = nil
            } catch {
                problem = error.localizedDescription
            }
        }
    }

    private func saveChannels() {
        Task {
            working = true
            defer { working = false }
            do {
                status = try await model.follow(channels: channelList)
                channels = status?.channels.joined(separator: ", ") ?? channels
            } catch {
                problem = error.localizedDescription
            }
        }
    }

    private func follow(_ group: SlackGroup, _ on: Bool) {
        let ids = (groups ?? []).filter { $0.id == group.id ? on : $0.followed }.map(\.id)
        Task {
            do {
                groups = try await model.follow(groups: ids)
            } catch {
                problem = error.localizedDescription
            }
        }
    }

    private func learn() {
        Task {
            learning = true
            defer { learning = false }
            do {
                style = .some(try await model.learnSlackStyle())
            } catch {
                problem = error.localizedDescription
            }
        }
    }
}

#Preview {
    NavigationStack { SlackView() }
        .environment(AppModel.preview())
}
