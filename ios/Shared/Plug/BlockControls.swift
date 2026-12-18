import SwiftUI

/// The main thing to do on a block.
struct BlockButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.headline)
            .multilineTextAlignment(.center)
            .foregroundStyle(Color.onButton)
            .padding(.horizontal, 16)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 54)
            .background(
                .white.opacity(configuration.isPressed ? 0.8 : 1), in: .rect(cornerRadius: 18, style: .continuous)
            )
            .contentShape(.hoverEffect, .rect(cornerRadius: 18, style: .continuous))
            .hoverEffect()
    }
}

/// The other things to do there.
struct QuietButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.subheadline.weight(.semibold))
            .underline()
            .opacity(configuration.isPressed ? 0.6 : 1)
            .frame(minHeight: 44)
            .contentShape(.rect)
            .hoverEffect()
    }
}

extension ButtonStyle where Self == BlockButtonStyle {
    static var block: Self { Self() }
}

extension ButtonStyle where Self == QuietButtonStyle {
    static var quiet: Self { Self() }
}
