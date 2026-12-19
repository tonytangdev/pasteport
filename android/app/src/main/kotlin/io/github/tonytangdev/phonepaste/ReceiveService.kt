package io.github.tonytangdev.phonepaste

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PersistableBundle
import androidx.core.net.toUri
import java.io.IOException
import java.util.concurrent.ExecutionException
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import java.util.concurrent.atomic.AtomicInteger
import javax.net.ssl.SSLServerSocket
import kotlin.concurrent.thread

/**
 * Keeps the phone listening for the computer. Android only lets an app stay
 * reachable in the background while it shows a permanent notification, which
 * is why this is a foreground service.
 */
class ReceiveService :
    Service(),
    Phone {
    private val mainThread = Handler(Looper.getMainLooper())
    private val arrivalIds = AtomicInteger(FIRST_ARRIVAL_ID)
    private var listening: SSLServerSocket? = null
    private var presence: AutoCloseable? = null

    override fun onCreate() {
        super.onCreate()
        val notifications = getSystemService(NotificationManager::class.java)
        notifications.createNotificationChannel(
            NotificationChannel(
                LISTENING_CHANNEL,
                getString(R.string.channel_listening),
                NotificationManager.IMPORTANCE_MIN,
            ),
        )
        notifications.createNotificationChannel(
            NotificationChannel(
                ARRIVALS_CHANNEL,
                getString(R.string.from_your_computer),
                NotificationManager.IMPORTANCE_HIGH,
            ),
        )

        val listeningNotice = Notification.Builder(this, LISTENING_CHANNEL)
            .setSmallIcon(R.drawable.ic_phonepaste)
            .setColor(getColor(R.color.brand))
            .setContentTitle(getString(R.string.listening_for_your_computer))
            .setOngoing(true)
            .build()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(LISTENING_ID, listeningNotice, ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
        } else {
            startForeground(LISTENING_ID, listeningNotice)
        }

        thread(name = "phonepaste-listener") {
            try {
                val socket = Settings(this).encryption.listen(DEVICE_PORT)
                listening = socket
                Receiver(this, DiscoveryService(this)) { Settings(this).computer }.serve(socket)
            } catch (_: IOException) {
                // The port is taken; nothing can arrive, so stop pretending to listen.
                stopSelf()
            }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val settings = Settings(this)
        // Only a paired phone has a computer that looks for it.
        if (presence == null && settings.computer != null) {
            val discovery = DiscoveryService(this)
            presence = discovery.announce(settings.me(settings.encryption, discovery).identifier)
        }
        return START_STICKY
    }

    override fun onDestroy() {
        presence?.close()
        listening?.close()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun copy(text: String): Boolean {
        val clip = ClipData.newPlainText(getString(R.string.from_your_computer), text).apply {
            // Often a password or a code: keep it out of the clipboard preview.
            description.extras = PersistableBundle().apply { putBoolean(EXTRA_IS_SENSITIVE, true) }
        }
        val copying = FutureTask {
            (getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(clip)
        }
        mainThread.post(copying)
        try {
            copying.get(COPY_PATIENCE_MILLIS, TimeUnit.MILLISECONDS)
        } catch (_: ExecutionException) {
            // Android refuses some texts, such as one too large to hand over.
            return false
        } catch (_: TimeoutException) {
            copying.cancel(false)
            return false
        }
        announce(
            Notification.Builder(this, ARRIVALS_CHANNEL)
                .setContentTitle(getString(R.string.copied_from_your_computer))
                .setTimeoutAfter(COPIED_NOTICE_MILLIS),
        )
        return true
    }

    override fun offerLink(link: WebLink): Boolean {
        // Without its notification the link would be lost without a word.
        if (!getSystemService(NotificationManager::class.java).areNotificationsEnabled()) return false
        val open = PendingIntent.getActivity(
            this,
            arrivalIds.get(),
            Intent(
                Intent.ACTION_VIEW,
                link.address.toUri().normalizeScheme(),
            ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        announce(
            Notification.Builder(this, ARRIVALS_CHANNEL)
                .setContentTitle(getString(R.string.link_from_your_computer))
                .setContentText(link.site)
                .setContentIntent(open)
                .setAutoCancel(true),
        )
        return true
    }

    private fun announce(notice: Notification.Builder) {
        getSystemService(NotificationManager::class.java)
            .notify(
                arrivalIds.getAndIncrement(),
                notice.setSmallIcon(R.drawable.ic_phonepaste).setColor(getColor(R.color.brand)).build(),
            )
    }

    companion object {
        private const val LISTENING_CHANNEL = "listening"
        private const val ARRIVALS_CHANNEL = "arrivals"
        private const val LISTENING_ID = 1
        private const val FIRST_ARRIVAL_ID = 100

        /** Shorter than the computer waits for the reply. */
        private const val COPY_PATIENCE_MILLIS = 2000L
        private const val COPIED_NOTICE_MILLIS = 4000L
        private const val EXTRA_IS_SENSITIVE = "android.content.extra.IS_SENSITIVE"

        /** Safe to call when already listening. */
        fun start(context: Context) {
            context.startForegroundService(Intent(context, ReceiveService::class.java))
        }
    }
}
