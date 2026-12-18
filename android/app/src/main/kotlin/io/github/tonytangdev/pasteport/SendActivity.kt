package io.github.tonytangdev.pasteport

import android.app.Activity
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.widget.Toast
import kotlin.concurrent.thread

/**
 * Sends one thing to the computer and disappears.
 *
 * Started from the share sheet with the shared text, or from the Quick
 * Settings tile to send the clipboard. It has no interface of its own: the
 * only thing the person sees is one line saying what happened.
 */
class SendActivity : Activity() {
    private var sent = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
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

    private fun clipboardText(): String {
        val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        val item = clipboard.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)
        return item?.coerceToText(this)?.toString().orEmpty()
    }

    private fun send(content: String) {
        if (sent) return
        sent = true
        val appContext = applicationContext
        thread {
            val settings = Settings(appContext)
            val delivery =
                sendToComputer(settings.computer, content, settings.encryption, DiscoveryService(appContext))
            runOnUiThread {
                Toast.makeText(appContext, delivery.message, Toast.LENGTH_SHORT).show()
                finish()
            }
        }
    }

    companion object {
        const val ACTION_SEND_CLIPBOARD = "io.github.tonytangdev.pasteport.action.SEND_CLIPBOARD"

        fun clipboardIntent(context: Context): Intent = Intent(context, SendActivity::class.java)
            .setAction(ACTION_SEND_CLIPBOARD)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
}
