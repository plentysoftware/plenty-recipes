package org.plentysoftware.recipes

import android.app.AlarmManager
import android.app.KeyguardManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Typeface
import android.media.AudioAttributes
import android.media.AudioManager
import android.media.MediaPlayer
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/**
 * Cooking timers, built on Plenty Clock's timers (from Fossify Clock). Each running timer is set with Android to
 * ring at its end, so it rings with the app closed and the screen off. While any run, a notification counts down.
 * They're kept on this phone only.
 */
object CookTimers {
    const val ACTION_DONE = "org.plentysoftware.recipes.TIMER_DONE"
    const val EXTRA_ID = "timer_id"
    const val CHANNEL = "timers"
    private const val NOTE_ID = 8101

    /**
     * [endsAt]: wall-clock ms it ends while running; [left]: ms left while paused; [recipeId]: the recipe it's for.
     * [endsElapsed] and [boot]: the same end on the phone's own running clock, which doesn't move when the time is
     * set or the network corrects it (a timer is minutes from when it started, not a time of day).
     */
    data class Timer(
        val id: String = UUID.randomUUID().toString(), val label: String, val total: Long, val endsAt: Long, val left: Long,
        val running: Boolean, val recipeId: String = "", val step: Int = -1, val rang: Boolean = false,
        val endsElapsed: Long = 0, val boot: Int = -1,
    )

    private fun boot(c: Context) = try {
        android.provider.Settings.Global.getInt(c.contentResolver, android.provider.Settings.Global.BOOT_COUNT)
    } catch (_: Exception) {
        -1
    }

    /** A running timer's end on the wall clock now (from the running clock when the phone hasn't restarted since). */
    fun endOf(c: Context, t: Timer): Long =
        if (t.endsElapsed > 0 && t.boot >= 0 && t.boot == boot(c)) System.currentTimeMillis() + (t.endsElapsed - android.os.SystemClock.elapsedRealtime())
        else t.endsAt

    /** Ending at [wallEnd]: both clocks set. */
    private fun ending(c: Context, t: Timer, wallEnd: Long) =
        t.copy(endsAt = wallEnd, endsElapsed = android.os.SystemClock.elapsedRealtime() + (wallEnd - System.currentTimeMillis()), boot = boot(c))

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_recipes_timers", Context.MODE_PRIVATE)
    private val listeners = ArrayList<() -> Unit>()
    fun onChange(l: () -> Unit) = synchronized(listeners) { listeners.add(l) }
    fun removeListener(l: () -> Unit) = synchronized(listeners) { listeners.remove(l) }
    private fun changed() = Handler(Looper.getMainLooper()).post { synchronized(listeners) { listeners.toList() }.forEach { it() } }

    fun all(c: Context): List<Timer> = try {
        val a = JSONArray(prefs(c).getString("list", "[]"))
        (0 until a.length()).map { i ->
            val o = a.getJSONObject(i)
            Timer(o.getString("id"), o.optString("label"), o.getLong("total"), o.optLong("endsAt"), o.optLong("left"), o.optBoolean("running"),
                o.optString("recipe"), o.optInt("step", -1), o.optBoolean("rang"), o.optLong("endsElapsed"), o.optInt("boot", -1))
        }
    } catch (_: Exception) {
        emptyList()
    }

    fun get(c: Context, id: String) = all(c).firstOrNull { it.id == id }

    private fun save(c: Context, list: List<Timer>) {
        prefs(c).edit().putString("list", JSONArray(list.map {
            JSONObject().put("id", it.id).put("label", it.label).put("total", it.total).put("endsAt", it.endsAt).put("left", it.left)
                .put("running", it.running).put("recipe", it.recipeId).put("step", it.step).put("rang", it.rang)
                .put("endsElapsed", it.endsElapsed).put("boot", it.boot)
        }).toString()).apply()
        reschedule(c)
        changed()
    }

    fun leftNow(c: Context, t: Timer, now: Long = System.currentTimeMillis()) = if (t.running) (endOf(c, t) - now).coerceAtLeast(0) else t.left

