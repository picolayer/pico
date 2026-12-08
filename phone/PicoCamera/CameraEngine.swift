// Pico's own camera, under its look (`CaptureView`): the rear or front camera, photos (with flash)
// and videos up to a minute (with sound once the microphone's allowed), and the Camera Control's
// own controls: sliding on it zooms, or switches the camera's modes. The same in the app and on
// the lock screen (`PicoCamera`). Its work runs on its own queue (starting a camera takes a
// moment); what it says back comes on the main actor. In the Simulator there's no camera: a
// stand-in takes a made-up photo, so the rest can be seen and tested.

import AVFoundation
import Observation
import UIKit

@MainActor
@Observable
final class CameraEngine {
    enum State: Equatable {
        case starting
        case ready
        /// Not allowed to use the camera.
        case denied
        /// It didn't start, and why.
        case failed(String)
    }

    private(set) var state: State = .starting
    /// A stand-in for the camera (the Simulator, tests): what it takes is made up.
    let standIn: Bool
    /// Recording a video, since when.
    private(set) var recordingSince: Date?
    var recording: Bool { recordingSince != nil }
    /// The flash for the next photo.
    var flash: AVCaptureDevice.FlashMode = .off
    private(set) var hasFlash = false
    private(set) var front = false
    /// Goes up as each photo is taken (the screen blinks).
    private(set) var shutters = 0
    /// The Camera Control's own controls are up, full-screen: the rest of the look steps back.
    private(set) var controlsUp = false
    /// The mode the Camera Control picked (by sliding on it).
    private(set) var pickedMode: Int?

    /// The longest video.
    static let longestVideo: TimeInterval = 60

    @ObservationIgnored let box = SessionBox()
    @ObservationIgnored private var rotation: AVCaptureDevice.RotationCoordinator?
    @ObservationIgnored private var previewAngle: NSKeyValueObservation?
    @ObservationIgnored private var finishedVideo: ((URL?) -> Void)?

    init(standIn: Bool = CameraEngine.noCamera) {
        self.standIn = standIn
    }

    /// No camera here: the Simulator.
    static var noCamera: Bool {
        #if targetEnvironment(simulator)
        true
        #else
        false
        #endif
    }

    /// Starts the camera: asks for it first when that's still to do (not on the lock screen: the
    /// app asks), and for the microphone, for videos' sound, in the app. `modes` are the names
    /// the Camera Control slides between.
    func start(modes: [String], mode: Int, askFirst: Bool) async {
        if standIn {
            hasFlash = true
            state = .ready
            return
        }
        var allowed = AVCaptureDevice.authorizationStatus(for: .video)
        if allowed == .notDetermined, askFirst {
            allowed = await AVCaptureDevice.requestAccess(for: .video) ? .authorized : .denied
        }
        guard allowed == .authorized else {
            state = .denied
            return
        }
        if askFirst, AVCaptureDevice.authorizationStatus(for: .audio) == .notDetermined {
            _ = await AVCaptureDevice.requestAccess(for: .audio)
        }
        let sound = AVCaptureDevice.authorizationStatus(for: .audio) == .authorized
        let picked: @Sendable (Int) -> Void = { [weak self] index in
            Task { @MainActor in self?.pickedMode = index }
        }
        let controls: @Sendable (Bool) -> Void = { [weak self] up in
            Task { @MainActor in self?.controlsUp = up }
        }
        do {
            let hasFlash = try await box.configure(front: front, sound: sound, modes: modes, mode: mode, picked: picked, controls: controls)
            self.hasFlash = hasFlash
            if let layer = box.previewLayer { follow(layer) }
            await box.run()
            state = .ready
        } catch {
            state = .failed(error.localizedDescription)
        }
    }

    func stop() {
        if recording { box.stopRecording() }
        Task { await box.halt() }
    }

    /// The preview, once it's on screen: it keeps level as the iPhone turns.
    func attach(_ layer: AVCaptureVideoPreviewLayer) {
        guard !standIn else { return }
        layer.session = box.session
        box.previewLayer = layer
        follow(layer)
    }

