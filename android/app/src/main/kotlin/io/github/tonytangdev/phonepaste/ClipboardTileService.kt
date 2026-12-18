package io.github.tonytangdev.phonepaste

import android.annotation.SuppressLint
import android.app.PendingIntent
import android.os.Build
import android.service.quicksettings.TileService

/** The Quick Settings tile: one tap sends the phone's clipboard to the computer. */
class ClipboardTileService : TileService() {
    override fun onClick() {
        // A tile cannot read the clipboard itself; only a focused window can.
        val intent = SendActivity.clipboardIntent(this)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startActivityAndCollapse(
                PendingIntent.getActivity(
                    this,
                    0,
                    intent,
                    PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
                ),
            )
        } else {
            // Before Android 14 this is the only way for a tile to open an activity.
            @Suppress("DEPRECATION")
            @SuppressLint("StartActivityAndCollapseDeprecated")
            startActivityAndCollapse(intent)
        }
    }
}
