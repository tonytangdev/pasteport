package io.github.tonytangdev.phonepaste.screens

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.github.tonytangdev.phonepaste.Delivery
import io.github.tonytangdev.phonepaste.Problem
import io.github.tonytangdev.phonepaste.R
import io.github.tonytangdev.phonepaste.Whereabouts
import kotlinx.coroutines.delay

/** Sends the clipboard to the paired computer, and tries it. */
@Composable
internal fun SendingScreen(
    computer: String,
    isSending: Boolean,
    delivery: Delivery?,
    onSendClipboard: () -> Unit,
    onTest: () -> Unit,
    onReplace: () -> Unit,
) {
    var isPluggedIn by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) { isPluggedIn = true }
    Plug(
        fit = if (isPluggedIn) fitAfter(delivery) else Fit.HALFWAY,
        look = lookAfter(delivery),
        parcel = parcelNow(isSending, delivery),
        computer = { ComputerAfter(computer, delivery) },
        device = {
            Controls(isSending, delivery, onSendClipboard, onReplace)
            Others(onTest, onReplace)
        },
    )
}

@Composable
private fun ColumnScope.Controls(
    isSending: Boolean,
    delivery: Delivery?,
    onSendClipboard: () -> Unit,
    onReplace: () -> Unit,
) {
    val middle = Modifier.align(Alignment.CenterHorizontally)
    if (delivery is Delivery.Failed) {
        ProblemWith(delivery)
        if (delivery.problem.needsPairing) {
            BlockButton(stringResource(R.string.pair_again), onClick = onReplace)
        } else {
            SendClipboard(middle, onSendClipboard)
        }
    } else {
        Spacer(Modifier.weight(1f))
        SendClipboard(middle, onSendClipboard)
        Box(middle.widthIn(max = 420.dp), contentAlignment = Alignment.TopCenter) {
            // Keeps its place while sending, so that nothing jumps.
            val usage = if (isSending) Modifier.alpha(0f).clearAndSetSemantics {} else Modifier
            Words(stringResource(R.string.paired_usage), usage, align = TextAlign.Center)
            if (isSending) Words(stringResource(R.string.sending), size = Size.BUTTON)
        }
    }
    Spacer(Modifier.weight(1f))
}

@Composable
private fun SendClipboard(modifier: Modifier, onClick: () -> Unit) = BlockButton(
    stringResource(R.string.send_clipboard),
    modifier.widthIn(max = 300.dp),
    isRound = true,
    onClick = onClick,
)

// Two buttons that go under each other when large text does not fit beside.
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Others(onTest: () -> Unit, onReplace: () -> Unit) =
    FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
        QuietButton(stringResource(R.string.paired_test), onTest)
        QuietButton(stringResource(R.string.paired_replace), onReplace)
    }
