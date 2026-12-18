import PasteportCore
import SwiftUI

/// Where the parcel is drawn. It stands for what was sent and never shows it.
enum ParcelPlace {
    case here, onItsWay, between, atTheComputer

    init(_ whereabouts: Whereabouts) {
        switch whereabouts {
        case .here: self = .here
        case .unknown: self = .between
        case .atTheComputer: self = .atTheComputer
        }
    }
}

/// Keeps a place free for the parcel, which is drawn once on top of
/// everything so that it can travel from one place to the next.
struct ParcelSlot: View {
    let scale: CGFloat
    var width: CGFloat { 58 * scale }
    var height: CGFloat { 38 * scale }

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

    var body: some View {
        GeometryReader { space in
            let place = space[spot]
            RoundedRectangle(cornerRadius: place.height * 0.3, style: .continuous)
                .fill(Color.parcel)
                .frame(width: place.width, height: place.height)
                .position(x: place.midX, y: place.midY)
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
