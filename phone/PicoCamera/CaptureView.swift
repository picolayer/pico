// Pico's camera, the whole screen: the same in the app and on the lock screen (`PicoCamera`), as
// Apple asks. It says plainly it's Pico's input, not the Camera app: Pico at the top, a scanner's
// corners and the shutter in your accent, and under the viewfinder the modes you swipe between
// (Ask, Describe, Find similar, your own), with what the one you're on does. Its own controls,
// so nothing sits over anything: close at the top left, flash at the top right, the other camera
// beside the shutter. Tap the shutter for a photo, hold it for a video (up to a minute). The
// Camera Control and the volume buttons take one too, once the camera's up: the press that
// opened it doesn't count (Apple's picker took that one for a photo, and blinked). Sliding on the
// Camera Control zooms, or switches modes.

import AVFoundation
import AVKit
import SwiftUI

struct CaptureView: View {
    /// The modes to swipe between: Ask first.
    let modes: [CameraMode]
    /// The accent's shade Pico is drawn in.
    var colour: UInt32 = CameraLook.teal
    /// In the app: it can ask to use the camera, and closes. On the lock screen it can't do either.
    var inApp = true
    /// What happened to the last one (the lock screen's: "Opening Pico…").
    var status: String?
    /// What was taken, in which mode. Called before a video's file is let go: keep it then.
    let took: (Captured, CameraMode) -> Void
    /// Closes the camera (the app's).
    var close: (() -> Void)?

    @State var engine = CameraEngine()
    @State private var selected = 0
    /// The shutter's being held (a video starts if it's held a moment).
    @State private var holding: Task<Void, Never>?
    /// The Camera Control (or a volume button) went down while the camera was up.
    @State private var pressed: Task<Void, Never>?
    @State private var blink = false

    private var accent: Color { Color(hex: colour) }
    private var mode: CameraMode { modes.indices.contains(selected) ? modes[selected] : .ask }

    var body: some View {
        ZStack {
            Color.black.ignoresSafeArea()
            viewfinder
                .ignoresSafeArea()
                .gesture(swipe)
            ScannerCorners()
                .stroke(accent, style: StrokeStyle(lineWidth: 4, lineCap: .round, lineJoin: .round))
                .shadow(color: accent.opacity(0.6), radius: 6)
                .padding(.horizontal, 22)
                .padding(.top, 64)
                .padding(.bottom, 214)
                .opacity(engine.state == .ready ? 1 : 0)
                .allowsHitTesting(false)
            if blink {
                Color.black.ignoresSafeArea().allowsHitTesting(false)
            }
            VStack(spacing: 0) {
                top
                if let status { statusLine(status) }
                Spacer(minLength: 0)
                problem
                Spacer(minLength: 0)
                Group {
                    hint
                    strip
                }
                .opacity(engine.controlsUp ? 0 : 1)
                bottom
            }
        }
        .preferredColorScheme(.dark)
        .statusBarHidden()
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("pico-camera")
        .onCameraCaptureEvent { event in hardware(event.phase) }
        .task {
            await engine.start(modes: modes.map(\.name), mode: selected, askFirst: inApp)
        }
        .onDisappear { engine.stop() }
        .onChange(of: engine.pickedMode) { _, picked in
            if let picked, modes.indices.contains(picked) { withAnimation(.snappy) { selected = picked } }
        }
        .onChange(of: selected) { _, now in engine.show(mode: now) }
        .onChange(of: engine.shutters) {
            blink = true
            withAnimation(.easeOut(duration: 0.25).delay(0.05)) { blink = false }
        }
        .sensoryFeedback(.selection, trigger: selected)
    }

    // MARK: The viewfinder

    @ViewBuilder private var viewfinder: some View {
        if engine.standIn {
            StandIn()
        } else {
            CameraPreview(engine: engine)
        }
    }

    /// A swipe across the viewfinder: the next mode, or the one before.
    private var swipe: some Gesture {
        DragGesture(minimumDistance: 30).onEnded { drag in
            let dx = drag.translation.width
            guard abs(dx) > 40, abs(dx) > abs(drag.translation.height) else { return }
            step(dx < 0 ? 1 : -1)
        }
    }

    private func step(_ by: Int) {
        let next = selected + by
        guard modes.indices.contains(next), !engine.recording else { return }
        withAnimation(.snappy) { selected = next }
    }

    // MARK: The top: close, Pico, flash