    fun start(c: Context, seconds: Int, label: String, recipeId: String = "", step: Int = -1): Timer {
        val ms = seconds * 1000L
        val t = ending(c, Timer(label = label, total = ms, endsAt = 0, left = ms, running = true, recipeId = recipeId, step = step), System.currentTimeMillis() + ms)
        save(c, all(c) + t)
        return t
    }

    fun pause(c: Context, id: String) = change(c, id) { it.copy(running = false, left = leftNow(c, it)) }
    fun resume(c: Context, id: String) = change(c, id) { ending(c, it.copy(running = true, rang = false), System.currentTimeMillis() + it.left) }
    fun addMinute(c: Context, id: String) = change(c, id) {
        if (it.running) ending(c, it.copy(total = it.total + 60_000), maxOf(endOf(c, it), System.currentTimeMillis()) + 60_000)
        else it.copy(left = it.left + 60_000, total = it.total + 60_000, rang = false)
    }

    fun remove(c: Context, id: String) {
        c.getSystemService(AlarmManager::class.java).cancel(pending(c, id))
        save(c, all(c).filterNot { it.id == id })
    }

    private fun change(c: Context, id: String, f: (Timer) -> Timer) = save(c, all(c).map { if (it.id == id) f(it) else it })

    /** After the time is set: each running timer's wall-clock end from its running-clock end (same restart only). */
    fun keepTime(c: Context) {
        val list = all(c)
        if (list.none { it.running }) return
        save(c, list.map { if (it.running) it.copy(endsAt = endOf(c, it)) else it })
    }

    /** Rang: stays on the list at 0, marked "Time's up", until it's stopped or given another minute. */
    fun finished(c: Context, id: String) = change(c, id) { it.copy(running = false, left = 0, rang = true) }

    fun reschedule(c: Context) {
        val am = c.getSystemService(AlarmManager::class.java)
        val now = System.currentTimeMillis()
        val list = all(c)
        val elapsedNow = android.os.SystemClock.elapsedRealtime()
        list.forEach { t ->
            val end = endOf(c, t)
            if (t.running && end > now) {
                // on the running clock, so setting the phone's time doesn't make it ring early or late
                val type = AlarmManager.ELAPSED_REALTIME_WAKEUP
                val at = elapsedNow + (end - now)
                try {
                    if (Build.VERSION.SDK_INT < 31 || am.canScheduleExactAlarms()) am.setExactAndAllowWhileIdle(type, at, pending(c, t.id))
                    else am.setAndAllowWhileIdle(type, at, pending(c, t.id))
                } catch (_: SecurityException) {
                    am.setAndAllowWhileIdle(type, at, pending(c, t.id))
                }
            } else {
                am.cancel(pending(c, t.id))
            }
        }
        notifyRunning(c, list.filter { it.running && endOf(c, it) > now })
    }

    private fun pending(c: Context, id: String): PendingIntent = PendingIntent.getBroadcast(
        c, ("timer$id").hashCode(), Intent(c, TimerReceiver::class.java).setAction(ACTION_DONE).putExtra(EXTRA_ID, id),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )

