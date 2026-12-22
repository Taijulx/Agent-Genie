package com.taijul.agentgenie

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.os.Build
import android.os.IBinder
import android.util.Log

/**
 * Foreground service placeholder for MediaProjection screen capture.
 *
 * Android 14 (API 34) requires android:foregroundServiceType="mediaProjection"
 * on this service AND a call to startForeground() before creating the
 * MediaProjection virtual display. On Android 15+ a user consent intent
 * (MediaProjectionManager.createScreenCaptureIntent()) is also required each
 * time capture starts.
 *
 * Nothing is captured here yet; Abilities::see stays false in Rust.
 */
class ScreenCaptureService : Service() {

    companion object {
        private const val TAG = "AgentGenie"
        private const val CHANNEL_ID = "agent_genie_screen_capture"
        private const val NOTIFICATION_ID = 1001
    }

    override fun onCreate() {
        super.onCreate()
        Log.i(TAG, "ScreenCaptureService created (API ${Build.VERSION.SDK_INT})")
        createChannel()
        startForeground(NOTIFICATION_ID, buildNotification())
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        Log.d(TAG, "ScreenCaptureService onStartCommand - placeholder")
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        Log.i(TAG, "ScreenCaptureService destroyed")
        super.onDestroy()
    }

    private fun createChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID,
                "Screen capture",
                NotificationManager.IMPORTANCE_LOW
            )
            val manager = getSystemService(NotificationManager::class.java)
            manager.createNotificationChannel(channel)
        }
    }

    private fun buildNotification(): Notification {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL_ID)
                .setContentTitle("Agent Genie")
                .setContentText("Screen capture is available")
                .setSmallIcon(android.R.drawable.ic_menu_camera)
                .build()
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
                .setContentTitle("Agent Genie")
                .setContentText("Screen capture is available")
                .setSmallIcon(android.R.drawable.ic_menu_camera)
                .build()
        }
    }
}