    private var top: some View {
        HStack {
            if let close {
                round("xmark", label: "Close") { close() }
                    .accessibilityIdentifier("camera-close")
                    .disabled(engine.recording)
            } else {
                Color.clear.frame(width: 44, height: 44)
            }
            Spacer()
            title
            Spacer()
            if engine.hasFlash, !engine.recording {
                round(flashSymbol, label: flashLabel) { engine.flash = nextFlash }
                    .foregroundStyle(engine.flash == .on ? accent : .white)
                    .accessibilityIdentifier("camera-flash")
            } else {
                Color.clear.frame(width: 44, height: 44)
            }
        }
        .padding(.horizontal, 16)
        .padding(.top, 8)
    }

    @ViewBuilder private var title: some View {
        if let since = engine.recordingSince {
            TimelineView(.periodic(from: since, by: 1)) { context in
                let seconds = Int(context.date.timeIntervalSince(since))
                HStack(spacing: 6) {
                    Circle().fill(.red).frame(width: 8, height: 8)
                    Text(String(format: "%d:%02d", seconds / 60, seconds % 60)).monospacedDigit()
                }
                .font(.footnote.weight(.semibold))
                .padding(.horizontal, 12)
                .padding(.vertical, 6)
                .background(.black.opacity(0.5), in: Capsule())
            }
            .accessibilityLabel("Recording")
        } else {
            HStack(spacing: 6) {
                PicoView(pose: .idle, colour: colour, spin: 0)
                    .frame(width: 22, height: 22)
                Text("Pico Camera")
                    .font(.footnote.weight(.semibold))
            }
            .padding(.leading, 6)
            .padding(.trailing, 12)
            .padding(.vertical, 5)
            .background(.black.opacity(0.45), in: Capsule())
            .overlay(Capsule().stroke(accent.opacity(0.7), lineWidth: 1))
            .accessibilityElement(children: .combine)
            .accessibilityLabel("Pico Camera: what you take goes to Pico")
        }
    }

    private func statusLine(_ text: String) -> some View {
        Text(text)
            .font(.callout.weight(.medium))
            .padding(.horizontal, 14)
            .padding(.vertical, 8)
            .background(.black.opacity(0.7), in: Capsule())
            .padding(.top, 12)
    }

    private var flashSymbol: String {
        switch engine.flash {
        case .on: "bolt.fill"
        case .auto: "bolt.badge.automatic"
        default: "bolt.slash"
        }
    }

    private var flashLabel: LocalizedStringKey {
        switch engine.flash {
        case .on: "Flash on"
        case .auto: "Flash automatic"
        default: "Flash off"
        }
    }

    private var nextFlash: AVCaptureDevice.FlashMode {
        switch engine.flash {
        case .off: .auto
        case .auto: .on
        default: .off
        }
    }

    // MARK: When there's no camera

