import SwiftUI
import UniformTypeIdentifiers

/// The system's own button: tapping it is the permission to read the
/// clipboard, so iOS does not ask each time. SwiftUI's version of it cannot be
/// made large or white.
struct PasteControl: UIViewRepresentable {
    static let height: CGFloat = 60

    let paste: ([NSItemProvider]) -> Void

    func makeUIView(context: Context) -> Receiver { Receiver() }

    func updateUIView(_ receiver: Receiver, context: Context) { receiver.received = paste }

    final class Receiver: UIView {
        var received: (([NSItemProvider]) -> Void)?

        init() {
            super.init(frame: .zero)
            pasteConfiguration = UIPasteConfiguration(
                acceptableTypeIdentifiers: [UTType.url, .plainText].map(\.identifier))
            let look = UIPasteControl.Configuration()
            look.baseBackgroundColor = .white
            look.baseForegroundColor = UIColor(Color.onButton)
            look.cornerStyle = .capsule
            look.displayMode = .iconAndLabel
            let button = UIPasteControl(configuration: look)
            button.target = self
            button.frame = bounds
            button.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            addSubview(button)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { nil }

        override func paste(itemProviders: [NSItemProvider]) { received?(itemProviders) }
    }
}
