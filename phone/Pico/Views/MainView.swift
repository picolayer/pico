// The app once linked, laid out like the Mac's panel: the prompt first (at the bottom, in reach
// of your thumb), what you just asked right over it, and cards, tasks, history and chat a tap
// apart at the top.

import SwiftUI

enum HomeTab: String, CaseIterable, Identifiable {
    case cards, tasks, history, chat

    var id: Self { self }

    var title: LocalizedStringKey {
        switch self {
        case .cards: "Cards"
        case .tasks: "Tasks"
        case .history: "History"
        case .chat: "Chat"
        }
    }
}

/// Where a row takes you.
enum Route: Hashable {
    case card(Int)
    case decision(Int)
    case task(Int)
}

struct MainView: View {
    @Environment(AppModel.self) private var model
    @SceneStorage("home.tab") private var tab = HomeTab.cards
    @State private var draft = ""
    @FocusState private var typing: Bool
    @State private var settingsOpen = false
    @State private var cameraOpen = false
    @State private var path: [Route] = []

    var body: some View {
        NavigationStack(path: $path) {
            page
                .connectionBanner()
                .toolbarVisibility(.hidden, for: .navigationBar)
                .safeAreaBar(edge: .top) { header }
                // An inset, not a bar: in `safeAreaBar` the field never hears that it should let go
                // of the keyboard, so it stayed up after sending.
                .safeAreaInset(edge: .bottom) { prompt }
                .navigationDestination(for: Route.self) { route in
                    switch route {
                    case .card(let id): CardDetailView(id: id)
                    case .decision(let id): DecisionDetailView(id: id)
                    case .task(let id): TaskDetailView(id: id)
                    }
                }
        }
        .sheet(isPresented: $settingsOpen) { SettingsView() }
        // A photo taken: say what it's about.
        .fullScreenCover(isPresented: $cameraOpen, onDismiss: { if !model.photos.isEmpty { typeSoon() } }) {
            CameraSheet { model.photos.append($0) }
        }
        .sensoryFeedback(.success, trigger: model.successes)
        // The Action button, Camera Control, a control, Siri or `pico://ask`: back home, then
        // straight to typing, or to the camera.
        .onChange(of: model.launch, initial: true) { _, launch in
            guard let launch else { return }
            model.launch = nil
            settingsOpen = false
            path = []
            switch launch {
            case .prompt:
                cameraOpen = false
                typeSoon()
            case .camera:
                cameraOpen = true
            }
        }
        // A notification tapped: straight to what it's about.
        .onChange(of: model.opening, initial: true) { _, route in
            guard let route else { return }
            settingsOpen = false
            path = [route]
            model.opening = nil
        }
        .alert("Something went wrong", isPresented: problem) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(model.problem ?? "")
        }
    }

    private var page: some View {
        Group {
            switch tab {
            case .cards: CardsView()
            case .tasks: TasksView()
            case .history: HistoryView()
            case .chat: ChatView()
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(.canvas)
        .scrollDismissesKeyboard(.interactively)
        .dismissesKeyboard($typing)
    }

    // MARK: The tabs

    private var header: some View {
        tabs
            .dismissesKeyboard($typing)
    }

    private var tabs: some View {
        HStack(spacing: 12) {
            ScrollView(.horizontal) {
                HStack(spacing: 18) {
                    ForEach(HomeTab.allCases) { item in
                        TabButton(title: item.title, count: count(item), selected: tab == item) {
                            tab = item
                        }
                        .accessibilityIdentifier("tab-\(item.rawValue)")
                    }
                }
                .padding(.horizontal, 20)
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
            Button {
                settingsOpen = true
            } label: {
                Image(systemName: "gearshape")
                    .font(.body.weight(.medium))
                    .frame(width: 22, height: 22)
            }
            .buttonStyle(.glass)
            .buttonBorderShape(.circle)
            .overlay(alignment: .topTrailing) {
                if case .offline = model.connection {
                    Circle().fill(.orange).frame(width: 9, height: 9).offset(x: 1, y: -1)
                }
            }
            .accessibilityLabel("Settings")
            .padding(.trailing, 16)
        }
        .padding(.vertical, 4)
    }

    private func count(_ item: HomeTab) -> Int? {
        guard let brief = model.brief else { return nil }
        let n = switch item {
        case .cards: brief.needsYou.count + brief.cards.count
        case .tasks: brief.inProgress.count + brief.blocked.count
        case .history, .chat: 0
        }
        return n > 0 ? n : nil
    }

    // MARK: The prompt

    private var prompt: some View {
        GlassEffectContainer(spacing: 10) {
            VStack(spacing: 10) {
                // Chat shows what you asked in its place already.
                if tab != .chat {
                    RequestsView { tab = .chat }
                }
                if !model.photos.isEmpty {
                    AttachedPhotos(photos: model.photos) { photo in
                        model.photos.removeAll { $0.id == photo.id }
                    }
                }
                Composer(
                    text: $draft,
                    placeholder: model.photos.isEmpty ? Placeholder.now() : String(localized: "What's it about?"),
                    focus: $typing,
                    attached: !model.photos.isEmpty,
                    send: send
                )
            }
        }
        .padding(.horizontal, 12)
        .padding(.bottom, 6)
        .animation(.smooth, value: model.requests)
        .animation(.smooth, value: model.photos)
    }

    private func send() {
        let text = draft
        let photos = model.photos
        draft = ""
        model.photos = []
        Task { await model.say(text, photos: photos) }
    }

    /// Up comes the keyboard, once the screen has settled (opening the app, closing the camera).
    private func typeSoon() {
        Task {
            try? await Task.sleep(for: .milliseconds(350))
            typing = true
        }
    }

    private var problem: Binding<Bool> {
        Binding(get: { model.problem != nil }, set: { if !$0 { model.problem = nil } })
    }
}

/// One of the tabs: its name, and how many are in it.
private struct TabButton: View {
    let title: LocalizedStringKey
    let count: Int?
    let selected: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(alignment: .firstTextBaseline, spacing: 5) {
                Text(title)
                    .font(.headline)
                    .foregroundStyle(selected ? .ink : .dim)
                if let count {
                    Text(count, format: .number)
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(selected ? .muted : .dim)
                }
            }
            .padding(.vertical, 10)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(selected ? [.isSelected, .isButton] : .isButton)
        .sensoryFeedback(.selection, trigger: selected) { _, now in now }
    }
}

/// Says so when the Mac can't be reached, with a way to try again now.
struct ConnectionBanner: ViewModifier {
    @Environment(AppModel.self) private var model

    func body(content: Content) -> some View {
        content.safeAreaInset(edge: .top, spacing: 0) {
            if case .offline(let why) = model.connection, model.brief != nil {
                HStack(spacing: 10) {
                    Image(systemName: "wifi.exclamationmark")
                        .foregroundStyle(.orange)
                    Text(why)
                        .font(.footnote)
                        .foregroundStyle(.muted)
                        .lineLimit(2)
                    Spacer(minLength: 0)
                    Button("Retry") { model.reconnect() }
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(.ink)
                }
                .padding(.horizontal, 20)
                .padding(.vertical, 10)
                .background(.canvas)
                .overlay(alignment: .bottom) { Rectangle().fill(.hairline).frame(height: 1) }
                .transition(.opacity)
            }
        }
        .animation(.smooth, value: model.connection)
    }
}

/// What a screen shows before the Mac first answers: connecting, or why it can't.
struct ConnectingView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        switch model.connection {
        case .offline(let why):
            ContentUnavailableView {
                Label("Can't Reach \(model.link?.mac ?? "Your Mac")", systemImage: "wifi.exclamationmark")
            } description: {
                Text(why)
            } actions: {
                Button("Try Again") { model.reconnect() }
                    .buttonStyle(OutlineButtonStyle())
            }
        default:
            VStack(spacing: 12) {
                ProgressView()
                Text("Connecting to \(model.link?.mac ?? "your Mac")…")
                    .foregroundStyle(.muted)
            }
        }
    }
}

extension View {
    func connectionBanner() -> some View {
        modifier(ConnectionBanner())
    }
}

#Preview {
    MainView()
        .environment(AppModel.preview())
}