    @ViewBuilder private var problem: some View {
        switch engine.state {
        case .denied:
            VStack(spacing: 10) {
                Image(systemName: "camera.fill").font(.largeTitle)
                Text("Pico can't use the camera").font(.headline)
                Text(inApp ? "Allow it in Settings, under Pico." : "Open Pico to allow it.")
                    .font(.subheadline)
                    .foregroundStyle(.white.opacity(0.75))
                if inApp {
                    SettingsLink()
                }
            }
            .multilineTextAlignment(.center)
            .padding(.horizontal, 40)
        case .failed(let why):
            Text(why)
                .font(.subheadline)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 40)
        case .starting, .ready:
            EmptyView()
        }
    }

    // MARK: The modes

    /// What the mode you're on does with what you take.
    private var hint: some View {
        Text(mode.hint)
            .font(.footnote)
            .foregroundStyle(.white.opacity(0.9))
            .multilineTextAlignment(.center)
            .lineLimit(2)
            .padding(.horizontal, 14)
            .padding(.vertical, 6)
            .background(.black.opacity(0.45), in: .rect(cornerRadius: 12))
            .padding(.horizontal, 32)
            .padding(.bottom, 12)
            .id(mode.id)
            .transition(.opacity)
            .accessibilityIdentifier("camera-hint")
    }

    /// The modes in a line, the one you're on in the middle.
    private var strip: some View {
        ModeRow(selected: selected) {
            ForEach(modes.indices, id: \.self) { i in modeButton(i) }
        }
        .frame(maxWidth: .infinity)
        .animation(.snappy, value: selected)
        .frame(height: 36)
        .padding(.bottom, 18)
        .allowsHitTesting(!engine.recording)
    }

    private func modeButton(_ i: Int) -> some View {
        let on = i == selected
        return Button {
            withAnimation(.snappy) { selected = i }
        } label: {
            Label(modes[i].name, systemImage: Self.symbol(modes[i].symbol))
                .font(.footnote.weight(.semibold))
                .labelStyle(.titleAndIcon)
                .foregroundStyle(on ? Color.black : Color.white.opacity(0.85))
                .padding(.horizontal, 12)
                .padding(.vertical, 7)
                .background(on ? AnyShapeStyle(accent) : AnyShapeStyle(.black.opacity(0.35)), in: Capsule())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("camera-mode-\(modes[i].id)")
        .accessibilityAddTraits(on ? .isSelected : [])
    }

    /// The symbol's name, if there's such a symbol here; a sparkle if not.
    static func symbol(_ name: String) -> String {
        UIImage(systemName: name) == nil ? "sparkles" : name
    }

    // MARK: The bottom: the shutter, the other camera

    private var bottom: some View {
        HStack {
            Color.clear.frame(width: 52, height: 52)
            Spacer()
            Shutter(colour: accent, symbol: mode.sends ? Self.symbol(mode.symbol) : nil, since: engine.recordingSince)
                .gesture(shutterPress)
                .accessibilityElement()
                .accessibilityAddTraits(.isButton)
                .accessibilityLabel(mode.sends ? "Take and send: \(mode.name)" : "Take")
                .accessibilityIdentifier("camera-shutter")
                .accessibilityAction { shoot() }
            Spacer()
            if engine.state == .ready {
                round("arrow.triangle.2.circlepath", label: "Switch camera", size: 52) {
                    Task { await engine.flip() }
                }
                .disabled(engine.recording)
                .opacity(engine.recording ? 0 : 1)
                .accessibilityIdentifier("camera-flip")
            } else {
                Color.clear.frame(width: 52, height: 52)
            }
        }
        .padding(.horizontal, 32)
        .padding(.bottom, 24)
    }

    /// Down: a photo when you let go soon; held a moment, a video until you let go.
    private var shutterPress: some Gesture {
        DragGesture(minimumDistance: 0)
            .onChanged { _ in
                guard holding == nil, engine.state == .ready else { return }
                holding = Task {
                    try? await Task.sleep(for: .milliseconds(450))
                    guard !Task.isCancelled else { return }
                    film()
                }
            }
            .onEnded { _ in
                guard let hold = holding else { return }
                holding = nil
                hold.cancel()
                if engine.recording { engine.stopVideo() } else { shoot() }
            }
    }

    /// The Camera Control or a volume button: as the shutter. A press that began before the camera
    /// was up (the one that opened it) is let go of.
    private func hardware(_ phase: AVCaptureEventPhase) {
        guard engine.state == .ready else { return }
        switch phase {
        case .began:
            guard pressed == nil else { return }
            pressed = Task {
                try? await Task.sleep(for: .milliseconds(500))
                guard !Task.isCancelled else { return }
                film()
            }
        case .ended:
            guard let press = pressed else { return }
            pressed = nil
            press.cancel()
            if engine.recording { engine.stopVideo() } else { shoot() }
        case .cancelled:
            pressed?.cancel()
            pressed = nil
            if engine.recording { engine.stopVideo() }
        @unknown default:
            break
        }
    }

    private func shoot() {
        guard engine.state == .ready, !engine.recording else { return }
        let mode = mode
        Task {
            if let jpeg = await engine.photo() { took(.photo(jpeg), mode) }
        }
    }

    private func film() {
        let mode = mode
        engine.startVideo { file in
            guard let file else { return }
            took(.video(file), mode)
            try? FileManager.default.removeItem(at: file)
        }
    }

    private func round(_ symbol: String, label: LocalizedStringKey, size: CGFloat = 44, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: symbol)
                .font(.system(size: size * 0.4, weight: .semibold))
                .frame(width: size, height: size)
                .background(.black.opacity(0.45), in: Circle())
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
    }
}

/// The modes in a row, the selected one in the middle (the others run off the sides).
struct ModeRow: Layout {
    var selected: Int
    var spacing: CGFloat = 10

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let sizes = subviews.map { $0.sizeThatFits(.unspecified) }
        let width = sizes.reduce(0) { $0 + $1.width } + spacing * CGFloat(max(sizes.count - 1, 0))
        return CGSize(width: proposal.width ?? width, height: sizes.map(\.height).max() ?? 0)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        let sizes = subviews.map { $0.sizeThatFits(.unspecified) }
        guard !sizes.isEmpty else { return }
        var starts: [CGFloat] = []
        var x: CGFloat = 0
        for size in sizes {
            starts.append(x)
            x += size.width + spacing
        }
        let i = min(max(selected, 0), sizes.count - 1)
        let left = bounds.midX - (starts[i] + sizes[i].width / 2)
        for (k, subview) in subviews.enumerated() {
            subview.place(at: CGPoint(x: left + starts[k], y: bounds.midY), anchor: .leading, proposal: ProposedViewSize(sizes[k]))
        }
    }
}

