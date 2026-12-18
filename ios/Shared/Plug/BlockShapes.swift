import SwiftUI

/// The computer: a block with a socket in the side that faces the device.
struct ComputerShape: Shape {
    let room: Room

    func path(in rect: CGRect) -> Path {
        outline(in: rect, room) { width, height in
            let middle = width / 2
            return [
                Corner(0, 0, 30), Corner(width, 0, 30), Corner(width, height, 30),
                Corner(middle + 52, height, 8), Corner(middle + 52, height - 30, 12),
                Corner(middle - 52, height - 30, 12), Corner(middle - 52, height, 8),
                Corner(0, height, 30),
            ]
        }
    }
}

/// The device: a block with a plug, which sticks out of its own frame.
struct DeviceShape: Shape {
    static let plugLength: CGFloat = 26
    let room: Room

    func path(in rect: CGRect) -> Path {
        outline(in: rect, room) { width, height in
            let middle = width / 2
            return [
                Corner(0, 0, 30),
                Corner(middle - 47, 0, 8), Corner(middle - 47, -Self.plugLength, 12),
                Corner(middle + 47, -Self.plugLength, 12), Corner(middle + 47, 0, 8),
                Corner(width, 0, 30), Corner(width, height, 30), Corner(0, height, 30),
            ]
        }
    }
}

private struct Corner {
    let point: CGPoint
    let radius: CGFloat

    init(_ x: CGFloat, _ y: CGFloat, _ radius: CGFloat) {
        point = CGPoint(x: x, y: y)
        self.radius = radius
    }
}

/// Drawn as if the blocks were stacked. Side by side is the same picture
/// mirrored along its diagonal, which turns top into leading.
private func outline(
    in rect: CGRect, _ room: Room, corners: (_ width: CGFloat, _ height: CGFloat) -> [Corner]
) -> Path {
    let size = CGSize(width: rect.width / room.scale, height: rect.height / room.scale)
    let corners = room.isWide ? corners(size.height, size.width) : corners(size.width, size.height)
    var path = Path()
    guard let first = corners.first, let last = corners.last else { return path }
    path.move(to: CGPoint(x: (first.point.x + last.point.x) / 2, y: (first.point.y + last.point.y) / 2))
    for (corner, next) in zip(corners, corners.dropFirst() + [first]) {
        path.addArc(tangent1End: corner.point, tangent2End: next.point, radius: corner.radius)
    }
    path.closeSubpath()
    let mirrored = room.isWide ? CGAffineTransform(a: 0, b: 1, c: 1, d: 0, tx: 0, ty: 0) : .identity
    return path.applying(
        mirrored
            .concatenating(CGAffineTransform(scaleX: room.scale, y: room.scale))
            .concatenating(CGAffineTransform(translationX: rect.minX, y: rect.minY)))
}
