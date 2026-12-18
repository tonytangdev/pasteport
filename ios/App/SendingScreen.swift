import PhonePasteCore
import SwiftUI

/// Sends the clipboard to the paired computer, and tries it.
struct SendingScreen: View {
    let computer: PairedComputer
    let replace: () -> Void

    @State private var isPluggedIn = false
    @State private var parcel: ParcelPlace?
    @State private var delivery: Delivery?

    var body: some View {
        Plug(
            fit: isPluggedIn ? Fit(after: delivery) : .halfway, computerLook: ComputerLook(after: delivery),
            parcel: parcel
        ) {
            ComputerSays(name: computer.name, delivery: delivery)
        } device: {
            controls.allowsHitTesting(!isSending)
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
            Text("Send the clipboard")
                .font(.title2.bold())
                .frame(maxWidth: .infinity)
                // Out of the way of the paper, which passes here.
                .opacity(isSending ? 0 : 1)
                .animation(nil, value: isSending)
            paste
            Text("Or share a link or text from any app and pick PhonePaste.")
                .opacity(isSending ? 0 : 1)
                .overlay(alignment: .top) {
                    Text("Sending…").font(.headline).opacity(isSending ? 1 : 0)
                }
                .animation(nil, value: isSending)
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
        Button("Send a test") { deliver { "Hello from PhonePaste" } }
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

    private var isSending: Bool { parcel == .leaving || parcel == .onItsWay }

    private func deliver(_ content: @escaping @MainActor () async -> String) {
        guard !isSending else { return }
        parcel = .leaving
        delivery = nil
        Task {
            try? await Task.sleep(for: Journey.start)
            parcel = .onItsWay
            let outcome = await sendVisibly(content)
            parcel = ParcelPlace(after: outcome)
            delivery = outcome
            AccessibilityNotification.Announcement(outcome.message).post()
        }
    }
}
