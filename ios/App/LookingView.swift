import PhonePasteAdapters
import PhonePasteCore
import SwiftUI

/// Shows the computers in sight, and offers to type an address when there are none.
struct LookingView: View {
    private static let timeBeforeOfferingToTypeSeconds = 15

    let computers: [String]
    let problem: String?
    /// Nil until typing is offered.
    @Binding var typed: String?
    let cancel: (() -> Void)?
    let pair: (@escaping @MainActor () async -> Place?) -> Void

    private var isTyping: Bool { typed != nil }
    private var address: String { typed ?? "" }

    var body: some View {
        Plug(fit: .apart, computerLook: computers.isEmpty ? .missing : .there) {
            if computers.isEmpty {
                Text(isTyping ? "Still looking…" : "Looking for your computer…").font(.title.bold())
            } else {
                found
            }
        } device: {
            if let problem { Text(problem).font(.title3.weight(.semibold)) }
            if isTyping { type } else { explain }
            Spacer(minLength: 0)
            HStack {
                if !isTyping { Button("It’s not showing up") { typed = "" } }
                Spacer()
                if let cancel { Button("Cancel", action: cancel) }
            }
            .buttonStyle(.quiet)
        }
        .task {
            try? await Task.sleep(for: .seconds(Self.timeBeforeOfferingToTypeSeconds))
            if computers.isEmpty, !isTyping { typed = "" }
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
            Text("On your computer, open the PhonePaste menu and choose **Add a device…**").font(.title3)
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
            "On your computer, choose **Add a device…** in the PhonePaste menu. Some networks still hide devices from each other. With Tailscale on both, type the computer’s Tailscale name or address instead."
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
