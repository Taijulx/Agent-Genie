package com.taijul.agentgenie

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.util.Log

/**
 * Permission check and 16 kHz mono PCM stub for microphone capture.
 *
 * Not wired into Rust yet; microphone capture stays off until permission is
 * granted and a foreground service of type "microphone" is active.
 */
object AudioCaptureHelper {

    private const val TAG = "AgentGenie"
    private const val SAMPLE_RATE = 16000
    private const val CHANNEL = AudioFormat.CHANNEL_IN_MONO
    private const val ENCODING = AudioFormat.ENCODING_PCM_16BIT

    fun hasRecordAudioPermission(context: Context): Boolean {
        val granted = context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) ==
            PackageManager.PERMISSION_GRANTED
        Log.d(TAG, "hasRecordAudioPermission -> $granted")
        return granted
    }

    /** Minimal AudioRecord wrapper for future Rust FFI. */
    class PcmRecorder {
        private var record: AudioRecord? = null

        fun start(): Boolean {
            if (!hasRecordAudioPermission(AppContextHolder.require())) return false
            val minBuffer = AudioRecord.getMinBufferSize(SAMPLE_RATE, CHANNEL, ENCODING)
            if (minBuffer <= 0) {
                Log.e(TAG, "AudioRecord.getMinBufferSize returned $minBuffer")
                return false
            }
            val created = AudioRecord(
                MediaRecorder.AudioSource.MIC,
                SAMPLE_RATE,
                CHANNEL,
                ENCODING,
                minBuffer * 2
            )
            if (created.state != AudioRecord.STATE_INITIALIZED) {
                Log.e(TAG, "AudioRecord failed to initialize")
                return false
            }
            record = created
            created.startRecording()
            Log.i(TAG, "PcmRecorder started: ${SAMPLE_RATE}Hz mono PCM16")
            return true
        }

        fun read(buffer: ShortArray): Int = record?.read(buffer, 0, buffer.size) ?: -1

        fun stop() {
            record?.let {
                try {
                    it.stop()
                } finally {
                    it.release()
                }
            }
            record = null
            Log.i(TAG, "PcmRecorder stopped")
        }
    }

    /** Set once from the Tauri Activity so helpers can check permissions. */
    object AppContextHolder {
        @Volatile
        private var context: Context? = null

        fun set(context: Context) {
            this.context = context.applicationContext
        }

        fun require(): Context =
            context ?: error("Agent Genie application context is not set")
    }
}
