package io.github.tonytangdev.pasteport

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.text.InputType
import android.util.TypedValue
import android.view.inputmethod.EditorInfo
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.concurrent.thread

/** The only screen: enter the computer's address and try it. */
class SettingsActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val settings = Settings(this)

        // Receiving from the computer shows notifications, and needs the listener running.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
        }
        ReceiveService.start(this)

        val explanation = TextView(this).apply {
            text = "Your computer's Tailscale name or address. pasteport must be running there."
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
        }
        val address = EditText(this).apply {
            hint = "100.x.y.z or computer-name"
            setText(settings.computerAddress)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            imeOptions = EditorInfo.IME_ACTION_DONE
            setSingleLine()
        }
        val result = TextView(this).apply {
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
        }
        val save = Button(this).apply {
            text = "Save and send a test"
            setOnClickListener {
                settings.computerAddress = address.text.toString()
                isEnabled = false
                result.text = "Sending…"
                thread {
                    val delivery = sendToComputer(settings.computerAddress, "Hello from pasteport")
                    runOnUiThread {
                        result.text = delivery.message
                        isEnabled = true
                    }
                }
            }
        }
        val usage = TextView(this).apply {
            text = "Then share a link or text from any app and pick pasteport, " +
                "or add the “Clipboard to computer” tile to Quick Settings. " +
                "What your computer sends back arrives here: text on the clipboard, links as a notification."
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        }

        val gap = dp(16)
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            // Keeps the content clear of the status and navigation bars.
            fitsSystemWindows = true
            setPadding(dp(24), dp(24), dp(24), dp(24))
        }
        for (view in listOf(explanation, address, save, result, usage)) {
            column.addView(
                view,
                LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT,
                    LinearLayout.LayoutParams.WRAP_CONTENT,
                ).apply { bottomMargin = gap },
            )
        }
        setContentView(column)
    }

    private fun dp(value: Int): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value.toFloat(), resources.displayMetrics).toInt()
}
