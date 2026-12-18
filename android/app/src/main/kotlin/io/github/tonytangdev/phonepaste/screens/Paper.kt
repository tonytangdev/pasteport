package io.github.tonytangdev.phonepaste.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

internal val ParcelWidth = 40.dp
internal val ParcelHeight = 48.dp

/** A sheet with writing on it, or a question mark when nobody knows whether it arrived. */
@Composable
internal fun Paper(isLost: Boolean, modifier: Modifier = Modifier) {
    val scale = LocalRoom.current.scale
    val shape = RoundedCornerShape(7.dp * scale)
    Box(
        modifier
            .size(ParcelWidth * scale, ParcelHeight * scale)
            .shadow(3.dp * scale, shape)
            .background(Color.White, shape)
            .border(1.dp, OnField.copy(alpha = 0.2f), shape)
            .clearAndSetSemantics {},
        contentAlignment = Alignment.Center,
    ) {
        if (isLost) {
            // Part of the drawing, so it does not grow with the text.
            val size = with(LocalDensity.current) { (28.dp * scale).toSp() }
            BasicText("?", style = TextStyle(color = OnField, fontSize = size, fontWeight = FontWeight.Bold))
        } else {
            Column(verticalArrangement = Arrangement.spacedBy(5.dp * scale)) {
                listOf(22.dp, 22.dp, 13.dp).forEach { length ->
                    Box(Modifier.size(length * scale, 4.dp * scale).background(OnButton, CircleShape))
                }
            }
        }
    }
}
