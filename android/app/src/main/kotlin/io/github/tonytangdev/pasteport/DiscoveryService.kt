package io.github.tonytangdev.pasteport

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import java.net.Inet4Address
import java.net.InetSocketAddress
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit

/** A computer in sight; [isAdding] while it waits for a new device. */
class Sighting(val name: String, val address: InetSocketAddress, val isAdding: Boolean)

/** Android's network service discovery: finding computers, and being found by them. */
class DiscoveryService(context: Context) : Neighbourhood {
    private val discovery = context.getSystemService(NsdManager::class.java)
    private val settings = Settings(context)

    override var lastAddress: InetSocketAddress? by settings::lastAddress

    override fun find(identifier: String): InetSocketAddress? {
        val found = LinkedBlockingQueue<InetSocketAddress>()
        val search = look(only = identifier) { found += it.address }
        return search.use { found.poll(PATIENCE_SECONDS, TimeUnit.SECONDS) }
    }

    /** Reports computers as they come into sight, on any thread, until closed. */
    fun look(only: String? = null, onSight: (Sighting) -> Unit): AutoCloseable {
        val search = object : NsdManager.DiscoveryListener {
            override fun onServiceFound(service: NsdServiceInfo) {
                if (only == null || service.serviceName == only) resolve(service, MOST_TRIES, onSight)
            }

            override fun onServiceLost(service: NsdServiceInfo) = Unit

            override fun onDiscoveryStarted(type: String) = Unit

            override fun onDiscoveryStopped(type: String) = Unit

            override fun onStartDiscoveryFailed(type: String, error: Int) = Unit

            override fun onStopDiscoveryFailed(type: String, error: Int) = Unit
        }
        discovery.discoverServices(TYPE, NsdManager.PROTOCOL_DNS_SD, search)
        return AutoCloseable { forgiving { discovery.stopServiceDiscovery(search) } }
    }

    // Its replacement needs Android 14, and this app runs on 10.
    @Suppress("DEPRECATION")
    internal fun resolve(service: NsdServiceInfo, tries: Int, onSight: (Sighting) -> Unit) {
        discovery.resolveService(
            service,
            object : NsdManager.ResolveListener {
                override fun onServiceResolved(resolved: NsdServiceInfo) {
                    // Computers listen on IPv4 only.
                    val host = resolved.host as? Inet4Address ?: return
                    val isAdding = resolved.attributes.containsKey("pair")
                    onSight(Sighting(resolved.serviceName, InetSocketAddress(host, resolved.port), isAdding))
                }

                override fun onResolveFailed(failed: NsdServiceInfo, error: Int) {
                    // Older Androids look up one at a time and turn the others away.
                    if (tries > 1) resolve(failed, tries - 1, onSight)
                }
            },
        )
    }

    /** Lets the computer find this phone under [identifier] until closed. */
    fun announce(identifier: String): AutoCloseable {
        val presence = object : NsdManager.RegistrationListener {
            override fun onServiceRegistered(service: NsdServiceInfo) = Unit

            override fun onRegistrationFailed(service: NsdServiceInfo, error: Int) = Unit

            override fun onServiceUnregistered(service: NsdServiceInfo) = Unit

            override fun onUnregistrationFailed(service: NsdServiceInfo, error: Int) = Unit
        }
        val service = NsdServiceInfo().apply {
            serviceName = identifier
            serviceType = TYPE
            port = DEVICE_PORT
        }
        discovery.registerService(service, NsdManager.PROTOCOL_DNS_SD, presence)
        return AutoCloseable { forgiving { discovery.unregisterService(presence) } }
    }

    /** Android throws when asked to end something that never got started. */
    private fun forgiving(end: () -> Unit) {
        try {
            end()
        } catch (_: IllegalArgumentException) {
            return
        }
    }

    private companion object {
        const val TYPE = "_pasteport._tcp"
        const val PATIENCE_SECONDS = 4L
        const val MOST_TRIES = 5
    }
}