/// Opens Pico's page in Settings (to allow the camera).
private struct SettingsLink: View {
    @Environment(\.openURL) private var openURL

    var body: some View {
        Button("Open Settings") {
            if let url = URL(string: UIApplication.openSettingsURLString) { openURL(url) }
        }
        .buttonStyle(.borderedProminent)
        .padding(.top, 6)
    }
}

/// The shutter: a white ring around your accent, with the mode's icon when it sends at once.
/// Recording, a red square, and the ring fills over the minute.
struct Shutter: View {
    let colour: Color
    let symbol: String?
    let since: Date?

    var body: some View {
        ZStack {
            Circle().stroke(.white, lineWidth: 5).frame(width: 78, height: 78)
            if let since {
                TimelineView(.animation) { context in
                    let done = min(context.date.timeIntervalSince(since) / CameraEngine.longestVideo, 1)
                    Circle()
                        .trim(from: 0, to: done)
                        .stroke(.red, style: StrokeStyle(lineWidth: 5, lineCap: .round))
                        .rotationEffect(.degrees(-90))
                        .frame(width: 78, height: 78)
                }
                RoundedRectangle(cornerRadius: 8).fill(.red).frame(width: 30, height: 30)
            } else {
                Circle().fill(colour).frame(width: 64, height: 64)
                if let symbol {
                    Image(systemName: symbol)
                        .font(.title2.weight(.bold))
                        .foregroundStyle(.black)
                }
            }
        }
        .frame(width: 84, height: 84)
        .contentShape(Circle())
        .animation(.snappy, value: since)
    }
}

/// What the camera sees.
struct CameraPreview: UIViewRepresentable {
    let engine: CameraEngine

    func makeUIView(context: Context) -> PreviewView {
        let view = PreviewView()
        view.preview.videoGravity = .resizeAspectFill
        engine.attach(view.preview)
        return view
    }

    func updateUIView(_ view: PreviewView, context: Context) {}

    final class PreviewView: UIView {
        override class var layerClass: AnyClass { AVCaptureVideoPreviewLayer.self }
        var preview: AVCaptureVideoPreviewLayer { layer as! AVCaptureVideoPreviewLayer }
    }
}

/// Where there's no camera (the Simulator, tests): something to look at, for the rest.
struct StandIn: View {
    var body: some View {
        ZStack {
            LinearGradient(colors: [Color(white: 0.45), Color(white: 0.15)], startPoint: .top, endPoint: .bottom)
            Circle()
                .fill(Color(red: 0.95, green: 0.6, blue: 0.2))
                .frame(width: 180, height: 180)
                .offset(y: -40)
        }
        .accessibilityHidden(true)
    }
}

/// Pico's own teal, until the app says your accent.
enum CameraLook {
    static let teal: UInt32 = 0x00F0C8
}

/// A viewfinder's four corners, as a scanner draws them.
struct ScannerCorners: Shape {
    func path(in rect: CGRect) -> Path {
        let arm = min(rect.width, rect.height) * 0.12
        let r: CGFloat = 14
        var p = Path()
        // Top left, top right, bottom right, bottom left: each an arm, a rounded turn, an arm.
        for (corner, dx, dy) in [
            (CGPoint(x: rect.minX, y: rect.minY), 1.0, 1.0),
            (CGPoint(x: rect.maxX, y: rect.minY), -1.0, 1.0),
            (CGPoint(x: rect.maxX, y: rect.maxY), -1.0, -1.0),
            (CGPoint(x: rect.minX, y: rect.maxY), 1.0, -1.0),
        ] {
            p.move(to: CGPoint(x: corner.x, y: corner.y + dy * arm))
            p.addLine(to: CGPoint(x: corner.x, y: corner.y + dy * r))
            p.addQuadCurve(to: CGPoint(x: corner.x + dx * r, y: corner.y), control: corner)
            p.addLine(to: CGPoint(x: corner.x + dx * arm, y: corner.y))
        }
        return p
    }
}
