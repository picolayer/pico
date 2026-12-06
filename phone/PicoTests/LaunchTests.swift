// Opening Pico from outside it (the Action button, Camera Control, the controls, Siri) and the
// photos you show it.

import Foundation
import Testing
import UIKit
@testable import Pico

@MainActor
@Suite(.serialized)
struct LaunchTests {
    init() {
        Launches.reset()
    }

    @Test func aLaunchBeforeTheAppListensWaitsForIt() {
        Launches.ask(.camera)
        #expect(Launches.waiting == .camera)
        var got: [Launch] = []
        Launches.listen { got.append($0) }
        #expect(got == [.camera])
        #expect(Launches.waiting == nil)
        Launches.ask(.prompt)
        #expect(got == [.camera, .prompt])
    }

    @Test func eachIntentOpensWhereItSays() async throws {
        var got: [Launch] = []
        Launches.listen { got.append($0) }
        _ = try await AskIntent().perform()
        _ = try await CaptureIntent().perform()
        _ = try await PhotoIntent().perform()
        #expect(got == [.prompt, .camera, .camera])
    }

    @Test func theModelGoesWhereALaunchSays() {
        let model = AppModel.preview()
        Launches.listen { model.open($0) }
        Launches.ask(.camera)
        #expect(model.launch == .camera)
    }

    @Test(arguments: [("ask", Launch.prompt), ("camera", Launch.camera)])
    func picoLinksOpenTheirPlace(host: String, launch: Launch) {
        #expect(Launch(link: host) == launch)
    }

    @Test func otherLinksDont() {
        #expect(Launch(link: "link") == nil)
        #expect(Launch(link: "") == nil)
    }
}

@MainActor
struct PhotoTests {
    private func image(width: CGFloat, height: CGFloat, orientation: UIImage.Orientation = .up) throws -> UIImage {
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        let drawn = UIGraphicsImageRenderer(size: CGSize(width: width, height: height), format: format).image { context in
            UIColor.red.setFill()
            context.fill(CGRect(x: 0, y: 0, width: width, height: height))
        }
        let cg = try #require(drawn.cgImage)
        return UIImage(cgImage: cg, scale: 1, orientation: orientation)
    }

    /// The photo as Pico gets it.
    private func sent(_ image: UIImage) throws -> UIImage {
        let jpeg = try #require(image.photoJPEG())
        return try #require(UIImage(data: jpeg))
    }

    @Test func aBigPhotoIsMadeSmallerToSend() throws {
        #expect(try sent(image(width: 4032, height: 3024)).size == CGSize(width: 2048, height: 1536))
    }

    @Test func aSmallOneKeepsItsSize() throws {
        #expect(try sent(image(width: 800, height: 600)).size == CGSize(width: 800, height: 600))
    }

    @Test func aPhotoTakenSidewaysIsSentUpright() throws {
        // The camera's sensor is landscape; a portrait photo is a landscape one marked "turn it".
        let upright = try sent(image(width: 4032, height: 3024, orientation: .right))
        #expect(upright.imageOrientation == .up)
        #expect(upright.size == CGSize(width: 1536, height: 2048))
    }

    @Test func photosTakenWhileLockedArePickedUpOldestFirst() throws {
        let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let first = try #require(image(width: 300, height: 200).photoJPEG())
        let second = try #require(image(width: 200, height: 300).photoJPEG())
        try first.write(to: folder.appending(path: "photo-b.jpg"))
        try FileManager.default.setAttributes([.creationDate: Date(timeIntervalSinceNow: -60)], ofItemAtPath: folder.appending(path: "photo-b.jpg").path)
        try second.write(to: folder.appending(path: "photo-a.jpg"))
        try Data("not a photo".utf8).write(to: folder.appending(path: "notes.txt"))

        let photos = LockedPhotos.read(folder)
        #expect(photos.map(\.preview.size) == [CGSize(width: 300, height: 200), CGSize(width: 200, height: 300)])
        // Kept as the extension made them.
        #expect(photos.first?.jpeg == first)
    }

    @Test func photosFromTheLockScreenWaitOverThePrompt() throws {
        let model = AppModel.preview()
        let photo = try #require(Photo(image: image(width: 40, height: 30)))
        model.took([photo])
        #expect(model.photos == [photo])
        #expect(model.launch == .prompt)
    }

    @Test func aPhotoCanGoWithoutWords() async throws {
        let model = AppModel.preview()
        let photo = try #require(Photo(image: image(width: 40, height: 30)))
        await model.say("  ", photos: [photo])
        let request = try #require(model.requests.last)
        #expect(request.photos == [photo])
        #expect(request.title == "Photo")
    }

    @Test func nothingAtAllIsNotSent() async {
        let model = AppModel.preview()
        let before = model.requests.count
        await model.say("  ")
        #expect(model.requests.count == before)
    }
}

@MainActor
struct UnlinkedLaunchTests {
    @Test func notLinkedYetTheLinkScreenStays() {
        let model = AppModel.preview(linked: false)
        model.open(.camera)
        #expect(model.launch == nil)
    }
}
