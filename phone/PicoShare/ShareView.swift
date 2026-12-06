// pico in the share sheet: what you're sharing (the page's title and address, the text you
// selected, the images), a line to say what to do with it, and Send.

import SwiftUI

struct ShareView: View {
    @Bindable var model: ShareModel
    let close: () -> Void
    @FocusState private var typing: Bool

    var body: some View {
        NavigationStack {
            Group {
                if let link = model.link {
                    form(mac: link.mac)
                } else {
                    unlinked
                }
            }
            .background(.canvas)
            .navigationTitle("pico")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(model.phase == .ready || model.phase == .reading ? "Cancel" : "Close", action: close)
                        .disabled(model.phase == .sending)
                }
                if model.link != nil {
                    ToolbarItem(placement: .confirmationAction) {
                        Button("Send") { Task { await model.send() } }
                            .disabled(!model.canSend)
                            .accessibilityIdentifier("share-send")
                    }
                }
            }
        }
        .tint(.ink)
        .sensoryFeedback(.success, trigger: model.phase == .sent)
        .onChange(of: model.phase) { _, phase in
            // Sent: a moment to see it went, then back to where you were.
            guard phase == .sent else { return }
            Task {
                try? await Task.sleep(for: .seconds(0.8))
                close()
            }
        }
    }

    private func form(mac: String) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                preview
                comment
                if model.phase == .ready || model.phase == .reading {
                    suggestions
                }
                status(mac: mac)
            }
            .padding(20)
        }
        .scrollDismissesKeyboard(.interactively)
        .onAppear { typing = true }
    }

    // MARK: What's shared

    @ViewBuilder
    private var preview: some View {
        let shared = model.incoming
        VStack(alignment: .leading, spacing: 8) {
            if model.phase == .reading {
                ProgressView().frame(maxWidth: .infinity, alignment: .leading)
            }
            if let title = shared.title {
                Text(title)
                    .font(.headline)
                    .foregroundStyle(.ink)
                    .lineLimit(3)
            }
            if let url = shared.url {
                Label(Self.address(url), systemImage: "link")
                    .font(.footnote)
                    .foregroundStyle(.muted)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }
            if let text = shared.text {
                Text(text)
                    .font(.subheadline)
                    .foregroundStyle(.muted)
                    .lineLimit(6)
                    .padding(.leading, 10)
                    .overlay(alignment: .leading) { Rectangle().fill(.hairlineStrong).frame(width: 2) }
            }
            if !model.thumbnails.isEmpty {
                HStack(spacing: 8) {
                    ForEach(model.thumbnails.indices, id: \.self) { i in
                        Image(uiImage: model.thumbnails[i])
                            .resizable()
                            .scaledToFill()
                            .frame(width: 72, height: 72)
                            .clipShape(.rect(cornerRadius: 10))
                            .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(.hairline, lineWidth: 1))
                    }
                }
                .accessibilityLabel(model.thumbnails.count == 1 ? Text("An image") : Text("\(model.thumbnails.count) images"))
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(14)
        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairline, lineWidth: 1))
        .accessibilityElement(children: .combine)
    }

    // MARK: What to do with it

    private var comment: some View {
        TextField("What should pico do with it? (optional)", text: $model.comment, axis: .vertical)
            .lineLimit(2...8)
            .focused($typing)
            .tint(Color.accentMark)
            .disabled(model.phase != .ready && model.phase != .reading)
            .padding(.horizontal, 14)
            .padding(.vertical, 12)
            .background(.raised, in: .rect(cornerRadius: 14))
            .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(.hairlineStrong, lineWidth: 1))
            .accessibilityIdentifier("share-comment")
    }

    /// A row that runs to the sheet's edges, starting in line with the rest.
    private var suggestions: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(ShareModel.suggestions, id: \.self) { suggestion in
                    Button(suggestion) { model.tap(suggestion) }
                        .buttonStyle(OutlineButtonStyle())
                }
            }
        }
        .scrollIndicators(.hidden)
        .contentMargins(.horizontal, 20, for: .scrollContent)
        .padding(.horizontal, -20)
    }

    /// Where a link goes, as people write it: `example.com/a/b`, not `https://example.com/`.
    static func address(_ url: URL) -> String {
        guard let host = url.host(percentEncoded: false) else { return url.absoluteString }
        let path = url.path(percentEncoded: false)
        return path == "/" ? host : host + path
    }

    // MARK: How it went

    @ViewBuilder
    private func status(mac: String) -> some View {
        switch model.phase {
        case .reading, .ready:
            EmptyView()
        case .sending:
            HStack(spacing: 10) {
                ProgressView()
                Text("Sending to \(mac)…").foregroundStyle(.muted)
            }
            .font(.subheadline)
        case .sent:
            Label("Sent to \(mac)", systemImage: "checkmark.circle.fill")
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(.ink)
        case .saved(let words):
            Label(words, systemImage: "tray.and.arrow.down")
                .font(.subheadline)
                .foregroundStyle(.muted)
        case .refused(let words), .failed(let words):
            Label(words, systemImage: "exclamationmark.circle")
                .font(.subheadline)
                .foregroundStyle(.red)
        }
    }

    // MARK: Not linked

    private var unlinked: some View {
        ContentUnavailableView {
            Label("Link pico First", systemImage: "link")
        } description: {
            Text("Open pico on this iPhone and scan the code your Mac shows in Settings → Phone. Already linked? Open pico once, then share again.")
        } actions: {
            Button("Close", action: close)
                .buttonStyle(OutlineButtonStyle())
        }
    }
}
