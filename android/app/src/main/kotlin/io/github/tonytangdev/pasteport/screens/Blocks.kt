package io.github.tonytangdev.pasteport.screens

import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

internal enum class Fit(val gap: Dp) { APART(84.dp), HALFWAY(18.dp), PLUGGED_IN(4.dp) }

internal enum class ComputerLook { THERE, MISSING, WRONG }

/** Where the parcel is drawn. It stands for what was sent and never shows it. */
internal enum class ParcelPlace { HERE, ON_ITS_WAY, BETWEEN, AT_THE_COMPUTER }

/**
 * The one picture of the app: the computer and this device as two blocks. How
 * they sit tells what is going on. They fill [minHeight] when stacked.
 */
@Composable
internal fun Blocks(
    room: Room,
    fit: Fit,
    modifier: Modifier = Modifier,
    minHeight: Dp = 0.dp,
    look: ComputerLook = ComputerLook.THERE,
    parcel: ParcelPlace? = null,
    code: String? = null,
    computer: @Composable ColumnScope.() -> Unit,
    device: @Composable ColumnScope.() -> Unit,
) = CompositionLocalProvider(LocalRoom provides room) {
    val gap = animateDpAsState(fit.gap * room.scale, spring(DAMPING, Spring.StiffnessMediumLow), label = "gap")
    // How much the parcel is in each place; in two at once while it travels.
    val presence = ParcelPlace.entries.associateWith {
        animateFloatAsState(if (it == parcel) 1f else 0f, label = it.name)
    }
    BlocksLayout(
        room = room,
        minHeight = minHeight,
        gap = { gap.value },
        presence = { presence.getValue(it).value },
        modifier = modifier,
        computer = { ComputerSide(look, hasParcel = parcel == ParcelPlace.AT_THE_COMPUTER, computer) },
        code = { if (code != null) Code(code) },
        device = { DeviceSide(hasParcel = parcel == ParcelPlace.HERE, device) },
        parcel = {
            Box(
                Modifier
                    .size(ParcelWidth * room.scale, ParcelHeight * room.scale)
                    .alpha(presence.values.sumOf { it.value.toDouble() }.toFloat().coerceIn(0f, 1f))
                    .background(ParcelYellow, RoundedCornerShape(30)),
            )
        },
    )
}

@Composable
private fun ComputerSide(look: ComputerLook, hasParcel: Boolean, content: @Composable ColumnScope.() -> Unit) {
    val room = LocalRoom.current
    val shape = computerShape(room)
    val colors = palette
    val drawn = when (look) {
        ComputerLook.THERE -> Modifier.background(colors.computerBlock, shape)

        ComputerLook.WRONG -> Modifier.background(WrongComputer, shape)

        ComputerLook.MISSING -> Modifier.drawBehind {
            val dashes = PathEffect.dashPathEffect(floatArrayOf(7.dp.toPx(), 8.dp.toPx()))
            val line = Stroke(2.5.dp.toPx(), cap = StrokeCap.Round, pathEffect = dashes)
            drawOutline(shape.createOutline(size, layoutDirection, this), colors.quietInk, style = line)
        }
    }
    val socket = 28.dp * room.scale
    val beside = if (room.isWide) Modifier.padding(end = socket) else Modifier.padding(bottom = socket)
    CompositionLocalProvider(LocalInk provides if (look == ComputerLook.MISSING) colors.ink else Color.White) {
        Block(drawn.padding(BlockPadding * room.scale).then(beside), hasParcel, 6.dp, content)
    }
}

@Composable
private fun DeviceSide(hasParcel: Boolean, content: @Composable ColumnScope.() -> Unit) =
    CompositionLocalProvider(LocalInk provides Color.White) {
        val room = LocalRoom.current
        val drawn = Modifier.background(DeviceBlock, deviceShape(room)).padding(BlockPadding * room.scale)
        Block(drawn, hasParcel, 14.dp, content)
    }

@Composable
private fun Block(modifier: Modifier, hasParcel: Boolean, spacing: Dp, content: @Composable ColumnScope.() -> Unit) {
    val scale = LocalRoom.current.scale
    val room = if (hasParcel) (ParcelHeight + 12.dp) * scale else 0.dp
    Column(
        modifier.padding(top = room),
        verticalArrangement = Arrangement.spacedBy(spacing * scale),
        content = content,
    )
}

/** Large, and read out digit by digit: comparing it is what keeps strangers out. */
@Composable
private fun Code(code: String) {
    val scale = LocalRoom.current.scale
    BasicText(
        "${code.take(GROUP)} ${code.drop(GROUP)}",
        Modifier.semantics { contentDescription = code.toList().joinToString(" ") },
        style = TextStyle(
            color = palette.ink,
            fontWeight = FontWeight.Bold,
            fontFeatureSettings = "tnum",
            textAlign = TextAlign.Center,
        ),
        maxLines = 1,
        autoSize = TextAutoSize.StepBased(minFontSize = 28.sp, maxFontSize = (68 * scale).sp),
    )
}

internal val BlockPadding = 24.dp
internal val ParcelWidth = 58.dp
internal val ParcelHeight = 38.dp
private const val DAMPING = 0.75f
private const val GROUP = 3
