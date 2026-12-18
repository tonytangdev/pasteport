import SwiftUI

enum Fit { case apart, halfway, pluggedIn }

enum ComputerLook { case there, missing, wrong }

/// The one picture of the app: the computer and this device as two blocks.
/// How they sit tells what is going on.
struct Plug<Computer: View, Device: View>: View {
    let fit: Fit
    var computerLook = ComputerLook.there
    var parcel: ParcelPlace?
    var code: String?
    @ViewBuilder let computer: Computer
    @ViewBuilder let device: Device

    @Environment(\.dynamicTypeSize) private var textSize
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        GeometryReader { screen in
            let room = Room(screen.size, textSize)
            ScrollView {
                Group {
                    if room.isWide { sideBySide(room) } else { stacked(room) }
                }
                .overlayPreferenceValue(ParcelSpot.self) { spot in
                    if let spot { ParcelView(spot: spot) }
                }
                .padding(room.margin)
                .frame(maxWidth: .infinity, minHeight: screen.size.height)
            }
            .scrollBounceBehavior(.basedOnSize)
            .dynamicTypeSize(room.textSize(textSize))
        }
        .background(Color.ground.ignoresSafeArea())
        .animation(reduceMotion ? nil : .spring(duration: 0.5, bounce: 0.2), value: fit)
        .animation(reduceMotion ? nil : .spring(duration: 0.5, bounce: 0.2), value: parcel)
    }

    private func stacked(_ room: Room) -> some View {
        VStack(spacing: code == nil ? gap * room.scale : 0) {
            computerBlock(room)
            if let code {
                CodeView(code: code, scale: room.scale)
                    .padding(.top, 28 * room.scale)
                    .padding(.bottom, (28 + DeviceShape.plugLength) * room.scale)
            }
            deviceBlock(room)
        }
        .frame(maxWidth: 760)
    }

    private func sideBySide(_ room: Room) -> some View {
        VStack(spacing: 24 * room.scale) {
            if let code { CodeView(code: code, scale: room.scale) }
            HStack(spacing: gap * room.scale) {
                computerBlock(room)
                deviceBlock(room)
            }
            .fixedSize(horizontal: false, vertical: true)
        }
        .frame(maxWidth: 1240)
    }

    private var gap: CGFloat {
        switch fit {
        case .apart: 84
        case .halfway: 18
        case .pluggedIn: 4
        }
    }

    /// Lower beside a code, which has to be in sight together with both answers.
    private func minHeight(_ room: Room) -> CGFloat {
        if room.isWide { return code == nil ? room.blockHeight : room.blockHeight * 0.7 }
        return (code == nil ? 190 : 130) * room.scale
    }

    private func computerBlock(_ room: Room) -> some View {
        VStack(alignment: .leading, spacing: 6 * room.scale) {
            if parcel == .atTheComputer { ParcelSlot(scale: room.scale).padding(.bottom, 6) }
            computer
        }
        .foregroundStyle(computerLook == .missing ? Color.ink : .white)
        .padding(24 * room.scale)
        .padding(room.isWide ? .trailing : .bottom, 28 * room.scale)
        .frame(
            maxWidth: .infinity, minHeight: minHeight(room), maxHeight: room.isWide ? .infinity : nil,
            alignment: .topLeading
        )
        .background {
            switch computerLook {
            case .there: ComputerShape(room: room).fill(Color.computerBlock)
            case .wrong: ComputerShape(room: room).fill(Color.wrongComputer)
            case .missing:
                ComputerShape(room: room)
                    .stroke(Color.quietInk, style: StrokeStyle(lineWidth: 2.5, lineCap: .round, dash: [7, 8]))
            }
        }
    }

    private func deviceBlock(_ room: Room) -> some View {
        VStack(alignment: .leading, spacing: 14 * room.scale) {
            if parcel == .here { ParcelSlot(scale: room.scale) }
            device
        }
        .foregroundStyle(.white)
        .padding(24 * room.scale)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(DeviceShape(room: room).fill(Color.deviceBlock))
        .overlay(alignment: room.isWide ? .leading : .top) {
            if parcel == .onItsWay || parcel == .between {
                let distance = parcel == .between ? (gap + DeviceShape.plugLength) / 2 : 12
                // Both measured to its middle, from the edge the plug is on.
                let slot = ParcelSlot(scale: room.scale)
                slot.offset(
                    x: room.isWide ? -distance * room.scale - slot.width / 2 : 0,
                    y: room.isWide ? 0 : -distance * room.scale - slot.height / 2)
            }
        }
    }
}

/// Large, and read out digit by digit: comparing it is what keeps strangers out.
private struct CodeView: View {
    let code: String
    let scale: CGFloat

    var body: some View {
        Text(code.prefix(3) + " " + code.suffix(3))
            .font(.system(size: 68 * scale, weight: .bold))
            .monospacedDigit()
            .lineLimit(1)
            .minimumScaleFactor(0.5)
            .foregroundStyle(Color.ink)
            .frame(maxWidth: .infinity)
            .accessibilityLabel(code.map(String.init).joined(separator: " "))
    }
}
