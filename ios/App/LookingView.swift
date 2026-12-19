import PhonePasteAdapters
import PhonePasteCore
import SwiftUI

/// Shows the computers in sight and, while there are none, how to set one up.
struct LookingView: View {
    private static let download = "tonytang.dev/phonepaste"

    let computers: [String]
    let problem: String?
    /// Nil until the person asks to type.
    @Binding var typed: String?
    let cancel: (() -> Void)?
    let pair: (@escaping @MainActor () async -> Place?) -> Void

    private var isTyping: Bool { typed != nil }
    private var address: String { typed ?? "" }

    var body: some View {
        Plug(fit: .apart, computerLook: computers.isEmpty ? .missing : .there) {
            if computers.isEmpty {
                Text(isTyping ? "Still looking…" : "Looking for your computer…").font(.title.bold())
                if !isTyping {
                    Text("On your Mac, get PhonePaste from")
                    // Large text wraps after the slash, and shrinks rather than get a hyphen
                    // that somebody would type.
                    Text(Self.download.replacing("/", with: "/\u{200B}"))
                        .font(.title3.bold()).lineLimit(2).minimumScaleFactor(0.5)
                }
            } else {
                found
            }
        } device: {
            if let problem { Text(problem).font(.title3.weight(.semibold)) }
            if isTyping { type } else { explain }
            Spacer(minLength: 0)
            HStack {
                if isTyping {
                    Button("Back") { typed = nil }
                } else {
                    Button("It’s not showing up") { typed = "" }
                }
                Spacer()
                if let cancel { Button("Cancel", action: cancel) }
            }
            .buttonStyle(.quiet)
        }
    }

    @ViewBuilder private var found: some View {
        Text("Found").opacity(0.8)
        ForEach(computers, id: \.self) { name in
            VStack(alignment: .leading, spacing: 12) {
                Text(name).font(.title.bold())
                Button("Pair") { pair { .named(name) } }
                    .buttonStyle(.block)
                    .frame(maxWidth: 160)
                    .accessibilityLabel("Pair with \(name)")
            }
            .padding(.bottom, 8)
        }
    }

    @ViewBuilder private var explain: some View {
        if computers.isEmpty {
            Text("1. Get PhonePaste on your Mac").font(.title3.weight(.semibold))
            if let link = URL(string: "https://\(Self.download)/") {
                ShareLink("Send the link to my Mac", item: link).labelStyle(.titleOnly).buttonStyle(.block)
            }
            Text("2. Open it there").font(.title3.weight(.semibold))
            Text("Its window looks for this device. If there is no window, choose **Add a device…** in its menu.")
            Text("Both must be on the same Wi-Fi. If iOS asks, allow PhonePaste to find devices on it.")
        } else {
            if problem == nil {
                Text(computers.count == 1 ? "Is this your computer?" : "Which one is yours?").font(.title3)
            }
            Text("Next, you compare a code on both screens.")
        }
    }

    @ViewBuilder private var type: some View {
        Text("Not showing up?").font(.title2.bold())
        Text(
            "Keep the PhonePaste window open on your computer, and both devices on the same Wi-Fi. Some networks still hide them from each other. With Tailscale on both, type the computer’s Tailscale name or address instead."
        )
        TextField(
            "Tailscale name or address",
            text: Binding {
                address
            } set: {
                typed = $0
            },
            prompt: Text("Tailscale name or address").foregroundStyle(Color.onField.opacity(0.65))
        )
        .textInputAutocapitalization(.never)
        .autocorrectionDisabled()
        .keyboardType(.URL)
        .submitLabel(.go)
        .onSubmit(pairWithTyped)
        .foregroundStyle(Color.onField)
        .padding(.horizontal, 18)
        .frame(minHeight: 54)
        .background(.white, in: .rect(cornerRadius: 16, style: .continuous))
        Button("Connect", action: pairWithTyped)
            .buttonStyle(.block)
            .disabled(address.isEmpty)
            .opacity(address.isEmpty ? 0.7 : 1)
    }

    private func pairWithTyped() {
        guard !address.isEmpty else { return }
        pair { [address] in await tailnetPlace(typed: address, lookUp: addresses(of:)) }
    }
}