    private func follow(_ layer: AVCaptureVideoPreviewLayer) {
        guard let device = box.device else { return }
        let rotation = AVCaptureDevice.RotationCoordinator(device: device, previewLayer: layer)
        self.rotation = rotation
        layer.connection?.videoRotationAngle = rotation.videoRotationAngleForHorizonLevelPreview
        let preview = PreviewRef(layer)
        previewAngle = rotation.observe(\.videoRotationAngleForHorizonLevelPreview, options: .new) { _, change in
            guard let angle = change.newValue else { return }
            Task { @MainActor in preview.layer?.connection?.videoRotationAngle = angle }
        }
    }

    /// The Camera Control's mode follows the one on screen.
    func show(mode index: Int) {
        box.select(mode: index)
    }

    /// Takes a photo: a JPEG, or nil when it couldn't.
    func photo() async -> Data? {
        shutters += 1
        if standIn { return Self.madeUpPhoto() }
        let angle = rotation?.videoRotationAngleForHorizonLevelCapture ?? 90
        return await box.photo(flash: hasFlash ? flash : .off, angle: angle)
    }

    /// Starts a video; `done` gets it when it stops (you let go, or a minute's up), nil when it
    /// didn't record.
    func startVideo(_ done: @escaping (URL?) -> Void) {
        guard !standIn, !recording else { return }
        let angle = rotation?.videoRotationAngleForHorizonLevelCapture ?? 90
        finishedVideo = done
        recordingSince = .now
        box.startRecording(angle: angle, longest: Self.longestVideo) { [weak self] url in
            Task { @MainActor in
                guard let self else { return }
                self.recordingSince = nil
                let done = self.finishedVideo
                self.finishedVideo = nil
                done?(url)
            }
        }
    }

    func stopVideo() {
        guard recording else { return }
        box.stopRecording()
    }

    /// The other camera (front, rear).
    func flip() async {
        guard !standIn, !recording else { return }
        front.toggle()
        if let hasFlash = try? await box.switchCamera(front: front) { self.hasFlash = hasFlash }
        if let layer = box.previewLayer { follow(layer) }
    }

    /// What the stand-in takes: a made-up picture.
    static func madeUpPhoto() -> Data? {
        let size = CGSize(width: 600, height: 800)
        let image = UIGraphicsImageRenderer(size: size).image { context in
            UIColor(white: 0.2, alpha: 1).setFill()
            context.fill(CGRect(origin: .zero, size: size))
            UIColor(red: 0.95, green: 0.6, blue: 0.2, alpha: 1).setFill()
            context.cgContext.fillEllipse(in: CGRect(x: 180, y: 260, width: 240, height: 240))
        }
        return image.jpegData(compressionQuality: 0.8)
    }
}

/// The capture session and what it's wired to, worked on its own queue only.
final class SessionBox: NSObject, @unchecked Sendable, AVCaptureSessionControlsDelegate {
    let session = AVCaptureSession()
    private let photoOutput = AVCapturePhotoOutput()
    private let movieOutput = AVCaptureMovieFileOutput()
    private let queue = DispatchQueue(label: "pico.camera")
    private(set) var device: AVCaptureDevice?
    private var input: AVCaptureDeviceInput?
    private var modePicker: AVCaptureIndexPicker?
    private var zoom: AVCaptureSystemZoomSlider?
    /// What's being taken, kept until it's done.
    private var taking: [Int64: PhotoTaker] = [:]
    private var filming: MovieTaker?
    private var controlsMoved: (@Sendable (Bool) -> Void)?
    weak var previewLayer: AVCaptureVideoPreviewLayer?

    struct NoCamera: LocalizedError {
        var errorDescription: String? { String(localized: "There's no camera to use.") }
    }

    private func on<T: Sendable>(_ work: @escaping @Sendable () throws -> T) async throws -> T {
        try await withCheckedThrowingContinuation { done in
            queue.async { done.resume(with: Result { try work() }) }
        }
    }

