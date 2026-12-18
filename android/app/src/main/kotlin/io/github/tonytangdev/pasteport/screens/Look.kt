package io.github.tonytangdev.pasteport.screens

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.min
import androidx.compose.ui.unit.sp

internal class Palette(val ground: Color, val ink: Color, val quietInk: Color, val computerBlock: Color)

// The same by day and by night.
internal val DeviceBlock = Color(0xFF2A62DD)
internal val WrongComputer = Color(0xFFA3262A)
internal val ParcelYellow = Color(0xFFFFCF33)
internal val OnButton = Color(0xFF1B4FC4)
internal val OnField = Color(0xFF131C33)

private val Light = Palette(
    ground = Color(0xFFEEF1F6),
    ink = Color(0xFF131C33),
    quietInk = Color(0xFF56617A),
    computerBlock = Color(0xFF1A2747),
)
private val Dark = Palette(
    ground = Color(0xFF0B0E15),
    ink = Color(0xFFF1F4FA),
    quietInk = Color(0xFFA2ADC4),
    computerBlock = Color(0xFF2A3A63),
)

internal val palette: Palette
    @Composable get() = if (isSystemInDarkTheme()) Dark else Light

/** How much room there is for the blocks, which decides how they are laid out. */
internal class Room(val size: DpSize, private val fontScale: Float) {
    private val isTablet = min(size.width, size.height) >= TabletSide

    /** Side by side rather than stacked. */
    val isWide = size.width >= TabletSide && size.width > size.height && fontScale < VERY_LARGE_TEXT

    /** Everything that is drawn grows with a tablet, or it looks lost there. */
    val scale = if (isTablet) 1.5f else 1f
    val margin: Dp = if (isTablet) 40.dp else 20.dp
    val blockHeight: Dp = min(size.height - margin * 2, 680.dp)

    /** A tablet is held further away. Text the person made larger already stays as it is. */
    val textScale = if (isTablet && fontScale < LARGE_TEXT) LARGE_TEXT else 1f

    private companion object {
        val TabletSide = 700.dp
        const val LARGE_TEXT = 1.3f
        const val VERY_LARGE_TEXT = 1.6f
    }
}

internal val LocalRoom = staticCompositionLocalOf<Room> { error("only inside blocks") }
internal val LocalInk = compositionLocalOf { Color.White }

internal enum class Size(val sp: Float, val weight: FontWeight) {
    NAME(28f, FontWeight.Bold),
    TITLE(22f, FontWeight.Bold),
    LEAD(20f, FontWeight.Medium),
    BODY(17f, FontWeight.Normal),
    BUTTON(17f, FontWeight.SemiBold),
    LINK(15f, FontWeight.SemiBold),
}

@Composable
internal fun Words(
    text: String,
    modifier: Modifier = Modifier,
    size: Size = Size.BODY,
    color: Color = LocalInk.current,
    align: TextAlign = TextAlign.Start,
    style: TextStyle = TextStyle.Default,
) = BasicText(text, modifier, styleOf(size).merge(style).copy(color = color, textAlign = align))

@Composable
internal fun styleOf(size: Size): TextStyle {
    val sp = size.sp * LocalRoom.current.textScale
    return TextStyle(fontSize = sp.sp, lineHeight = (sp * 1.3f).sp, fontWeight = size.weight)
}