    fun channels(c: Context) {
        val nm = c.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel(CHANNEL, c.getString(R.string.rc_channel_timers), NotificationManager.IMPORTANCE_LOW).apply { setShowBadge(false) })
        nm.createNotificationChannel(NotificationChannel(Ringing.CHANNEL, c.getString(R.string.rc_channel_ringing), NotificationManager.IMPORTANCE_HIGH).apply {
            setSound(null, null)
            enableVibration(false)
            setBypassDnd(true)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        })
    }

    private fun notifyRunning(c: Context, running: List<Timer>) {
        val nm = c.getSystemService(NotificationManager::class.java)
        if (running.isEmpty()) {
            nm.cancel(NOTE_ID)
            return
        }
        channels(c)
        val first = running.minBy { endOf(c, it) }
        val open = PendingIntent.getActivity(
            c, 1, Intent(c, CookActivity::class.java).putExtra(CookActivity.EXTRA_ID, first.recipeId).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val title = first.label.ifEmpty { c.getString(R.string.rc_timer) }
        val n = NotificationCompat.Builder(c, CHANNEL)
            .setSmallIcon(R.drawable.rc_ic_timer)
            .setContentTitle(if (running.size > 1) c.getString(R.string.rc_timers_running, running.size) else title)
            .setContentText(if (running.size > 1) title else c.getString(R.string.rc_timer_running))
            .setUsesChronometer(true)
            .setChronometerCountDown(true)
            .setWhen(endOf(c, first))
            .setShowWhen(true)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setContentIntent(open)
            .setCategory(NotificationCompat.CATEGORY_STOPWATCH)
            .build()
        try {
            nm.notify(NOTE_ID, n)
        } catch (_: SecurityException) {
        }
    }
}

/** A timer's end (from Android's alarm), and the phone starting up again (timers set again). */
class TimerReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            CookTimers.ACTION_DONE -> {
                val id = intent.getStringExtra(CookTimers.EXTRA_ID) ?: return
                val t = CookTimers.get(context, id) ?: return
                if (!t.running) return
                CookTimers.finished(context, id)
                Ringing.start(context, id)
            }
            Intent.ACTION_BOOT_COMPLETED, Intent.ACTION_MY_PACKAGE_REPLACED, "android.intent.action.TIME_SET" -> {
                // the time was set: each running timer's end on the wall clock moves with it (it's still the same
                // number of minutes away); then any that ended while the phone was off ring now
                CookTimers.keepTime(context)
                val now = System.currentTimeMillis()
                CookTimers.all(context).filter { it.running && CookTimers.endOf(context, it) <= now }.forEach {
                    CookTimers.finished(context, it.id)
                    Ringing.start(context, it.id)
                }
                CookTimers.reschedule(context)
            }
        }
    }
}

/** Timer settings, in Settings > Timers. */
class TimerPrefs(context: Context) {
    private val p = context.getSharedPreferences("plenty_recipes_timer_settings", Context.MODE_PRIVATE)
    /** "beep" (the classic kitchen beep), "alarm" (the phone's alarm sound), or a sound's address. */
    var sound: String
        get() = p.getString("sound", "beep") ?: "beep"
        set(v) = p.edit().putString("sound", v).apply()
    var vibrate: Boolean
        get() = p.getBoolean("vibrate", true)
        set(v) = p.edit().putBoolean("vibrate", v).apply()
    /** Minutes to keep ringing when nobody stops it; 0: until stopped. */
    var ringFor: Int
        get() = p.getInt("ring_for", 0)
        set(v) = p.edit().putInt("ring_for", v).apply()
    var keepScreenOn: Boolean
        get() = p.getBoolean("screen_on", true)
        set(v) = p.edit().putBoolean("screen_on", v).apply()
    var showOnLockScreen: Boolean
        get() = p.getBoolean("lock_screen", true)
        set(v) = p.edit().putBoolean("lock_screen", v).apply()
}

/**
 * A timer going off: the beep on the alarm volume (so it's heard on silent, and through Do Not Disturb, which lets
 * alarms through), vibration, and the "Time's up" screen over the lock screen. Plenty Clock's ringing, for timers.
 */
object Ringing {
    const val CHANNEL = "ringing"
    const val NOTE_ID = 8102
    const val ACTION_STOP = "org.plentysoftware.recipes.STOP"
    const val ACTION_MINUTE = "org.plentysoftware.recipes.MINUTE"

    @Volatile var now: String? = null

    fun start(context: Context, id: String) {
        ContextCompat.startForegroundService(context, Intent(context, RingService::class.java).putExtra(CookTimers.EXTRA_ID, id))
    }

    /** Stops the ringing; the timer goes off the list. */
    fun stop(context: Context) {
        now?.let { CookTimers.remove(context, it) }
        context.stopService(Intent(context, RingService::class.java))
    }

