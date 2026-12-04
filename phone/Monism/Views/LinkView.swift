// Linking this iPhone to the Mac monism runs on: turn on Tailscale on both, show the code on the
// Mac (Settings → Phone), scan it.

import AVFoundation
import SwiftUI
import UIKit

struct LinkView: View {
    @Environment(AppModel.self) private var model
    /// A code the Camera app opened monism with: linked to at once.
    @Binding var incoming: LinkCode?
    @State private var scanning = false
    @State private var linking: LinkCode?
    @State private var failure: String?

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(spacing: 32) {
                    VStack(spacing: 16) {
                        RingMark()
                            .frame(width: 88, height: 88)
                            .padding(.top, 24)
                        Text("Link your Mac")
                            .font(.largeTitle.bold())
                        Text("See what needs you, decide, and ask monism anything, wherever you are. monism keeps running on your Mac.")
                            .font(.body)
                            .foregroundStyle(.muted)
                            .multilineTextAlignment(.center)
                    }
                    if let reason = model.unlinkedReason {
                        Label(reason, systemImage: "link")
                            .font(.subheadline)
                            .padding(12)
                            .frame(maxWidth: .infinity)
                            .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairlineStrong, lineWidth: 1))
                    }
                    VStack(alignment: .leading, spacing: 20) {
                        Step(number: 1, symbol: "network.badge.shield.half.filled",
                             text: "Turn on Tailscale on this iPhone and on your Mac, signed in to the same account.")
                        Step(number: 2, symbol: "macbook",
                             text: "On your Mac, open monism's Settings → Phone, and click **Link an iPhone**.")
                        Step(number: 3, symbol: "qrcode.viewfinder",
                             text: "Scan the code it shows: here, or with the Camera app.")
                    }
                }
                .padding(.horizontal, 24)
                .padding(.bottom, 24)
                .frame(maxWidth: 520)
                .frame(maxWidth: .infinity)
            }
            .scrollBounceBehavior(.basedOnSize)
            .safeAreaInset(edge: .bottom) {
                actions
            }
            .sheet(isPresented: $scanning) {
                ScannerSheet { code in
                    scanning = false
                    Task { await link(code) }
                }
            }
            .alert("Couldn't link", isPresented: failed) {
                Button("OK", role: .cancel) {}
            } message: {
                Text(failure ?? "")
            }
            .onChange(of: incoming, initial: true) { _, code in
                guard let code else { return }
                incoming = nil
                Task { await link(code) }
            }
        }
    }

    @ViewBuilder private var actions: some View {
        VStack(spacing: 12) {
            if let linking {
                HStack(spacing: 10) {
                    ProgressView()
                    Text("Linking to \(linking.mac)…")
                        .foregroundStyle(.muted)
                }
                .frame(maxWidth: .infinity, minHeight: 50)
            } else {
                Button {
                    scanning = true
                } label: {
                    Label("Scan Code", systemImage: "qrcode.viewfinder")
                }
                .buttonStyle(PrimaryButtonStyle())
                // The Mac's "Copy link", for when the camera can't be used.
                PasteButton(payloadType: String.self) { strings in
                    let code = strings.lazy.compactMap { LinkCode($0) }.first
                    Task { @MainActor in
                        guard let code else {
                            failure = String(localized: "That isn't a link from monism. On your Mac, click Copy link under the code.")
                            return
                        }
                        await link(code)
                    }
                }
                .labelStyle(.titleAndIcon)
                .buttonBorderShape(.capsule)
            }
        }
        .padding(.horizontal, 24)
        .padding(.vertical, 12)
        .frame(maxWidth: 520)
    }

    private var failed: Binding<Bool> {
        Binding(get: { failure != nil }, set: { if !$0 { failure = nil } })
    }

    private func link(_ code: LinkCode) async {
        guard linking == nil else { return }
        linking = code
        defer { linking = nil }
        do {
            let device = UIDevice.current
            let link = try await Daemon.link(code, name: device.name, model: device.model)
            model.linked(link)
        } catch {
            failure = error.localizedDescription
        }
    }
}

/// One step of linking.
private struct Step: View {
    let number: Int
    let symbol: String
    let text: LocalizedStringKey

    var body: some View {
        HStack(alignment: .top, spacing: 14) {
            Image(systemName: symbol)
                .font(.title2)
                .foregroundStyle(Color.accentMark)
                .frame(width: 36)
                .accessibilityHidden(true)
            Text(text)
                .fixedSize(horizontal: false, vertical: true)
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel(Text("Step \(number): \(Text(text))"))
    }
}

/// monism's mark: the neon ring.
struct RingMark: View {
    var body: some View {
        GeometryReader { geo in
            let width = geo.size.width * 0.18
            ZStack {
                Circle()
                    .stroke(.tint, lineWidth: width)
                    .blur(radius: width * 0.6)
                    .opacity(0.5)
                Circle()
                    .stroke(.tint, lineWidth: width)
            }
            .padding(width / 2)
        }
        .aspectRatio(1, contentMode: .fit)
        .accessibilityHidden(true)
    }
}

/// A code scanned while this iPhone is linked: link to that Mac instead?
struct RelinkSheet: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let code: LinkCode
    @State private var working = false
    @State private var failure: String?

    var body: some View {
        NavigationStack {
            VStack(spacing: 16) {
                Image(systemName: "link.badge.plus")
                    .font(.system(size: 44))
                    .foregroundStyle(Color.accentMark)
                Text("Link to \(code.mac)?")
                    .font(.title2.bold())
                Text("This iPhone is linked to \(model.link?.mac ?? "a Mac") now. Linking to \(code.mac) unlinks it from there.")
                    .multilineTextAlignment(.center)
                    .foregroundStyle(.muted)
                if let failure {
                    Text(failure).font(.footnote).foregroundStyle(.red).multilineTextAlignment(.center)
                }
            }
            .padding(24)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", role: .cancel) { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Link") {
                        Task { await relink() }
                    }
                    .disabled(working)
                }
            }
        }
        .presentationDetents([.medium])
    }

    private func relink() async {
        working = true
        defer { working = false }
        do {
            let device = UIDevice.current
            let link = try await Daemon.link(code, name: device.name, model: device.model)
            await model.unlink()
            model.linked(link)
            dismiss()
        } catch {
            failure = error.localizedDescription
        }
    }
}

#Preview {
    LinkView(incoming: .constant(nil))
        .environment(AppModel.preview(linked: false))
}
