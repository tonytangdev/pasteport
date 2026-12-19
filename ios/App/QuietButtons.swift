import SwiftUI

/// Quiet buttons in a row, which go under each other when large text does not fit beside.
struct QuietButtons<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack {
                Group(subviews: content) { buttons in
                    ForEach(buttons) { button in
                        button
                        if button.id != buttons.last?.id { Spacer() }
                    }
                }
            }
            VStack(alignment: .leading) { content }
        }
        .buttonStyle(.quiet)
    }
}

/// Starts an email, or tells the address on a device that has no app for it.
struct FeedbackButton: View {
    private static let address = "phonepaste@tonytang.dev"
    private static let email = URL(string: "mailto:\(address)?subject=PhonePaste%20feedback%20%28iPhone%20or%20iPad%29")

    @Environment(\.openURL) private var openURL
    @State private var isWithoutEmail = false

    var body: some View {
        Button("Feedback") {
            guard let email = Self.email else { return }
            openURL(email) { isWithoutEmail = !$0 }
        }
        // Not in place of the button: the row would change its layout, and forget this.
        .alert("No email app here", isPresented: $isWithoutEmail) {
            Button("Copy the address") { UIPasteboard.general.string = Self.address }
            Button("Close", role: .cancel) {}
        } message: {
            Text("Send your feedback to \(Self.address).")
        }
    }
}
