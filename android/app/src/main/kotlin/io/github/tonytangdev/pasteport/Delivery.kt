package io.github.tonytangdev.pasteport

/** What became of something sent to the computer. */
sealed interface Delivery {
    data object Opened : Delivery

    data object Copied : Delivery

    /** [reason] is shown to the sender as it is. */
    data class Failed(val reason: String) : Delivery

    /** One line to show the person who sent it. */
    val message: String
        get() = when (this) {
            Opened -> "Opened on your computer"
            Copied -> "Copied to your computer"
            is Failed -> reason
        }
}
