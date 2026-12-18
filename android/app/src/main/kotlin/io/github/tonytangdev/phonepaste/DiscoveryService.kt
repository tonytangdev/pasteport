package io.github.tonytangdev.phonepaste

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import java.net.Inet4Address
import java.net.InetAddress
import java.net.InetSocketAddress
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit

/** A computer in sight; [isAdding] while it waits for a new device. */
class Sighting(val name: String, val address: InetSocketAddress, val isAdding: Boolean)

/** The networks Android is on: finding computers there, and being found by them. */
class DiscoveryService(context: Context) : Neighbourhood {
    private val discovery = context.getSystemService(NsdManager::class.java)
    private val connectivity = context.getSystemService(ConnectivityManager::class.java)
    private val settings = Settings(context)

    override var lastAddress: InetSocketAddress? by settings::lastAddress
    override var computersAddress: InetSocketAddress? by settings::tailscaleAddress

    override val isOnLocalNetwork: Boolean
        get() = networks().any { (_, network) ->
            // A VPN also says what it runs over.
            !network.hasTransport(NetworkCapabilities.TRANSPORT_VPN) && LOCAL.any(network::hasTransport)
        }

    // Only a VPN's, since mobile networks also use the addresses Tailscale does.
    override val ownAddresses: List<InetAddress>
        get() = networks().filter { (_, network) -> network.hasTransport(NetworkCapabilities.TRANSPORT_VPN) }
            .flatMap { (network, _) -> connectivity.getLinkProperties(network)?.linkAddresses.orEmpty() }
            .map { it.address }

    // Its replacement reports changes over time, and this has to know now.
    @Suppress("DEPRECATION")
    private fun networks(): List<Pair<Network, NetworkCapabilities>> = connectivity.allNetworks.mapNotNull { network ->
        connectivity.getNetworkCapabilities(network)?.let { network to it }
    }

    override fun find(identifier: String, patienceMillis: Int): InetSocketAddress? {
        val found = LinkedBlockingQueue<InetSocketAddress>()
        val search = look(only = identifier) { found += it.address }
        return search.use { found.poll(patienceMillis.toLong(), TimeUnit.MILLISECONDS) }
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
        const val TYPE = "_phonepaste._tcp"
        val LOCAL = listOf(NetworkCapabilities.TRANSPORT_WIFI, NetworkCapabilities.TRANSPORT_ETHERNET)
        const val MOST_TRIES = 5
    }
}
