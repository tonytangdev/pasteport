package io.github.tonytangdev.pasteport

import android.content.Context

/** The one thing the phone remembers: which computer to send to. */
class Settings(context: Context) {
    private val preferences = context.getSharedPreferences("pasteport", Context.MODE_PRIVATE)

    /** The computer as the person entered it: a tailnet name, an address, or a full link. Empty until set. */
    var computerAddress: String
        get() = preferences.getString(COMPUTER_ADDRESS, "") ?: ""
        set(value) = preferences.edit().putString(COMPUTER_ADDRESS, value.trim()).apply()

    private companion object {
        const val COMPUTER_ADDRESS = "computer_address"
    }
}
