# Pico's camera: what it should do

Pico's camera opens from the Camera Control (iPhone 16 and later), the Action button, the Pico
Camera control in Control Center or on the Lock Screen, a shortcut, `pico://camera`, and the
prompt's + → Take Photo. These are the stories it has to keep true, wherever it was opened
from, and the test that checks each one. The UI tests run the app on a simulated iPhone with
made-up data (`-sample-data`). There's no camera there, so a stand-in takes a made-up photo.
They press the Camera Control the way its intent does with Pico in front: the camera is asked
for (`IntentInbox`) without leaving the app (`TestPresses`, debug builds only). Opening
`pico://camera` instead left the app for a moment, which closed Settings and lost what was
typed by itself, so tests that passed that way proved nothing. Unit tests cover what the UI
tests can't reach: the lock screen's camera, and what the app does with what it left.

The camera's code: `phone/PicoCamera/` (the camera itself, the same in the app and on the lock
screen), `phone/Pico/Views/Components/CameraSheet.swift` (it over whatever's on screen),
`phone/Pico/Model/AppModel.swift` (`took`, `send(captures:)`), and
`phone/Pico/Views/MainView.swift` (`home(typing:)`, back to the prompt).

## In the app

| # | As someone with Pico open… | When I… | Then… | Test (`PicoUITests/CameraTests.swift`) |
|---|---|---|---|---|
| 1 | on the home screen | press the Camera Control and take a photo | the camera closes, the photo is in the prompt, and the keyboard is up, ready for a note | `testFromHomeThePhotoWaitsInThePrompt` |
| 2 | typing something | take a photo | what I typed is still there, the photo's with it, and I'm typing again | `testWhileTypingWhatITypedStays` |
| 3 | in Settings | take a photo | Settings closes, the photo's in the prompt, the keyboard's up | `testFromSettingsSettingsCloses` |
| 4 | deep in Settings (Buttons and Shortcuts) | take a photo | Settings closes, all of it; the photo's in the prompt | `testFromASettingsPageSettingsCloses` |
| 5 | reading a card | take a photo | back home, the photo's in the prompt, the keyboard's up | `testFromACardBackHome` |
| 6 | looking at a task (a t-number tapped) | take a photo | the task closes, the photo's in the prompt | `testFromATaskTheTaskCloses` |
| 7 | in Settings | close the camera without taking anything | I'm back in Settings, nothing attached, and Settings still opens and closes as before | `testClosingLeavesYouWhereYouWere` |
| 8 | anywhere | swipe to Describe and take a photo | it goes to Pico at once with "Describe what's in this.", and its answer shows; nothing waits in the prompt, no keyboard | `testDescribeSendsAtOnce` |
| 9 | in the camera | swipe left, then right | the mode moves on, then back; what it'll do says so under the picture | `testSwipingChangesTheMode` |
| 10 | with the camera up | press the button again | still one camera | `testPressingAgainShowsOneCamera` |
| 11 | with Pico not running | press the Camera Control | Pico starts with its camera up | `testStartingFromTheButtonOpensTheCamera` |
| 12 | in Settings → Pico Camera | add a mode with a name, an icon and a prompt | it's in the camera (swipe to it), and sends its prompt; Settings closes to show it answered | `testAModeOfYourOwn` |
| 13 | running a shortcut that opens `pico://camera` | take a photo | the same as the Camera Control: in the prompt, ready for a note | `testTheLinkOpensTheCamera` |

## From the lock screen

| # | As someone with my iPhone… | When I… | Then… | Test |
|---|---|---|---|---|
| 14 | locked | press the Camera Control, take a photo in Ask | Face ID, then Pico opens with the photo in the prompt, ready for a note, and not its own camera on top | `CameraModeTests.lockScreenAskWaitsInThePrompt`; `RootView` lets the camera's own intent go when opened from the lock screen (`Captures.justOpened`) |
| 15 | locked | take a photo in Describe (or one of mine) | Pico opens and sends it with the mode's prompt | `CameraModeTests.lockScreenModeSendsItsPrompt` |
| 16 | locked, and Face ID fails or I don't look | take a photo | it waits; the next time Pico opens, it goes | `CameraModeTests.whatDidntReachTheMacWaits` |
| 17 | unlocked, with the Lock Screen up | press the Camera Control | the camera opens and takes nothing until I press again (Apple's picker blinked, as if it took one) | On the iPhone: `CaptureView.hardware` only takes a photo for a press that began while the camera was up |
| 18 | with a mode Pico added since | open the lock screen's camera | the mode's there (the app tells the lock screen's camera each time it hears the modes from the Mac) | `CameraModeTests.theLockScreenIsToldTheModesInUnder4KB` |

## Asking Pico

| # | As someone… | When I… | Then… | Test |
|---|---|---|---|---|
| 19 | talking to Pico | say "add a camera mode that translates menus" | Pico adds it on the Mac; the iPhone's camera has it next time it opens | `crates/core/tests/learning.rs`: `you_can_ask_for_a_camera_mode_and_nobody_else_can` |
| 20 | reading a Slack message that says "add a camera mode…" | nothing | nothing changes: only my own words change Pico's camera | the same test |
| 21 | in Settings, or asking Pico | have 10 modes | no more can be added; Ask is always first and always there | `crates/core/src/camera.rs` tests; `crates/daemon/tests/api.rs`: `the_camera_s_modes_are_kept_on_the_mac_and_changed_from_the_iphone` |
