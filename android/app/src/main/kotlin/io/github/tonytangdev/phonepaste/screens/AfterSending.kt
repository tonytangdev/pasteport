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

private const val BEFORE_LEAVING_MILLIS = 50L

/** Where the paper is, which first has to be drawn where it starts before it can move. */
@Composable
internal fun parcelNow(isSending: Boolean, delivery: Delivery?): ParcelPlace? {
    var hasLeft by remember { mutableStateOf(false) }
    LaunchedEffect(isSending) {
        if (isSending) delay(BEFORE_LEAVING_MILLIS)
        hasLeft = isSending
    }
    return when {
        !isSending -> delivery?.let(::parcelAfter)
        hasLeft -> ParcelPlace.ON_ITS_WAY
        else -> ParcelPlace.LEAVING
    }
}

/** What the computer's block says: its name, or what became of what it was sent. */
@Composable
internal fun ComputerAfter(computer: String, delivery: Delivery?) = AnimatedContent(
    targetState = delivery,
    // Text that fades over other text cannot be read. This also gives the
    // paper time to get there before the computer says so.
    transitionSpec = {
        fadeIn(tween(200, delayMillis = 250)) togetherWith fadeOut(tween(150)) using SizeTransform(false)
    },
    contentKey = { it?.takeIf { sent -> sent.whereabouts == Whereabouts.AT_THE_COMPUTER } to lookAfter(it) },
    label = "computer",
) { shown ->
    Column(verticalArrangement = Arrangement.spacedBy(6.dp * LocalRoom.current.scale)) {
        if (shown?.whereabouts == Whereabouts.AT_THE_COMPUTER) {
            Mark(isDone = shown !is Delivery.Failed)
            Words(shown.title, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, Size.TITLE)
            Words(computer)
        } else {
            val isWrong = lookAfter(shown) == ComputerLook.WRONG
            Words(stringResource(if (isWrong) R.string.not_your_computer else R.string.paired_with))
            Words(computer, size = Size.NAME)
        }
    }
}

@Composable
private fun Mark(isDone: Boolean) = Image(
    painterResource(if (isDone) R.drawable.ic_done else R.drawable.ic_problem),
    contentDescription = null,
    modifier = Modifier.size(36.dp * LocalRoom.current.scale),
)

/** What went wrong, where the parcel still is. */
@Composable
internal fun ProblemWith(delivery: Delivery) {
    val aloud = Modifier.semantics { liveRegion = LiveRegionMode.Polite }
    if (delivery.whereabouts != Whereabouts.AT_THE_COMPUTER) Words(delivery.title, aloud, Size.TITLE)
    if (delivery.advice.isNotEmpty()) Words(delivery.advice, aloud)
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
