import PasteportAdapters
import PasteportCore
import SwiftUI
import UniformTypeIdentifiers

/// The only screen: enter the computer's address, try it, and send the clipboard.
struct SendingScreen: View {
    @State private var address = Settings.computerAddress
    @State private var result = ""
    @State private var isSending = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("100.x.y.z or computer-name", text: $address)
                        .keyboardType(.URL)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                        .submitLabel(.done)
                    Button("Save and send a test") { deliver { "Hello from pasteport" } }
                } header: {
                    Text("Your computer")
                } footer: {
                    Text("Its Tailscale name or address. pasteport must be running there.")
                }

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

                if !result.isEmpty {
                    Section { Text(result) }
                }
            }
            .disabled(isSending)
            .navigationTitle("Pasteport")
        }
    }

    private func deliver(_ content: @escaping @MainActor () async -> String) {
        Settings.computerAddress = address
        isSending = true
        result = "Sending…"
        Task {
            result = await send(content(), to: Settings.computer, over: TailnetOverHTTP()).message
            isSending = false
            AccessibilityNotification.Announcement(result).post()
        }
    }
}
