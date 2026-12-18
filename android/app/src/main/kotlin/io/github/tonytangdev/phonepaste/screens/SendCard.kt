package io.github.tonytangdev.phonepaste.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import io.github.tonytangdev.phonepaste.Delivery
import io.github.tonytangdev.phonepaste.R

/** The same picture, small, over the app that something is sent from. */
@Composable
internal fun SendCard(computer: String, delivery: Delivery?, onPair: () -> Unit, onDone: () -> Unit) =
    BoxWithConstraints(
        Modifier
            .fillMaxSize()
            .background(Color.Black.copy(alpha = 0.4f))
            .clickable(onClickLabel = stringResource(R.string.done), onClick = onDone)
            .statusBarsPadding(),
        contentAlignment = Alignment.BottomCenter,
    ) {
        // Always as on a phone: the card is no wider than one.
        val room = Room(DpSize(minOf(maxWidth, CardWidth), maxHeight), LocalDensity.current.fontScale)
        Box(
            Modifier
                .widthIn(max = CardWidth)
                .clip(RoundedCornerShape(topStart = 40.dp, topEnd = 40.dp))
                .background(palette.ground)
                // Taps on the card itself are not meant for what is behind it.
                .pointerInput(Unit) { detectTapGestures {} }
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .padding(16.dp),
        ) {
            Blocks(
                room = room,
                fit = fitAfter(delivery),
                look = lookAfter(delivery),
                parcel = parcelNow(isSending = delivery == null, delivery),
                computer = { ComputerAfter(computer, delivery) },
                device = {
                    if (delivery == null) {
                        // As high as the button that takes its place, so that the card does not jump.
                        Box(Modifier.heightIn(min = 56.dp), contentAlignment = Alignment.CenterStart) {
                            Words(stringResource(R.string.sending), size = Size.TITLE)
                        }
                    } else {
                        ProblemWith(delivery)
                        if (delivery is Delivery.Failed && delivery.problem.needsPairing) {
                            BlockButton(stringResource(R.string.pair_again), onClick = onPair)
                        } else {
                            BlockButton(stringResource(R.string.done), onClick = onDone)
                        }
                    }
                },
            )
        }
    }

private val CardWidth = 520.dp
