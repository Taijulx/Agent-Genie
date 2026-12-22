package com.taijul.agentgenie

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.graphics.Path
import android.os.Build
import android.util.Log
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo

/**
 * Stub accessibility service for future screen reading and input injection.
 *
 * Abilities stay NONE in Rust until this service is enabled by the user and
 * its tap/swipe/text methods are actually safe and tested.
 */
class AgentAccessibilityService : AccessibilityService() {

    companion object {
        private const val TAG = "AgentGenie"
        private var instance: AgentAccessibilityService? = null

        fun current(): AgentAccessibilityService? = instance
    }

    override fun onServiceConnected() {
        instance = this
        Log.i(TAG, "AgentAccessibilityService connected (API ${Build.VERSION.SDK_INT})")
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        if (event == null) return
        Log.d(TAG, "Accessibility event: ${event.eventType} from ${event.packageName}")
    }

    override fun onInterrupt() {
        Log.d(TAG, "AgentAccessibilityService interrupted")
    }

    override fun onDestroy() {
        instance = null
        Log.i(TAG, "AgentAccessibilityService destroyed")
        super.onDestroy()
    }

    /** Stub: dispatch a single tap gesture at screen coordinates. */
    fun performTap(x: Float, y: Float): Boolean {
        Log.d(TAG, "performTap($x, $y) - stub")
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.N) return false
        val path = Path().apply { moveTo(x, y) }
        val gesture = GestureDescription.Builder()
            .addStroke(GestureDescription.StrokeDescription(path, 0, 50))
            .build()
        return dispatchGesture(gesture, null, null)
    }

    /** Stub: dispatch a swipe gesture over durationMs milliseconds. */
    fun performSwipe(
        startX: Float,
        startY: Float,
        endX: Float,
        endY: Float,
        durationMs: Long
    ): Boolean {
        Log.d(TAG, "performSwipe($startX, $startY -> $endX, $endY, ${durationMs}ms) - stub")
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.N) return false
        val path = Path().apply {
            moveTo(startX, startY)
            lineTo(endX, endY)
        }
        val gesture = GestureDescription.Builder()
            .addStroke(GestureDescription.StrokeDescription(path, 0, durationMs.coerceAtLeast(1)))
            .build()
        return dispatchGesture(gesture, null, null)
    }

    /** Stub: read visible text from the current window hierarchy. */
    fun readScreenText(): String {
        val root: AccessibilityNodeInfo? = rootInActiveWindow
        val text = root?.let { collectText(it, StringBuilder()) }?.toString().orEmpty()
        Log.d(TAG, "readScreenText() -> ${text.length} chars - stub")
        return text
    }

    private fun collectText(node: AccessibilityNodeInfo, out: StringBuilder): StringBuilder {
        node.text?.let { out.append(it).append('\n') }
        for (i in 0 until node.childCount) {
            node.getChild(i)?.let { collectText(it, out) }
        }
        return out
    }
}
