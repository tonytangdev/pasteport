import PhonePasteCore
import SwiftUI

/// Where the sheet of paper is that stands for what was sent. It never shows it.
enum ParcelPlace {
    case here, leaving, onItsWay, between, atTheComputer

    init(_ whereabouts: Whereabouts) {
        switch whereabouts {
        case .here: self = .here
        case .unknown: self = .between
        case .atTheComputer: self = .atTheComputer
        }
    }

    /// Grows as it leaves the button, and shrinks into the computer. Never
    /// see-through: over the blocks that gives colours that mean nothing.
    var size: CGFloat {
        switch self {
        case .leaving: 0.2
        case .atTheComputer: 0
        case .here, .onItsWay, .between: 1
        }
    }
}

/// How long the paper is under way at least. A computer nearby answers before
/// anybody could see that something was sent.
enum Journey {
    static let least = Duration.seconds(0.8)
    /// For the paper to be drawn where it starts before it moves.
    static let start = Duration.seconds(0.05)
}

/// Keeps a place free for the paper, which is drawn once on top of
/// everything so that it can travel from one place to the next.
struct ParcelSlot: View {
    let scale: CGFloat
    var width: CGFloat { 40 * scale }
    var height: CGFloat { 48 * scale }

    var body: some View {
        Color.clear
            .frame(width: width, height: height)
            .anchorPreference(key: ParcelSpot.self, value: .bounds) { $0 }
            .accessibilityHidden(true)
    }
}

struct ParcelSpot: PreferenceKey {
    static let defaultValue: Anchor<CGRect>? = nil

    static func reduce(value: inout Anchor<CGRect>?, nextValue: () -> Anchor<CGRect>?) {
        value = value ?? nextValue()
    }
}

struct ParcelView: View {
    let spot: Anchor<CGRect>
    let place: ParcelPlace

    var body: some View {
        GeometryReader { space in
            let frame = space[spot]
            paper(height: frame.height)
                .frame(width: frame.width, height: frame.height)
                .scaleEffect(place.size)
                .position(x: frame.midX, y: frame.midY)
        }
        .transition(.identity)
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private func paper(height: CGFloat) -> some View {
        RoundedRectangle(cornerRadius: height * 0.15, style: .continuous)
            .fill(.white)
            .strokeBorder(Color.onField.opacity(0.2), lineWidth: 1)
            .overlay {
                if place == .between {
                    Text("?").font(.system(size: height * 0.6, weight: .bold)).foregroundStyle(Color.onField)
                } else {
                    lines(height: height)
                }
            }
            .shadow(color: .black.opacity(0.2), radius: height * 0.08, y: height * 0.04)
    }

    private func lines(height: CGFloat) -> some View {
        VStack(alignment: .leading, spacing: height * 0.11) {
            ForEach([0.46, 0.46, 0.28], id: \.self) { length in
                Capsule().fill(Color.onButton).frame(width: height * length, height: height * 0.08)
            }
        }
    }
}

/// Sends, and takes long enough for the person to see it.
@MainActor
func sendVisibly(_ content: @MainActor () async -> String) async -> Delivery {
    let arrival = ContinuousClock.now + Journey.least
    let delivery = await sendToComputer(content())
    try? await Task.sleep(until: arrival)
    return delivery
}
