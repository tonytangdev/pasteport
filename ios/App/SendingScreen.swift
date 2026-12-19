import PhonePasteCore
import SwiftUI

/// Sends the clipboard to the paired computer, tries it, and gets what the
/// computer sends for as long as the app is in front.
struct SendingScreen: View {
    let computer: PairedComputer
    let replace: () -> Void

    /// Nil until the computer was first asked.
    @State private var arrival: Arrival?
    /// The last one of the keys that send here, once the computer has said so.
    @State private var key: String?
    @Environment(\.scenePhase) private var scenePhase
    @State private var parcel: ParcelPlace?
    @State private var delivery: Delivery?

    var body: some View {
        Plug(
            fit: isWaiting ? .halfway : Fit(after: outcome), computerLook: ComputerLook(after: outcome),
            parcel: parcel
        ) {
            ComputerSays(name: computer.name, delivery: outcome)
            if let key, outcome == nil, arrival?.isHere != true {
                Text("Press ⌃⌥⌘\(key) there to send its clipboard here.")
                    .accessibilityLabel("Press Control Option Command \(key) there to send its clipboard here.")
                    .padding(.top, 6)
                    // Keeps its place, out of the way of the paper.
                    .opacity(isSending ? 0 : 1)
                    .animation(nil, value: isSending)
            }
        } device: {
            if let arrival, arrival.isHere {
                ArrivedView(arrival: arrival, done: putAway)
            } else {
                controls.allowsHitTesting(!isSending)
            }
        }
        .task(id: scenePhase == .background) {
            guard scenePhase != .background else {
                // They left to paste it. A link still waits to be opened.
                if case .text = arrival { putAway() }
                return
            }
            guard let neighbourhood = Settings.neighbourhood else { return }
            await keepAsking(computer, over: neighbourhood) { await take($0) }
        }
        .sensoryFeedback(trigger: arrival) { _, arrival in arrival?.isHere == true ? .success : nil }
        .sensoryFeedback(trigger: delivery) { _, delivery in
            switch delivery {
            case .opened, .copied: .success
            case .failed: .error
            case nil: nil
            }
        }
    }

    @ViewBuilder private var controls: some View {
        if let outcome, case .failed(let problem) = outcome {
            let title = delivery?.title ?? arrival?.title ?? ""
            let advice = delivery?.advice ?? arrival?.advice ?? ""
            if outcome.whereabouts != .atTheComputer { Text(title).font(.title2.bold()) }
            if !advice.isEmpty { Text(advice) }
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
    private var isWaiting: Bool { arrival == nil && delivery == nil && !isSending }

    /// What became of the last send or, before there was one, of asking.
    private var outcome: Delivery? {
        if let delivery { return delivery }
        guard !isSending, case .failed(let problem) = arrival else { return nil }
        return .failed(problem)
    }

    private func take(_ new: Arrival) async {
        guard new.isHere else {
            if case .nothing(let told) = new { key = told }
            if arrival?.isHere != true { arrival = new }
            return
        }
        if case .text(let text) = new { copyFromComputer(text) }
        // One paper at a time.
        while isSending { try? await Task.sleep(for: Journey.start) }
        delivery = nil
        arrival = new
        parcel = .atTheComputer
        try? await Task.sleep(for: Journey.start)
        parcel = .here
        AccessibilityNotification.Announcement("\(new.title). \(new.advice)").post()
    }

    private func putAway() {
        arrival = .nothing(key: key)
        parcel = nil
    }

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
