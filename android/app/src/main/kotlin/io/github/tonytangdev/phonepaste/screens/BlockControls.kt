package io.github.tonytangdev.phonepaste.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import io.github.tonytangdev.phonepaste.R

/** The main thing to do on a block. */
@Composable
internal fun BlockButton(
    label: String,
    modifier: Modifier = Modifier,
    spoken: String = label,
    isEnabled: Boolean = true,
    isRound: Boolean = false,
    onClick: () -> Unit,
) = Box(
    modifier
        .fillMaxWidth()
        .alpha(if (isEnabled) 1f else 0.7f)
        .clip(RoundedCornerShape(if (isRound) 40.dp else 18.dp))
        .background(Color.White)
        .clickable(enabled = isEnabled, role = Role.Button, onClick = onClick)
        .heightIn(min = 56.dp)
        .padding(horizontal = 16.dp, vertical = 14.dp),
    contentAlignment = Alignment.Center,
) {
    val aloud = Modifier.clearAndSetSemantics { contentDescription = spoken }
    Words(label, aloud, Size.BUTTON, color = OnButton, align = TextAlign.Center)
}

/** One of the other things to do there. */
@Composable
internal fun QuietButton(label: String, onClick: () -> Unit) = Box(
    Modifier
        .clip(RoundedCornerShape(8.dp))
        .clickable(role = Role.Button, onClick = onClick)
        .heightIn(min = 48.dp),
    contentAlignment = Alignment.Center,
) {
    Words(label, size = Size.LINK, style = TextStyle(textDecoration = TextDecoration.Underline))
}

/** Quiet buttons in a row, which go under each other when large text does not fit beside. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun QuietButtons(content: @Composable () -> Unit) =
    FlowRow(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) { content() }

/** Google Play wants the privacy policy within reach inside the app too. */
@Composable
internal fun PrivacyButton() {
    val browser = LocalUriHandler.current
    val address = stringResource(R.string.privacy_address)
    QuietButton(stringResource(R.string.privacy)) {
        try {
            browser.openUri(address)
        } catch (_: IllegalArgumentException) {
            // A phone without a browser has nowhere to show it, which is no reason to crash.
        }
    }
}

@Composable
internal fun AddressField(typed: String, hint: String, onType: (String) -> Unit, onDone: () -> Unit) = BasicTextField(
    value = typed,
    onValueChange = onType,
    modifier = Modifier.fillMaxWidth().semantics { contentDescription = hint },
    singleLine = true,
    textStyle = styleOf(Size.BODY).copy(color = OnField),
    cursorBrush = SolidColor(OnField),
    keyboardOptions = KeyboardOptions(
        autoCorrectEnabled = false,
        keyboardType = KeyboardType.Uri,
        imeAction = ImeAction.Go,
    ),
    keyboardActions = KeyboardActions(onGo = { onDone() }),
    decorationBox = { field ->
        Box(
            Modifier
                .background(Color.White, RoundedCornerShape(16.dp))
                .heightIn(min = 56.dp)
                .padding(horizontal = 18.dp, vertical = 14.dp),
            contentAlignment = Alignment.CenterStart,
        ) {
            if (typed.isEmpty()) Words(hint, color = OnField.copy(alpha = 0.65f))
            field()
        }
    },
)
