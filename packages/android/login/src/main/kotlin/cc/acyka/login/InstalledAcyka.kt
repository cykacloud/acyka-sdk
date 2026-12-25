package cc.acyka.login

import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import java.security.MessageDigest

/**
 * The Acyka app on this phone, when it is really Acyka and new enough to be asked.
 *
 * A package name proves nothing by itself: where Acyka is not installed, anybody
 * can publish something under its name. So the certificate is checked, and a
 * phone with an impostor goes to the browser like a phone with nothing.
 */
internal object InstalledAcyka {
    private const val PACKAGE = "cc.acyka.app"
    private const val CERTIFICATE = "51ECA0D8496C510E40A5319F0C19C40D1D0F2210574B4EEE9EDA9A9E04C5CCD4"

    fun opening(context: Context, address: Uri): Intent? {
        val opening = Intent(Intent.ACTION_VIEW, address).setPackage(PACKAGE)
        val packages = context.packageManager
        // an Acyka from before this was possible does not answer the address
        if (packages.resolveActivity(opening, PackageManager.MATCH_DEFAULT_ONLY) == null) return null
        return opening.takeIf { signed(packages) }
    }

    private fun signed(packages: PackageManager): Boolean = runCatching {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            val expected = CERTIFICATE.chunked(2).map { it.toInt(16).toByte() }.toByteArray()
            return packages.hasSigningCertificate(PACKAGE, expected, PackageManager.CERT_INPUT_SHA256)
        }
        @Suppress("DEPRECATION")
        val signatures = packages.getPackageInfo(PACKAGE, PackageManager.GET_SIGNATURES).signatures.orEmpty()
        val only = signatures.singleOrNull() ?: return false
        MessageDigest.getInstance("SHA-256").digest(only.toByteArray()).joinToString("") { "%02X".format(it) } == CERTIFICATE
    }.getOrDefault(false)
}
