package io.github.tonytangdev.pasteport

import android.app.Activity
import android.text.InputType
import android.util.TypedValue
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView

/** A screen that is one column of text and buttons. */
abstract class ColumnActivity : Activity() {
    protected fun text(content: String, sizeSp: Float): TextView = TextView(this).apply {
        text = content
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sizeSp)
    }

    protected fun button(label: String, onClick: () -> Unit): Button = Button(this).apply {
        text = label
        isAllCaps = false
        setOnClickListener { onClick() }
    }

    protected fun field(hintText: String): EditText = EditText(this).apply {
        hint = hintText
        isSingleLine = true
        inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
    }

    protected fun show(vararg views: View) {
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
        setContentView(column)
    }

    private fun dp(value: Int): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value.toFloat(), resources.displayMetrics).toInt()

    private companion object {
        const val EDGE_DP = 24
        const val GAP_DP = 16
    }
}