    fun addMinute(context: Context) {
        val id = now ?: return
        CookTimers.resume(context, id)
        CookTimers.addMinute(context, id)
        context.stopService(Intent(context, RingService::class.java))
    }

    fun title(c: Context, id: String): String = CookTimers.get(c, id)?.label?.takeIf { it.isNotBlank() } ?: c.getString(R.string.rc_times_up)
}

class RingService : Service() {
    private var player: MediaPlayer? = null
    private var vibrator: Vibrator? = null
    private val handler = Handler(Looper.getMainLooper())
    private var focus: android.media.AudioFocusRequest? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            Ringing.ACTION_STOP -> { Ringing.stop(this); return START_NOT_STICKY }
            Ringing.ACTION_MINUTE -> { Ringing.addMinute(this); return START_NOT_STICKY }
        }
        val id = intent?.getStringExtra(CookTimers.EXTRA_ID) ?: run { stopSelf(); return START_NOT_STICKY }
        stopSound()
        Ringing.now = id
        CookTimers.channels(this)
        val note = notification(id)
        val type = if (Build.VERSION.SDK_INT >= 34) ServiceInfo.FOREGROUND_SERVICE_TYPE_SYSTEM_EXEMPTED else 0
        try {
            ServiceCompat.startForeground(this, Ringing.NOTE_ID, note, type)
        } catch (_: Exception) {
            // not allowed to run in the foreground right now: the notification still rings and shows the screen
            getSystemService(NotificationManager::class.java).notify(Ringing.NOTE_ID, note)
        }
        play()
        val mins = TimerPrefs(this).ringFor
        handler.removeCallbacksAndMessages(null)
        if (mins > 0) handler.postDelayed({ Ringing.stop(this) }, mins * 60_000L)
        return START_NOT_STICKY
    }

    private fun notification(id: String): Notification {
        val ring = Intent(this, RingActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_NO_USER_ACTION)
        val full = PendingIntent.getActivity(this, 2, ring, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        fun action(a: String, req: Int) = PendingIntent.getService(this, req, Intent(this, RingService::class.java).setAction(a), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val b = NotificationCompat.Builder(this, Ringing.CHANNEL)
            .setSmallIcon(R.drawable.rc_ic_timer)
            .setContentTitle(Ringing.title(this, id))
            .setContentText(getString(R.string.rc_times_up))
            .setCategory(NotificationCompat.CATEGORY_ALARM)
            .setPriority(NotificationCompat.PRIORITY_MAX)
            .setVisibility(if (TimerPrefs(this).showOnLockScreen) NotificationCompat.VISIBILITY_PUBLIC else NotificationCompat.VISIBILITY_PRIVATE)
            .setContentIntent(full)
            .setOngoing(true)
            .addAction(0, getString(R.string.rc_add_minute), action(Ringing.ACTION_MINUTE, 12))
            .addAction(0, getString(R.string.rc_stop), action(Ringing.ACTION_STOP, 10))
        if (TimerPrefs(this).showOnLockScreen) b.setFullScreenIntent(full, true)
        return b.build()
    }

    private fun play() {
        val prefs = TimerPrefs(this)
        val attrs = AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_ALARM).setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build()
        val am = getSystemService(AudioManager::class.java)
        focus = android.media.AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT).setAudioAttributes(attrs).build().also { am.requestAudioFocus(it) }
        val uri: Uri = when (val s = prefs.sound) {
            "beep" -> Uri.parse("android.resource://$packageName/${R.raw.rc_beep}")
            "alarm" -> RingtoneManager.getActualDefaultRingtoneUri(this, RingtoneManager.TYPE_ALARM) ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM)
            else -> Uri.parse(s)
        }
        player = tryPlay(uri, attrs) ?: tryPlay(Uri.parse("android.resource://$packageName/${R.raw.rc_beep}"), attrs)
        if (prefs.vibrate) vibrate()
    }

    private fun tryPlay(uri: Uri, attrs: AudioAttributes): MediaPlayer? = try {
        MediaPlayer().apply {
            setAudioAttributes(attrs)
            setDataSource(this@RingService, uri)
            isLooping = true
            prepare()
            start()
        }
    } catch (_: Exception) {
        null
    }

    private fun vibrate() {
        val v = if (Build.VERSION.SDK_INT >= 31) getSystemService(VibratorManager::class.java).defaultVibrator else @Suppress("DEPRECATION") getSystemService(Vibrator::class.java)
        vibrator = v
        val attrs = AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_ALARM).build()
        @Suppress("DEPRECATION")
        v.vibrate(VibrationEffect.createWaveform(longArrayOf(0, 400, 200, 400, 1000), 0), attrs)
    }

    private fun stopSound() {
        handler.removeCallbacksAndMessages(null)
        try {
            player?.stop()
        } catch (_: Exception) {
        }
        player?.release()
        player = null
        vibrator?.cancel()
        vibrator = null
        focus?.let { getSystemService(AudioManager::class.java).abandonAudioFocusRequest(it) }
        focus = null
    }

    override fun onDestroy() {
        stopSound()
        Ringing.now = null
        getSystemService(NotificationManager::class.java).cancel(Ringing.NOTE_ID)
        super.onDestroy()
    }
}

