package io.github.tonytangdev.phonepaste

import android.app.Activity
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.SystemClock
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.github.tonytangdev.phonepaste.screens.SendCard
import kotlinx.coroutines.delay
import kotlin.concurrent.thread

/**
 * Sends one thing to the computer, says what happened on a card, and disappears.
 *
 * Started from the share sheet with the shared text, or from the Quick
 * Settings tile to send the clipboard.
 */
class SendActivity : ComponentActivity() {
    private var sent = false
    private var delivery by mutableStateOf<Delivery?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        val computer = Settings(this).computer?.name ?: getString(R.string.your_computer)
        setContent {
            SendCard(computer, delivery, onPair = ::pair, onDone = ::finish)
            LaunchedEffect(delivery) {
                // A failure stays until it is dismissed: it says what to do about it.
                if (delivery == null || delivery is Delivery.Failed) return@LaunchedEffect
                delay(TIME_TO_READ_MILLIS)
                finish()
            }
        }
        if (intent.action == Intent.ACTION_SEND) {
            send(intent.getStringExtra(Intent.EXTRA_TEXT).orEmpty())
        }
        // Otherwise the clipboard is wanted, which Android only lets an app
        // read once its window has focus: see onWindowFocusChanged.
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus && intent.action == ACTION_SEND_CLIPBOARD) {
            send(clipboardText())
        }
    }

    private fun send(content: String) {
        if (sent) return
        sent = true
        val appContext = applicationContext
        thread {
            val settings = Settings(appContext)
            val outcome = sendVisibly {
                sendToComputer(settings.computer, content, settings.encryption, DiscoveryService(appContext))
            }
            runOnUiThread {
                delivery = outcome
                // Whoever put the card away early still has to know how it went.
                if (isFinishing || isDestroyed) Toast.makeText(appContext, outcome.message, Toast.LENGTH_LONG).show()
            }
        }
    }

    private fun pair() {
        startActivity(SettingsActivity.pairIntent(this))
        finish()
    }

    companion object {
        const val ACTION_SEND_CLIPBOARD = "io.github.tonytangdev.phonepaste.action.SEND_CLIPBOARD"
        private const val TIME_TO_READ_MILLIS = 1600L

        fun clipboardIntent(context: Context): Intent = Intent(context, SendActivity::class.java)
            .setAction(ACTION_SEND_CLIPBOARD)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
}

/**
 * Takes long enough for the person to see it. A computer nearby answers before
 * anybody could see that something was sent.
 */
internal fun sendVisibly(send: () -> Delivery): Delivery {
    val start = SystemClock.elapsedRealtime()
    val delivery = send()
    val rest = LEAST_JOURNEY_MILLIS - (SystemClock.elapsedRealtime() - start)
    if (rest > 0) Thread.sleep(rest)
    return delivery
}

private const val LEAST_JOURNEY_MILLIS = 800L

/** Works only while the window has focus. */
internal fun Activity.clipboardText(): String {
    val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
    val item = clipboard.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)
    return item?.coerceToText(this)?.toString().orEmpty()
}
