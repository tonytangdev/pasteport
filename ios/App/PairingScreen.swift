import PasteportAdapters
import PasteportCore
import SwiftUI

/// Finds a computer and pairs with it.
struct PairingScreen: View {
    /// Nil when there is no computer to go back to.
    let cancel: (() -> Void)?
    let paired: (PairedComputer) -> Void

    @State private var computers: [String] = []
    @State private var comparison: Comparison?
    @State private var problem: String?
    @State private var typed = ""
    @State private var waitingFor: LocalizedStringKey?

    var body: some View {
        NavigationStack {
            Form {
                if let waitingFor {
                    Section { ProgressView(waitingFor) }
                } else if let comparison {
                    compare(comparison)
                } else {
                    choose
                }
            }
            .navigationTitle("Pasteport")
            .toolbar {
                if let cancel, waitingFor == nil { Button("Cancel", action: cancel) }
            }
        }
        .task {
            for await names in computersAddingADevice() { computers = names }
        }
    }

    @ViewBuilder private var choose: some View {
        if let problem {
            Section { Text(problem) }
        }
        Section {
            ForEach(computers, id: \.self) { name in
                Button(name) { pairWith { .named(name) } }
            }
            if computers.isEmpty { ProgressView("Looking for your computer…") }
        } header: {
            Text("Your computer")
        } footer: {
            Text(
                "On your computer, choose “Add a device…” in pasteport’s menu. Both must be on the same Wi-Fi. If iOS asks, allow pasteport to find devices on it."
            )
        }
        Section {
            TextField("Tailscale name or address", text: $typed)
                .textInputAutocapitalization(.never)
                .autocorrectionDisabled()
                .keyboardType(.URL)
                .onSubmit(pairWithTyped)
            Button("Connect", action: pairWithTyped).disabled(typed.isEmpty)
        } header: {
            Text("Not there?")
        } footer: {
            Text(
                "Some networks hide devices from each other. With Tailscale on both, type the computer’s Tailscale name or address instead."
            )
        }
    }

    private func compare(_ comparison: Comparison) -> some View {
        Section {
            Text(comparison.code.prefix(3) + " " + comparison.code.suffix(3))
                .font(.system(size: 48, weight: .semibold, design: .monospaced))
                .frame(maxWidth: .infinity)
                .accessibilityLabel(comparison.code.map(String.init).joined(separator: " "))
            Button("Same code") { confirmSame(comparison) }
            Button("Cancel", role: .cancel) { self.comparison = nil }
        } header: {
            Text("Does \(comparison.computerName) show the same code?")
        }
    }

    private func pairWithTyped() {
        pairWith { [typed] in await tailnetPlace(typed: typed, lookUp: addresses(of:)) }
    }

    private func pairWith(_ find: @escaping @MainActor () async -> Place?) {
        follow(waitingFor: "Connecting…") { neighbourhood in
            guard let place = await find() else {
                return .failed("That is not a Tailscale name or address. Is Tailscale on?")
            }
            return await pair(withComputerAt: place, as: UIDevice.current.name, over: neighbourhood)
        }
    }

    private func confirmSame(_ comparison: Comparison) {
        follow(waitingFor: "Now confirm on your computer…") { neighbourhood in
            await confirm(comparison, over: neighbourhood)
        }
    }

    private func follow(
        waitingFor what: LocalizedStringKey,
        _ step: @escaping @MainActor (NeighbourhoodOverTLS<Settings.LastAddress>) async -> PairingStep
    ) {
        guard let neighbourhood = Settings.neighbourhood else {
            problem = "Could not reach the keychain of this device"
            return
        }
        problem = nil
        waitingFor = what
        Task {
            let outcome = await step(neighbourhood)
            waitingFor = nil
            comparison = nil
            switch outcome {
            case .compare(let next): comparison = next
            case .paired(let computer): paired(computer)
            case .failed(let reason): problem = reason
            }
        }
    }
}
