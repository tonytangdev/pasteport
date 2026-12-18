import PhonePasteCore
import SwiftUI

/// Sends what was shared, says what happened, and disappears.
@objc(ShareViewController)
final class ShareViewController: UIViewController {
    private static let timeToReadSeconds = 1.6

    private lazy var result = UIHostingController(rootView: ShareResult { [weak self] in self?.finish() })

    override func viewDidLoad() {
        super.viewDidLoad()
        addChild(result)
        result.view.frame = view.bounds
        result.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(result.view)
        result.didMove(toParent: self)

        Task {
            let items = extensionContext?.inputItems.compactMap { $0 as? NSExtensionItem } ?? []
            let delivery = await sendVisibly { await whatToSend(from: items.flatMap { $0.attachments ?? [] }) }
            result.rootView.delivery = delivery
            AccessibilityNotification.Announcement(delivery.message).post()
            // A failure stays until it is dismissed: it says what to do about it.
            if case .failed = delivery { return }
            try? await Task.sleep(for: .seconds(Self.timeToReadSeconds))
            finish()
        }
    }

    private func finish() {
        extensionContext?.completeRequest(returningItems: nil)
    }
}

struct ShareResult: View {
    var delivery: Delivery?
    let done: () -> Void
    @State private var hasLeft = false

    init(done: @escaping () -> Void) {
        self.done = done
    }

    var body: some View {
        Plug(
            fit: Fit(after: delivery), computerLook: ComputerLook(after: delivery),
            parcel: delivery.map(ParcelPlace.init(after:)) ?? (hasLeft ? .onItsWay : .leaving)
        ) {
            ComputerSays(name: Settings.computer?.name ?? "Your computer", delivery: delivery)
        } device: {
            if let delivery {
                if !isThere { Text(delivery.title).font(.title2.bold()) }
                if !delivery.advice.isEmpty { Text(delivery.advice) }
            } else {
                Text("Sending…").font(.title2.bold())
            }
            Spacer(minLength: 0)
            Button("Done", action: done).buttonStyle(.block)
        }
        .task {
            try? await Task.sleep(for: Journey.start)
            hasLeft = true
        }
    }

    private var isThere: Bool { delivery?.whereabouts == .atTheComputer }
}
