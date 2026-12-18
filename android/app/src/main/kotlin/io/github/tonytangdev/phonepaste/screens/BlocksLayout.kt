package io.github.tonytangdev.phonepaste.screens

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.round

/** Puts the blocks, the code and the parcel in their places. */
@Composable
internal fun BlocksLayout(
    room: Room,
    minHeight: Dp,
    gap: () -> Dp,
    presence: (ParcelPlace) -> Float,
    modifier: Modifier,
    computer: @Composable () -> Unit,
    code: @Composable () -> Unit,
    device: @Composable () -> Unit,
    parcel: @Composable () -> Unit,
) = Layout(listOf(computer, code, device, parcel), modifier) { slots, constraints ->
    val (computers, codes, devices) = slots
    val scale = room.scale
    val gapNow = gap().roundToPx()
    val width = constraints.maxWidth
    val shownCode = codes.firstOrNull()?.measure(Constraints(maxWidth = width))
    val drawnParcel = slots.last().first().measure(Constraints())
    val around = (CodeMargin * scale).roundToPx()

    val blocks = if (room.isWide) {
        val each = (width - gapNow) / 2
        val least = (if (shownCode == null) room.blockHeight else room.blockHeight * 0.7f).roundToPx()
        // As high as each other, whichever has more to say.
        val height = maxOf(
            least,
            computers.first().maxIntrinsicHeight(each),
            devices.first().maxIntrinsicHeight(each),
        )
        val top = shownCode?.let { it.height + around } ?: 0
        Blocks(
            computers.first().measure(Constraints.fixed(each, height)),
            devices.first().measure(Constraints.fixed(each, height)),
            IntOffset(0, top),
            IntOffset(each + gapNow, top),
        )
    } else {
        // Lower beside a code, which has to be in sight together with both answers.
        val least = ((if (shownCode == null) 190.dp else 130.dp) * scale).roundToPx()
        val above = computers.first().measure(Constraints(width, width, least))
        val between = shownCode?.let { it.height + 2 * around + (PLUG_LENGTH.dp * scale).roundToPx() } ?: gapNow
        val top = above.height + between
        val rest = (minHeight.roundToPx() - top).coerceAtLeast(0)
        Blocks(above, devices.first().measure(Constraints(width, width, rest)), IntOffset.Zero, IntOffset(0, top))
    }

    layout(width, blocks.deviceAt.y + blocks.device.height) {
        blocks.computer.place(blocks.computerAt)
        blocks.device.place(blocks.deviceAt)
        shownCode?.place((width - shownCode.width) / 2, if (room.isWide) 0 else blocks.computer.height + around)
        val places = ParcelPlace.entries.associateWith { middleOf(it, blocks, room, gapNow) }
        val total = ParcelPlace.entries.sumOf { presence(it).toDouble() }.toFloat()
        if (total > 0) {
            val middle = places.entries.fold(Offset.Zero) { sum, (place, at) -> sum + at * (presence(place) / total) }
            drawnParcel.place((middle - Offset(drawnParcel.width / 2f, drawnParcel.height / 2f)).round())
        }
    }
}

private class Blocks(
    val computer: Placeable,
    val device: Placeable,
    val computerAt: IntOffset,
    val deviceAt: IntOffset,
)

private fun Density.middleOf(place: ParcelPlace, blocks: Blocks, room: Room, gap: Int): Offset {
    val padding = BlockPadding.toPx() * room.scale
    val inCorner = Offset(
        padding + ParcelWidth.toPx() * room.scale / 2,
        padding + ParcelHeight.toPx() * room.scale / 2,
    )
    fun beforeDevice(distance: Float) = if (room.isWide) {
        Offset(blocks.deviceAt.x - distance, blocks.deviceAt.y + blocks.device.height / 2f)
    } else {
        Offset(blocks.device.width / 2f, blocks.deviceAt.y - distance)
    }
    return when (place) {
        ParcelPlace.HERE -> Offset(blocks.deviceAt.x.toFloat(), blocks.deviceAt.y.toFloat()) + inCorner

        ParcelPlace.LEAVING ->
            Offset(
                blocks.deviceAt.x + blocks.device.width / 2f,
                blocks.deviceAt.y + blocks.device.height * AT_THE_BUTTON,
            )

        ParcelPlace.AT_THE_COMPUTER -> beforeDevice(InTheComputer.toPx() * room.scale)

        ParcelPlace.ON_ITS_WAY -> beforeDevice(InTheSocket.toPx() * room.scale)

        ParcelPlace.BETWEEN -> beforeDevice((gap + PLUG_LENGTH.dp.toPx() * room.scale) / 2)
    }
}

private val CodeMargin = 24.dp

/** How far down the device the button is, which is what the paper comes out of. */
private const val AT_THE_BUTTON = 0.37f
private val InTheSocket = 8.dp
private val InTheComputer = 64.dp