    /// Sets the session up: the camera, the outputs, the microphone if allowed, and the Camera
    /// Control's zoom and modes. Whether this camera has a flash.
    func configure(
        front: Bool,
        sound: Bool,
        modes: [String],
        mode: Int,
        picked: @escaping @Sendable (Int) -> Void,
        controls: @escaping @Sendable (Bool) -> Void
    ) async throws -> Bool {
        try await on { [self] in
            session.beginConfiguration()
            defer { session.commitConfiguration() }
            session.sessionPreset = .high
            let hasFlash = try use(front: front)
            if sound, let mic = AVCaptureDevice.default(for: .audio), let input = try? AVCaptureDeviceInput(device: mic), session.canAddInput(input) {
                session.addInput(input)
            }
            if session.canAddOutput(photoOutput) { session.addOutput(photoOutput) }
            if session.canAddOutput(movieOutput) { session.addOutput(movieOutput) }
            photoOutput.maxPhotoQualityPrioritization = .balanced
            if let largest = device?.activeFormat.supportedMaxPhotoDimensions.last { photoOutput.maxPhotoDimensions = largest }
            if session.supportsControls, let device {
                controlsMoved = controls
                let zoom = AVCaptureSystemZoomSlider(device: device)
                if session.canAddControl(zoom) { session.addControl(zoom) }
                self.zoom = zoom
                if modes.count > 1 {
                    let picker = AVCaptureIndexPicker(String(localized: "Pico's modes"), symbolName: "sparkles", localizedIndexTitles: modes)
                    picker.selectedIndex = min(max(mode, 0), modes.count - 1)
                    picker.setActionQueue(.main) { index in picked(index) }
                    if session.canAddControl(picker) { session.addControl(picker) }
                    modePicker = picker
                }
                session.setControlsDelegate(self, queue: queue)
            }
            return hasFlash
        }
    }

    /// The camera on the front or back, in place of the one before. Whether it has a flash.
    private func use(front: Bool) throws -> Bool {
        let position: AVCaptureDevice.Position = front ? .front : .back
        let kinds: [AVCaptureDevice.DeviceType] = front
            ? [.builtInTrueDepthCamera, .builtInWideAngleCamera]
            : [.builtInTripleCamera, .builtInDualWideCamera, .builtInDualCamera, .builtInWideAngleCamera]
        guard let device = AVCaptureDevice.DiscoverySession(deviceTypes: kinds, mediaType: .video, position: position).devices.first
            ?? AVCaptureDevice.default(for: .video)
        else { throw NoCamera() }
        let input = try AVCaptureDeviceInput(device: device)
        if let old = self.input { session.removeInput(old) }
        guard session.canAddInput(input) else {
            if let old = self.input { session.addInput(old) }
            throw NoCamera()
        }
        session.addInput(input)
        self.input = input
        self.device = device
        return device.hasFlash
    }

    func switchCamera(front: Bool) async throws -> Bool {
        try await on { [self] in
            session.beginConfiguration()
            defer { session.commitConfiguration() }
            let hasFlash = try use(front: front)
            if let zoom { session.removeControl(zoom) }
            if let device, session.supportsControls {
                let zoom = AVCaptureSystemZoomSlider(device: device)
                if session.canAddControl(zoom) { session.addControl(zoom) }
                self.zoom = zoom
            }
            return hasFlash
        }
    }

    func run() async {
        _ = try? await on { [self] in session.startRunning() }
    }

    func halt() async {
        _ = try? await on { [self] in session.stopRunning() }
    }

    func select(mode index: Int) {
        queue.async { [self] in
            guard let picker = modePicker, index >= 0, index < picker.numberOfIndexes else { return }
            picker.selectedIndex = index
        }
    }

