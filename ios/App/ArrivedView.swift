import PhonePasteCore
import SwiftUI
import UniformTypeIdentifiers

/// What to do with what the computer sent.
struct ArrivedView: View {
    let arrival: Arrival
    let done: () -> Void
    @Environment(\.openURL) private var openURL

    var body: some View {
        Text(arrival.title).font(.title2.bold())
        Text(arrival.advice).font(.title3)
        Spacer(minLength: 12)
        if case .link(let address, let site) = arrival, let link = URL(string: address) {
            Button("Open \(site)") {
                openURL(link)
                done()
            }
            .buttonStyle(.block)
            Button("Not now", action: done).buttonStyle(.quiet)
        } else {
            Button("Done", action: done).buttonStyle(.block)
        }
    }
}

@MainActor
func copyFromComputer(_ text: String) {
    // Often a password: Handoff would hand it to every other device of this person.
    UIPasteboard.general.setItems([[UTType.utf8PlainText.identifier: text]], options: [.localOnly: true])
}
