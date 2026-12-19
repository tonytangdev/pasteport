import PhonePasteAdapters
import PhonePasteCore
import SwiftUI

/// Finds a computer and pairs with it.
struct PairingScreen: View {
    /// Nil when there is no computer to go back to.
    let cancel: (() -> Void)?
    let paired: (PairedComputer) -> Void

    private enum Stage {
        case looking
        case connecting
        case comparing(Comparison)
        case waiting(Comparison)
    }

    @State private var stage = Stage.looking
    @State private var computers: [String] = []
    @State private var problem: String?
    /// Kept here, so that a typed address can be corrected when it did not work.
    @State private var typed: String?
    @Environment(\.scenePhase) private var scenePhase

    var body: some View {
        Group {
            switch stage {
            case .looking:
                LookingView(computers: computers, problem: problem, typed: $typed, cancel: cancel, pair: pairWith)
            case .connecting:
                Plug(fit: .apart) {
                    Text("Connecting…").font(.title.bold())
                } device: {
                    Text("Next, you compare a code on both screens.").font(.title3)
                }
            case .comparing(let comparison):
                compare(comparison)
            case .waiting(let comparison):
                Plug(fit: .halfway) {
                    Text("Waiting for").opacity(0.8)
                    Text(comparison.computerName).font(.title.bold())
                } device: {
                    Text("Now confirm on your computer").font(.title.bold())
                    Text("It shows a code and asks whether it is the same.").font(.title3)
                }
            }
        }
        // Looking does not survive a locked phone, which it may well be while
        // its person sets the computer up.
        .task(id: scenePhase == .background) {
            guard scenePhase != .background else { return }
            for await names in computersAddingADevice() { computers = names }
        }
    }

    private func compare(_ comparison: Comparison) -> some View {
        Plug(fit: .apart, code: comparison.code) {
            Text(comparison.computerName).font(.title.bold())
        } device: {
            Text("Does \(comparison.computerName) show the same code?").font(.title3.weight(.semibold))
            Spacer(minLength: 0)
            // Alike on purpose: neither may be the one to tap without looking.
            Button("Same code") { confirmSame(comparison) }.buttonStyle(.block)
            Button("Different") { follow(differentCodes) }.buttonStyle(.block)
        }
    }

    private func pairWith(_ find: @escaping @MainActor () async -> Place?) {
        take(.connecting) { neighbourhood in
            guard let place = await find() else {
                return .failed("That is not a Tailscale name or address. Is Tailscale on?")
            }
            return await pair(withComputerAt: place, as: UIDevice.current.name, over: neighbourhood)
        }
    }

    private func confirmSame(_ comparison: Comparison) {
        take(.waiting(comparison)) { neighbourhood in
            await confirm(comparison, over: neighbourhood)
        }
    }

    private func take(
        _ next: Stage,
        _ step: @escaping @MainActor (NeighbourhoodOverTLS<Settings.LastAddress>) async -> PairingStep
    ) {
        guard let neighbourhood = Settings.neighbourhood else {
            return follow(.failed("Could not reach the keychain of this device"))
        }
        problem = nil
        stage = next
        Task { follow(await step(neighbourhood)) }
    }

    private func follow(_ step: PairingStep) {
        switch step {
        case .compare(let comparison): stage = .comparing(comparison)
        case .paired(let computer): paired(computer)
        case .failed(let reason):
            problem = reason
            stage = .looking
            AccessibilityNotification.Announcement(reason).post()
        }
    }
}
