package com.taijul.agentgenie

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.util.Log
import android.view.accessibility.AccessibilityManager

/**
 * Static helpers called from Rust through JNI.
 *
 * Rust obtains the application Context from ndk_context (initialized by
 * tao::ndk_glue::onCreate before main), attaches the current thread to the
 * JavaVM and calls these @JvmStatic methods. No generated Kotlin file needs
 * to be modified.
 *
 * Screen capture, gestures and audio capture are NOT enabled yet: Abilities
 * stays NONE in Rust until those paths are implemented and tested.
 *
 * Runtime permission requests (RECORD_AUDIO, POST_NOTIFICATIONS) need an
 * Activity for ActivityCompat.requestPermissions() plus an
 * onRequestPermissionsResult() callback. Until a Kotlin Activity hook is
 * added, Rust only *checks* permissions and opens the equivalent system
 * settings page via the open*Settings helpers below.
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
    fun hasRecordAudioPermission(context: Context): Boolean =
        AudioCaptureHelper.hasRecordAudioPermission(context)

    @JvmStatic
    fun hasNotificationPermission(context: Context): Boolean {
        val granted = Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
        Log.d(TAG, "hasNotificationPermission -> $granted")
        return granted
    }

    @JvmStatic
    fun openNotificationSettings(context: Context) {
        val action = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O)
            Settings.ACTION_APP_NOTIFICATION_SETTINGS
        else
            Settings.ACTION_APPLICATION_DETAILS_SETTINGS
        val intent = Intent(action).apply {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)
            } else {
                data = Uri.parse("package:${context.packageName}")
            }
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        Log.i(TAG, "Opening notification settings")
        context.startActivity(intent)
    }

    @JvmStatic
    fun openAppSettings(context: Context) {
        Log.i(TAG, "Opening app settings")
        val intent = Intent(
            Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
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