    func photo(flash: AVCaptureDevice.FlashMode, angle: CGFloat) async -> Data? {
        await withCheckedContinuation { done in
            queue.async { [self] in
                let settings = AVCapturePhotoSettings(format: [AVVideoCodecKey: AVVideoCodecType.jpeg])
                if photoOutput.supportedFlashModes.contains(flash) { settings.flashMode = flash }
                settings.maxPhotoDimensions = photoOutput.maxPhotoDimensions
                settings.photoQualityPrioritization = .balanced
                if let connection = photoOutput.connection(with: .video), connection.isVideoRotationAngleSupported(angle) {
                    connection.videoRotationAngle = angle
                }
                let id = settings.uniqueID
                let taker = PhotoTaker { [weak self] data in
                    if let self { self.queue.async { self.taking[id] = nil } }
                    done.resume(returning: data)
                }
                taking[id] = taker
                photoOutput.capturePhoto(with: settings, delegate: taker)
            }
        }
    }

    func startRecording(angle: CGFloat, longest: TimeInterval, done: @escaping @Sendable (URL?) -> Void) {
        queue.async { [self] in
            guard !movieOutput.isRecording else { return }
            if let connection = movieOutput.connection(with: .video), connection.isVideoRotationAngleSupported(angle) {
                connection.videoRotationAngle = angle
            }
            movieOutput.maxRecordedDuration = CMTime(seconds: longest, preferredTimescale: 600)
            let file = FileManager.default.temporaryDirectory.appending(path: "pico-video-\(UUID().uuidString).mov")
            let taker = MovieTaker { [weak self] url in
                if let self { self.queue.async { self.filming = nil } }
                done(url)
            }
            filming = taker
            movieOutput.startRecording(to: file, recordingDelegate: taker)
        }
    }

    func stopRecording() {
        queue.async { [self] in
            if movieOutput.isRecording { movieOutput.stopRecording() }
        }
    }

    // MARK: The Camera Control's controls

    func sessionControlsDidBecomeActive(_ session: AVCaptureSession) {}

    func sessionControlsWillEnterFullscreenAppearance(_ session: AVCaptureSession) {
        controlsMoved?(true)
    }

    func sessionControlsWillExitFullscreenAppearance(_ session: AVCaptureSession) {
        controlsMoved?(false)
    }

    func sessionControlsDidBecomeInactive(_ session: AVCaptureSession) {
        controlsMoved?(false)
    }
}

/// The preview, for what follows the iPhone turning (it's only touched on the main actor).
private final class PreviewRef: @unchecked Sendable {
    weak var layer: AVCaptureVideoPreviewLayer?

    init(_ layer: AVCaptureVideoPreviewLayer) {
        self.layer = layer
    }
}

/// One photo, handed back as a JPEG.
private final class PhotoTaker: NSObject, AVCapturePhotoCaptureDelegate, @unchecked Sendable {
    private var done: ((Data?) -> Void)?

    init(_ done: @escaping (Data?) -> Void) {
        self.done = done
    }

    func photoOutput(_ output: AVCapturePhotoOutput, didFinishProcessingPhoto photo: AVCapturePhoto, error: (any Error)?) {
        done?(error == nil ? photo.fileDataRepresentation() : nil)
        done = nil
    }

    func photoOutput(_ output: AVCapturePhotoOutput, didFinishCaptureFor resolvedSettings: AVCaptureResolvedPhotoSettings, error: (any Error)?) {
        done?(nil)
        done = nil
    }
}

/// One video, handed back when it stops: where it is, or nil if it didn't record.
private final class MovieTaker: NSObject, AVCaptureFileOutputRecordingDelegate, @unchecked Sendable {
    private let done: (URL?) -> Void

    init(_ done: @escaping (URL?) -> Void) {
        self.done = done
    }

    func fileOutput(_ output: AVCaptureFileOutput, didFinishRecordingTo url: URL, from connections: [AVCaptureConnection], error: (any Error)?) {
        // Stopped at a minute, or the iPhone was busy: what was recorded is still there.
        let kept = error == nil || ((error as NSError?)?.userInfo[AVErrorRecordingSuccessfullyFinishedKey] as? Bool ?? false)
        done(kept ? url : nil)
    }
}
