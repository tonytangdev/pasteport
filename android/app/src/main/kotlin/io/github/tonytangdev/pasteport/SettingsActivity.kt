package io.github.tonytangdev.pasteport

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.text.InputType
import android.util.TypedValue
import android.view.View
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
        askToShowNotifications()
        ReceiveService.start(this)

        val address = EditText(this).apply {
            setHint(R.string.settings_address_hint)
            setText(settings.computerAddress)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            imeOptions = EditorInfo.IME_ACTION_DONE
            setSingleLine()
        }
        val result = paragraph(BODY_TEXT_SP)
        val save = Button(this).apply {
            setText(R.string.settings_save_and_test)
            setOnClickListener {
                settings.computerAddress = address.text.toString()
                isEnabled = false
                result.setText(R.string.settings_sending)
                thread {
                    val delivery = sendToComputer(settings.computerAddress, "Hello from pasteport")
                    runOnUiThread {
                        result.text = delivery.message
                        isEnabled = true
                    }
                }
            }
        }
        val explanation = paragraph(BODY_TEXT_SP).apply { setText(R.string.settings_explanation) }
        val usage = paragraph(SMALL_TEXT_SP).apply { setText(R.string.settings_usage) }

        setContentView(column(explanation, address, save, result, usage))
    }

    private fun askToShowNotifications() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
        }
    }

    private fun paragraph(sizeSp: Float): TextView = TextView(this).apply {
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sizeSp)
    }

    private fun column(vararg views: View): LinearLayout {
        val edge = dp(EDGE_DP)
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            // Keeps the content clear of the status and navigation bars.
            fitsSystemWindows = true
            setPadding(edge, edge, edge, edge)
        }
        for (view in views) {
            column.addView(
                view,
                LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT,
                    LinearLayout.LayoutParams.WRAP_CONTENT,
                ).apply { bottomMargin = dp(GAP_DP) },
            )
        }
        return column
    }

    private fun dp(value: Int): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value.toFloat(), resources.displayMetrics).toInt()

    private companion object {
        const val BODY_TEXT_SP = 16f
        const val SMALL_TEXT_SP = 14f
        const val EDGE_DP = 24
        const val GAP_DP = 16
    }
}
