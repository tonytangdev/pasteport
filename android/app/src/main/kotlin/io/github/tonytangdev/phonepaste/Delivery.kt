package io.github.tonytangdev.phonepaste

/** What became of something sent to the computer. */
sealed interface Delivery {
    data object Opened : Delivery

    data object Copied : Delivery

    data class Failed(val problem: Problem) : Delivery

    /** What happened, in a few words. */
    val title: String
        get() = when (this) {
            Opened -> "Opened on your computer"
            Copied -> "Copied to your computer"
            is Failed -> problem.title
        }

    /** What to do about it; empty when there is nothing to do. */
    val advice: String
        get() = if (this is Failed) problem.advice else ""

    /** Everything the person who sent it has to know, as one text. */
    val message: String
        get() = if (advice.isEmpty()) title else "$title. $advice"

    val whereabouts: Whereabouts
        get() = if (this is Failed) problem.whereabouts else Whereabouts.AT_THE_COMPUTER
}

/** Where something is that was sent. */
enum class Whereabouts {
    /** The computer has nothing of it, so it is safe to send again. */
    HERE,

    /** It may have arrived. */
    UNKNOWN,
    AT_THE_COMPUTER,
}

/**
 * Why something was not opened or copied. With [needsPairing], sending again
 * is pointless until the phone has been paired.
 */
enum class Problem(
    internal val title: String,
    internal val advice: String = "",
    internal val whereabouts: Whereabouts = Whereabouts.HERE,
    val needsPairing: Boolean = false,
) {
    NOT_PAIRED(
        "Not paired with a computer yet",
        "Open PhonePaste and pair it with your computer first",
        needsPairing = true,
    ),
    NOTHING_TO_SEND("Nothing to send"),
    OUT_OF_REACH(
        "Could not reach your computer",
        "Is PhonePaste running there, on the same Wi-Fi or with Tailscale on both?",
    ),

    /** What answered is not the paired computer. */
    SOMEONE_ELSE(
        "Nothing was sent",
        "What answered is not the computer you paired with. Pair with your computer again",
        needsPairing = true,
    ),
    CUT_OFF("The connection broke", "Check on your computer whether it arrived", Whereabouts.UNKNOWN),

    /** The computer has removed this phone. */
    FORGOTTEN("Your computer no longer knows this phone", "Pair with it again", needsPairing = true),
    UNUSABLE("Your computer received it but could not use it", whereabouts = Whereabouts.AT_THE_COMPUTER),
}
