package io.github.tonytangdev.phonepaste.screens

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import io.github.tonytangdev.phonepaste.R

private val Bold = TextStyle(fontWeight = FontWeight.Bold)

/**
 * Shows the computers in sight and, while there are none, how to set one up.
 * [typed] is null until the person asks to type.
 */
@Composable
internal fun LookingScreen(
    computers: List<String>,
    problem: String?,
    typed: String?,
    onPick: (String) -> Unit,
    onType: (String?) -> Unit,
    onConnect: () -> Unit,
    onSendLink: () -> Unit,
    onCancel: (() -> Unit)?,
) {
    val isTyping = typed != null
    Plug(
        fit = Fit.APART,
        look = if (computers.isEmpty()) ComputerLook.MISSING else ComputerLook.THERE,
        computer = {
            if (computers.isEmpty()) {
                Words(
                    stringResource(if (isTyping) R.string.pair_still_looking else R.string.pair_looking),
                    size = Size.NAME,
                )
                if (!isTyping) {
                    Words(stringResource(R.string.pair_get_it_at))
                    // Large text needs a place to wrap.
                    val download = stringResource(R.string.pair_download).replace("/", "/\u200B")
                    Words(download, size = Size.LEAD, style = Bold)
                }
            } else {
                Found(computers, onPick)
            }
        },
        device = {
            if (problem != null) {
                Words(problem, Modifier.semantics { liveRegion = LiveRegionMode.Assertive }, Size.LEAD)
            }
            if (typed !=
                null
            ) {
                Typing(typed, onType, onConnect)
            } else {
                Explanation(computers.size, isNew = problem == null, onSendLink)
            }
            Spacer(Modifier.weight(1f))
            Row {
                if (isTyping) {
                    QuietButton(stringResource(R.string.pair_back)) { onType(null) }
                } else {
                    QuietButton(stringResource(R.string.pair_not_showing)) { onType("") }
                }
                Spacer(Modifier.weight(1f))
                if (onCancel != null) QuietButton(stringResource(R.string.pair_cancel), onCancel)
            }
        },
    )
}

@Composable
private fun Found(computers: List<String>, onPick: (String) -> Unit) {
    Words(stringResource(R.string.pair_found))
    computers.forEach { name ->
        Words(name, size = Size.NAME)
        BlockButton(
            stringResource(R.string.pair),
            Modifier.padding(bottom = 8.dp).widthIn(max = 180.dp),
            spoken = stringResource(R.string.pair_with, name),
        ) { onPick(name) }
    }
}

@Composable
private fun Explanation(found: Int, isNew: Boolean, onSendLink: () -> Unit) {
    if (found == 0) {
        Words(stringResource(R.string.pair_get_it), size = Size.LEAD)
        BlockButton(stringResource(R.string.pair_send_link), onClick = onSendLink)
        Words(stringResource(R.string.pair_open_it), size = Size.LEAD)
        Words(stringResource(R.string.pair_how))
        Words(stringResource(R.string.pair_same_wifi))
    } else {
        if (isNew) {
            Words(
                stringResource(
                    if (found ==
                        1
                    ) {
                        R.string.pair_is_this_it
                    } else {
                        R.string.pair_which_one
                    },
                ),
                size = Size.LEAD,
            )
        }
        Words(stringResource(R.string.pair_next))
    }
}

@Composable
private fun Typing(typed: String, onType: (String) -> Unit, onConnect: () -> Unit) {
    Words(stringResource(R.string.pair_not_showing_title), size = Size.TITLE)
    Words(stringResource(R.string.pair_by_address))
    AddressField(typed, stringResource(R.string.pair_address), onType, onConnect)
    BlockButton(stringResource(R.string.pair_connect), isEnabled = typed.isNotEmpty(), onClick = onConnect)
}

@Composable
internal fun ConnectingScreen() = Plug(
    fit = Fit.APART,
    computer = { Words(stringResource(R.string.pair_connecting), size = Size.NAME) },
    device = { Words(stringResource(R.string.pair_next), size = Size.LEAD) },
)

@Composable
internal fun CompareScreen(computer: String, code: String, onSame: () -> Unit, onDifferent: () -> Unit) = Plug(
    fit = Fit.APART,
    code = code,
    computer = { Words(computer, size = Size.NAME) },
    device = {
        Words(stringResource(R.string.pair_compare, computer), size = Size.LEAD)
        Spacer(Modifier.weight(1f))
        // Alike on purpose: neither may be the one to tap without looking.
        BlockButton(stringResource(R.string.pair_same), onClick = onSame)
        BlockButton(stringResource(R.string.pair_different), onClick = onDifferent)
    },
)

@Composable
internal fun WaitingScreen(computer: String) = Plug(
    fit = Fit.HALFWAY,
    computer = {
        Words(stringResource(R.string.pair_waiting_for))
        Words(computer, size = Size.NAME)
    },
    device = {
        Words(stringResource(R.string.pair_waiting), size = Size.NAME)
        Words(stringResource(R.string.pair_waiting_how), size = Size.LEAD)
    },
)
