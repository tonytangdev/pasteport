package io.github.tonytangdev.pasteport.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.github.tonytangdev.pasteport.Delivery
import io.github.tonytangdev.pasteport.Problem
import io.github.tonytangdev.pasteport.R
import io.github.tonytangdev.pasteport.Whereabouts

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
        parcel = if (isSending) ParcelPlace.ON_ITS_WAY else delivery?.let(::parcelAfter),
        computer = { ComputerAfter(computer, delivery) },
        device = {
            if (isSending) {
                Spacer(Modifier.weight(1f))
                Words(stringResource(R.string.sending), Modifier.fillMaxWidth(), Size.TITLE, align = TextAlign.Center)
                Spacer(Modifier.weight(1f))
            } else {
                Controls(delivery, onSendClipboard, onReplace)
                Others(onTest, onReplace)
            }
        },
    )
}

@Composable
internal fun ComputerAfter(computer: String, delivery: Delivery?) {
    if (delivery?.whereabouts == Whereabouts.AT_THE_COMPUTER) {
        Words(delivery.title, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, Size.TITLE)
        Words(computer)
    } else {
        val isWrong = lookAfter(delivery) == ComputerLook.WRONG
        Words(stringResource(if (isWrong) R.string.not_your_computer else R.string.paired_with))
        Words(computer, size = Size.NAME)
    }
}

/** What went wrong, where the parcel still is. */
@Composable
internal fun ProblemWith(delivery: Delivery) {
    val aloud = Modifier.semantics { liveRegion = LiveRegionMode.Polite }
    if (delivery.whereabouts != Whereabouts.AT_THE_COMPUTER) Words(delivery.title, aloud, Size.TITLE)
    if (delivery.advice.isNotEmpty()) Words(delivery.advice, aloud)
}

@Composable
private fun ColumnScope.Controls(delivery: Delivery?, onSendClipboard: () -> Unit, onReplace: () -> Unit) {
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
        Words(stringResource(R.string.paired_usage), middle.widthIn(max = 420.dp), align = TextAlign.Center)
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

internal fun fitAfter(delivery: Delivery?): Fit = when ((delivery as? Delivery.Failed)?.problem) {
    Problem.OUT_OF_REACH, Problem.SOMEONE_ELSE, Problem.CUT_OFF, Problem.NOT_PAIRED, Problem.FORGOTTEN -> Fit.APART
    Problem.NOTHING_TO_SEND, Problem.UNUSABLE, null -> Fit.PLUGGED_IN
}

internal fun lookAfter(delivery: Delivery?): ComputerLook = when ((delivery as? Delivery.Failed)?.problem) {
    Problem.OUT_OF_REACH, Problem.NOT_PAIRED -> ComputerLook.MISSING
    Problem.SOMEONE_ELSE -> ComputerLook.WRONG
    else -> ComputerLook.THERE
}

/** Null for what never was a parcel: an empty clipboard. */
internal fun parcelAfter(delivery: Delivery): ParcelPlace? = when {
    delivery == Delivery.Failed(Problem.NOTHING_TO_SEND) -> null
    delivery.whereabouts == Whereabouts.HERE -> ParcelPlace.HERE
    delivery.whereabouts == Whereabouts.UNKNOWN -> ParcelPlace.BETWEEN
    else -> ParcelPlace.AT_THE_COMPUTER
}