/** "Time's up": over the lock screen, the timer's name, and big +1 min and Stop buttons. */
class RingActivity : RecipesBaseActivity() {
    private val update = { runOnUiThread { if (Ringing.now == null) finish() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= 27) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
            getSystemService(KeyguardManager::class.java)?.requestDismissKeyguard(this, null)
        } else {
            @Suppress("DEPRECATION")
            window.addFlags(WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON)
        }
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        CookTimers.onChange(update)
        val id = Ringing.now
        if (id == null) {
            finish()
            return
        }
        draw(id)
    }

    override fun onDestroy() {
        CookTimers.removeListener(update)
        super.onDestroy()
    }

    private fun draw(id: String) {
        val bar = PlentyTheme.shownBarColor(this)
        val on = PlentyTheme.onColor(bar)
        val accent = PlentyTheme.buttonColor(this)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setBackgroundColor(bar)
            val p = PlentyUi.dp(this@RingActivity, 28)
            setPadding(p, PlentyUi.dp(this@RingActivity, 120), p, PlentyUi.dp(this@RingActivity, 56))
        }
        root.addView(TextView(this).apply {
            text = getString(R.string.rc_times_up)
            setTextColor(PlentyTheme.readableAccent(accent, bar, true))
            textSize = 20f
            setTypeface(typeface, Typeface.BOLD)
        })
        root.addView(TextView(this).apply {
            text = Ringing.title(this@RingActivity, id)
            setTextColor(on)
            textSize = 34f
            gravity = Gravity.CENTER
            setPadding(0, PlentyUi.dp(this@RingActivity, 16), 0, 0)
        })
        root.addView(View(this), LinearLayout.LayoutParams(1, 0, 1f))
        fun big(label: String, filled: Boolean, onClick: () -> Unit) = TextView(this).apply {
            text = label
            gravity = Gravity.CENTER
            textSize = 20f
            setTypeface(typeface, Typeface.BOLD)
            val bg = if (filled) accent else PlentyTheme.mix(bar, on, 0.16f)
            setTextColor(PlentyTheme.onColor(bg))
            background = PlentyUi.rounded(this@RingActivity, bg, 36)
            isClickable = true
            isFocusable = true
            setOnClickListener { onClick(); finish() }
        }
        val h = PlentyUi.dp(this, 72)
        root.addView(big(getString(R.string.rc_add_minute), false) { Ringing.addMinute(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, h))
        root.addView(big(getString(R.string.rc_stop), true) { Ringing.stop(this) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, h).apply { topMargin = PlentyUi.dp(this@RingActivity, 14) })
        setContentView(root)
    }

    /** Back does nothing while it rings: +1 min or Stop. */
    override fun onBackPressedCompat(): Boolean = true
}
