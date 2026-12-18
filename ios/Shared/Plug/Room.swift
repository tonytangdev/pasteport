import SwiftUI

/// How much room there is for the blocks, which decides how they are laid out.
struct Room {
    private static let tabletSide: CGFloat = 700

    let size: CGSize
    /// Side by side rather than stacked.
    let isWide: Bool
    private let isTablet: Bool

    init(_ size: CGSize, _ textSize: DynamicTypeSize) {
        self.size = size
        isTablet = min(size.width, size.height) >= Self.tabletSide
        isWide = size.width >= Self.tabletSide && size.width > size.height && !textSize.isAccessibilitySize
    }

    /// Everything that is drawn grows with a tablet, or it looks lost there.
    var scale: CGFloat { isTablet ? 1.5 : 1 }
    var margin: CGFloat { isTablet ? 40 : 20 }
    var blockHeight: CGFloat { min(size.height - 2 * margin, 680) }

    /// A tablet is held further away. Text the person made larger already stays as it is.
    func textSize(_ chosen: DynamicTypeSize) -> DynamicTypeSize {
        isTablet ? max(chosen, .xxxLarge) : chosen
    }
}
