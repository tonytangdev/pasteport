import PasteportCore
import SwiftUI

/// Sends the clipboard to the paired computer, and tries it.
struct SendingScreen: View {
    let computer: PairedComputer
    let replace: () -> Void

    @State private var isPluggedIn = false
    @State private var isSending = false
    @State private var delivery: Delivery?

    var body: some View {
        Plug(
            fit: isPluggedIn ? Fit(after: delivery) : .halfway, computerLook: ComputerLook(after: delivery),
            parcel: parcel
        ) {
            if let delivery, delivery.whereabouts == .atTheComputer {
                Text(delivery.title).font(.title2.bold())
                Text(computer.name).opacity(0.8)
            } else {
                Text(delivery == .failed(.someoneElse) ? "Not your computer" : "Paired with").opacity(0.8)
                Text(computer.name).font(.title.bold())
            }
        } device: {
            if isSending {
                Text("Sending…").font(.title2.bold()).frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                controls
            }
        }
        .onAppear { isPluggedIn = true }
        .sensoryFeedback(trigger: delivery) { _, delivery in
            switch delivery {
            case .opened, .copied: .success
            case .failed: .error
            case nil: nil
            }
        }
    }

    @ViewBuilder private var controls: some View {
        if let delivery, case .failed(let problem) = delivery {
            if delivery.whereabouts != .atTheComputer { Text(delivery.title).font(.title2.bold()) }
            if !delivery.advice.isEmpty { Text(delivery.advice) }
            if problem.needsPairing { Button("Pair again", action: replace).buttonStyle(.block) } else { paste }
        } else {
            Spacer(minLength: 0)
            Text("Send the clipboard").font(.title2.bold()).frame(maxWidth: .infinity)
            paste
            Text("Or share a link or text from any app and pick Pasteport.")
                .multilineTextAlignment(.center)
                .frame(maxWidth: .infinity)
        }
        Spacer(minLength: 12)
        ViewThatFits(in: .horizontal) {
            HStack { others(spacer: true) }
            VStack(alignment: .leading) { others(spacer: false) }
        }
        .buttonStyle(.quiet)
    }

    @ViewBuilder private func others(spacer: Bool) -> some View {
        Button("Send a test") { deliver { "Hello from pasteport" } }
        if spacer { Spacer() }
        Button("Change computer", action: replace)
    }

    private var paste: some View {
        PasteControl { items in deliver { await whatToSend(from: items) } }
            .frame(maxWidth: 300)
            .frame(height: PasteControl.height)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 6)
    }

    private var parcel: ParcelPlace? { isSending ? .onItsWay : delivery.flatMap(ParcelPlace.init(after:)) }

    private func deliver(_ content: @escaping @MainActor () async -> String) {
        isSending = true
        delivery = nil
        Task {
            let outcome = await sendToComputer(content())
            isSending = false
            delivery = outcome
            AccessibilityNotification.Announcement(outcome.message).post()
        }
    }
}
