package io.github.tonytangdev.phonepaste

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** Starts listening again after the phone restarts or the app is updated. */
class StartOnBootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED || intent.action == Intent.ACTION_MY_PACKAGE_REPLACED) {
            ReceiveService.start(context)
        }
    }
}
