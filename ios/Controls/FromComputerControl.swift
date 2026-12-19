import SwiftUI
import WidgetKit

@main
struct PhonePasteControls: WidgetBundle {
    var body: some Widget { FromComputerControl() }
}

/// For Control Center, the Lock Screen and the Action button.
struct FromComputerControl: ControlWidget {
    var body: some ControlWidgetConfiguration {
        StaticControlConfiguration(kind: "io.github.tonytangdev.phonepaste.from-computer") {
            ControlWidgetButton(action: GetFromComputer()) {
                Label("From computer", systemImage: "arrow.down.doc")
            }
        }
        .displayName("From computer")
        .description("Gets what your computer sent.")
    }
}
