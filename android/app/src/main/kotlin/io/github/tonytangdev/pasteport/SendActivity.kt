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
        val address = Settings(this).computerAddress
        val appContext = applicationContext
        thread {
            val delivery = sendToComputer(address, content)
            runOnUiThread {
                Toast.makeText(appContext, delivery.message, Toast.LENGTH_SHORT).show()
                finish()
            }
        }
    }

    /** How the Quick Settings tile asks for the clipboard to be sent. */
    companion object {
        /** Marks an intent that asks for the clipboard, not shared text, to be sent. */
        const val ACTION_SEND_CLIPBOARD = "io.github.tonytangdev.pasteport.action.SEND_CLIPBOARD"

        /** An intent that sends the clipboard to the computer. */
        fun clipboardIntent(context: Context): Intent = Intent(context, SendActivity::class.java)
            .setAction(ACTION_SEND_CLIPBOARD)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
}
