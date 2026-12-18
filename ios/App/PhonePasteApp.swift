import PhonePasteCore
import SwiftUI

@main
struct PhonePasteApp: App {
    @State private var computer = Settings.computer
    @State private var isReplacing = false

    var body: some Scene {
        WindowGroup {
            if let computer, !isReplacing {
                SendingScreen(computer: computer) { isReplacing = true }
            } else {
                PairingScreen(cancel: computer == nil ? nil : { isReplacing = false }) { paired in
                    Settings.computer = paired
                    computer = paired
                    isReplacing = false
                }
            }
        }
    }
}
