// The prompt: where you tell Pico what to do or ask it something. It floats at the bottom, in
// reach of your thumb; the send button shows once there's something to send, and Return sends
// too (as Enter does on the Mac). The screen it's on owns its focus, so a tap elsewhere can put
// the keyboard away.

import SwiftUI

struct Composer: View {
    @Binding var text: String
    let placeholder: String
    /// Whether you're typing in it. Put it in `safeAreaInset`, not `safeAreaBar`: a field in a
    /// bar never hears that it should let go of the keyboard.
    var focus: FocusState<Bool>.Binding
    var busy = false
    /// Something's attached (a photo): it can go without words.
    var attached = false
    var sendLabel: LocalizedStringKey = "Send"
    let send: () -> Void

    private var ready: Bool {
        !busy && (attached || !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
    }

    var body: some View {
        HStack(alignment: .bottom, spacing: 6) {
            TextField(placeholder, text: $text, axis: .vertical)
                .lineLimit(1...6)
                .focused(focus)
                .submitLabel(.send)
                .onSubmit(submit)
                .tint(Color.accentMark)
                // Return sends. A field that grows puts in a new line instead (wherever the caret
                // is): take it back out and send. Only one typed, not one pasted with the rest.
                .onChange(of: text) { old, new in
                    guard new.count == old.count + 1 else { return }
                    let at = zip(old, new).enumerated().first { $0.element.0 != $0.element.1 }?.offset ?? old.count
                    let i = new.index(new.startIndex, offsetBy: at)
                    guard new[i] == "\n" else { return }
                    var kept = new
                    kept.remove(at: i)
                    text = kept
                    submit()
                }
                .padding(.leading, 18)
                .padding(.vertical, 13)
                .accessibilityIdentifier("prompt")
            if ready || busy {
                Button(action: submit) {
                    Group {
                        if busy {
                            ProgressView().tint(.canvas)
                        } else {
                            Image(systemName: "arrow.up")
                                .font(.body.weight(.bold))
                        }
                    }
                    .foregroundStyle(.canvas)
                    .frame(width: 34, height: 34)
                    .background(.ink, in: .circle)
                }
                .buttonStyle(.plain)
                .disabled(!ready)
                .padding(.trailing, 7)
                .padding(.bottom, 7)
                .accessibilityLabel(Text(sendLabel))
                .accessibilityIdentifier("prompt-send")
                .transition(.opacity.combined(with: .scale(scale: 0.6)))
            }
        }
        .frame(minHeight: 48)
        // Plain glass: interactive glass takes the send button's tap as one on the field, and
        // the keyboard came straight back.
        .glassEffect(.regular, in: .rect(cornerRadius: 24))
        .animation(.snappy(duration: 0.2), value: ready || busy)
    }

    private func submit() {
        guard ready else { return }
        // Down goes the keyboard, so what happens next is in sight.
        focus.wrappedValue = false
        send()
    }
}

/// What the prompt says when it's empty: something friendly for the time of day (never Pico's
/// name: you know who you're talking to).
enum Placeholder {
    static func now(_ date: Date = .now, calendar: Calendar = .current) -> String {
        switch calendar.component(.hour, from: date) {
        case 5..<12: String(localized: "What's first today?")
        case 12..<17: String(localized: "What should happen next?")
        case 17..<22: String(localized: "Anything to wrap up?")
        default: String(localized: "What's on your mind?")
        }
    }
}

#Preview {
    @Previewable @State var text = ""
    @Previewable @FocusState var focused: Bool
    VStack {
        Spacer()
        Composer(text: $text, placeholder: Placeholder.now(), focus: $focused) {}
            .padding()
    }
    .background(.canvas)
}
