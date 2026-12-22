package com.taijul.agentgenie

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.util.Log
import android.view.accessibility.AccessibilityManager

/**
 * Static helpers Rust can call later through JNI (Tauri Android plugin or
 * direct JNI). None of these enable acting yet; they only report status and
 * open system settings pages.
 */
object AgentGenieBridge {

    private const val TAG = "AgentGenie"

    @JvmStatic
    fun isAccessibilityEnabled(context: Context): Boolean {
        val manager = context.getSystemService(Context.ACCESSIBILITY_SERVICE) as? AccessibilityManager
        val enabled = manager?.isEnabled == true &&
            Settings.Secure.getString(
                context.contentResolver,
                Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES
            )?.contains(context.packageName) == true
        Log.d(TAG, "isAccessibilityEnabled -> $enabled")
        return enabled
    }

    @JvmStatic
    fun openAccessibilitySettings(context: Context) {
        Log.i(TAG, "Opening accessibility settings")
        val intent = Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(intent)
    }

    @JvmStatic
    fun hasOverlayPermission(context: Context): Boolean {
        val granted = Build.VERSION.SDK_INT < Build.VERSION_CODES.M ||
            Settings.canDrawOverlays(context)
        Log.d(TAG, "hasOverlayPermission -> $granted")
        return granted
    }

    @JvmStatic
    fun openOverlaySettings(context: Context) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.M) return
        Log.i(TAG, "Opening overlay permission settings")
        val intent = Intent(
            Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
            Uri.parse("package:${context.packageName}")
        ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(intent)
    }

    @JvmStatic
    fun getAndroidApiLevel(): Int = Build.VERSION.SDK_INT

    @JvmStatic
    fun getVersionName(context: Context): String =
        try {
            @Suppress("DEPRECATION")
            context.packageManager.getPackageInfo(context.packageName, 0).versionName ?: "unknown"
        } catch (e: Exception) {
            Log.w(TAG, "getVersionName failed", e)
            "unknown"
        }

    @JvmStatic
    fun getDeviceInfo(): String =
        "${Build.MANUFACTURER} ${Build.MODEL} (API ${Build.VERSION.SDK_INT})"
}
