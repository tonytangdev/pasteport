import PasteportCore
import SwiftUI
import UniformTypeIdentifiers

/// Sends the clipboard to the paired computer, and tries it.
struct SendingScreen: View {
    let computer: PairedComputer
    let replace: () -> Void

    @State private var result = ""
    @State private var isSending = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    // The system's own button: tapping it is the permission to
                    // read the clipboard, so iOS does not ask each time.
                    PasteButton(supportedContentTypes: [.url, .plainText]) { items in
                        deliver { await whatToSend(from: items) }
                    }
                    .controlSize(.large)
                    .buttonBorderShape(.capsule)
                    .frame(maxWidth: .infinity)
                } header: {
                    Text("Send the clipboard")
                } footer: {
                    Text("Or share a link or text from any app and pick Pasteport.")
                }

                Section {
                    LabeledContent("Paired with", value: computer.name)
                    Button("Send a test") { deliver { "Hello from pasteport" } }
                    Button("Pair with another computer", action: replace)
                } header: {
                    Text("Your computer")
                }

                if !result.isEmpty {
                    Section { Text(result) }
                }
            }
            .disabled(isSending)
            .navigationTitle("Pasteport")
        }
    }

    private func deliver(_ content: @escaping @MainActor () async -> String) {
        isSending = true
        result = "Sending…"
        Task {
            result = await sendToComputer(content()).message
            isSending = false
            AccessibilityNotification.Announcement(result).post()
        }
    }
}
