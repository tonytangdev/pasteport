import SwiftUI

extension Color {
    static let ground = Color(light: 0xEEF1F6, dark: 0x0B0E15)
    static let ink = Color(light: 0x131C33, dark: 0xF1F4FA)
    static let quietInk = Color(light: 0x56617A, dark: 0xA2ADC4)
    static let computerBlock = Color(light: 0x1A2747, dark: 0x2A3A63)
    static let deviceBlock = Color(light: 0x2A62DD, dark: 0x2A62DD)
    static let wrongComputer = Color(light: 0xA3262A, dark: 0xA3262A)
    static let parcel = Color(light: 0xFFCF33, dark: 0xFFCF33)
    static let onButton = Color(light: 0x1B4FC4, dark: 0x1B4FC4)
    static let onField = Color(light: 0x131C33, dark: 0x131C33)

    private init(light: Int, dark: Int) {
        self.init(uiColor: UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) })
    }
}

extension UIColor {
    fileprivate convenience init(hex: Int) {
        func part(_ shift: Int) -> CGFloat { CGFloat(hex >> shift & 0xFF) / 255 }
        self.init(red: part(16), green: part(8), blue: part(0), alpha: 1)
    }
}
