package io.github.tonytangdev.phonepaste.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp

/** The blocks on a screen of their own. */
@Composable
internal fun Plug(
    fit: Fit,
    look: ComputerLook = ComputerLook.THERE,
    parcel: ParcelPlace? = null,
    code: String? = null,
    computer: @Composable ColumnScope.() -> Unit,
    device: @Composable ColumnScope.() -> Unit,
) = BoxWithConstraints(Modifier.fillMaxSize().background(palette.ground).safeDrawingPadding()) {
    val height = maxHeight
    val room = Room(DpSize(maxWidth, maxHeight), LocalDensity.current.fontScale)
    Box(
        Modifier.verticalScroll(rememberScrollState()).fillMaxWidth().heightIn(min = height).padding(room.margin),
        contentAlignment = Alignment.Center,
    ) {
        Blocks(
            room = room,
            fit = fit,
            modifier = Modifier.widthIn(max = if (room.isWide) 1240.dp else 760.dp),
            minHeight = height - room.margin * 2,
            look = look,
            parcel = parcel,
            code = code,
            computer = computer,
            device = device,
        )
    }
}
