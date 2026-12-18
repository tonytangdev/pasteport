import PasteportAdapters
import PasteportCore
import SwiftUI

/// Sends what was shared, says what happened, and disappears.
@objc(ShareViewController)
final class ShareViewController: UIViewController {
    private static let timeToReadSeconds = 1.2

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
            let content = await whatToSend(from: items.flatMap { $0.attachments ?? [] })
            let delivery = await send(content, to: Settings.computer, over: TailnetOverHTTP())
            result.rootView.message = delivery.message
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
    var message: String?
    let done: () -> Void

    init(done: @escaping () -> Void) {
        self.done = done
    }

    var body: some View {
        VStack(spacing: 24) {
            if let message {
                Text(message).font(.headline).multilineTextAlignment(.center)
            } else {
                ProgressView("Sending…")
            }
            Button("Done", action: done).buttonStyle(.borderedProminent)
        }
        .padding()
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
