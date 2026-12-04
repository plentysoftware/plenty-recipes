package org.plentysoftware.recipes

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicBoolean

/**
 * The cookbook or PDF being scanned: its pages, what's been read from them, and the recipes found so far. It's kept in
 * a file as it goes (scan/session.json in the app's own storage), so nothing is lost when Android closes the app in
 * the background, the phone restarts, or the app is updated: open the scan again and it carries on where it was.
 * Thrown away only when its recipes are saved, or when you leave the scan and say so.
 */
internal object ScanSession {
    class Page(val uri: Uri?, val pdf: Uri?, val pdfIndex: Int) {
        /** The page as a photo in the recipe store (once read). */
        @Volatile var image: String = ""

        /** What was read from it: null until it's been read, "" when there was nothing. */
        @Volatile var text: String? = null
    }

    val pages = CopyOnWriteArrayList<Page>()
    val found = CopyOnWriteArrayList<Recipe>()
    @Volatile var book = ""
    @Volatile var isPdf = false
    @Volatile var reading = false
    @Volatile var progress = ""
    val stop = AtomicBoolean(false)

    /** The screen showing the scan now (it changes when the phone turns). */
    @Volatile var onUpdate: (() -> Unit)? = null
    private val main = Handler(Looper.getMainLooper())
    fun update() {
        main.post { onUpdate?.invoke() }
    }

    val isEmpty get() = pages.isEmpty() && found.isEmpty()

    // ---------------------------------------------------------------------------------------------- keeping it

    private val lock = Any()
    @Volatile private var loaded = false

    private fun folder(c: Context) = File(c.filesDir, "scan")
    private fun file(c: Context) = File(folder(c), "session.json")

    /** Where photos of pages go until they're read (the camera's, and copies of picked ones). */
    fun pageFolder(c: Context) = File(folder(c), "pages").apply { mkdirs() }

    /** Brings back a scan from before the app was closed (once; after that it's in memory). */
    fun load(c: Context) {
        if (loaded) return
        synchronized(lock) {
            if (loaded) return
            loaded = true
            val f = file(c)
            if (!f.exists()) return
            try {
                val o = JSONObject(f.readText())
                pages.clear()
                found.clear()
                val ps = o.optJSONArray("pages") ?: JSONArray()
                for (i in 0 until ps.length()) {
                    val p = ps.getJSONObject(i)
                    pages.add(Page(p.optString("uri").ifEmpty { null }?.let(Uri::parse), p.optString("pdf").ifEmpty { null }?.let(Uri::parse), p.optInt("pdfIndex")).apply {
                        image = p.optString("image")
                        text = if (p.has("text")) p.optString("text") else null
                    })
                }
                val fs = o.optJSONArray("found") ?: JSONArray()
                for (i in 0 until fs.length()) found.add(Recipe.fromJson(fs.getJSONObject(i)))
                book = o.optString("book")
                isPdf = o.optBoolean("isPdf")
            } catch (_: Exception) {
                // a broken file: start again rather than not opening
                f.delete()
            }
        }
    }

    /** Writes the scan down (a new file, then swapped in, so a half-written one never replaces a good one). */
    fun save(c: Context) {
        synchronized(lock) {
            loaded = true
            val f = file(c)
            if (isEmpty) {
                f.delete()
                return
            }
            try {
                val o = JSONObject()
                    .put("book", book)
                    .put("isPdf", isPdf)
                    .put("pages", JSONArray().apply {
                        pages.forEach { p ->
                            put(JSONObject().apply {
                                p.uri?.let { put("uri", it.toString()) }
                                p.pdf?.let { put("pdf", it.toString()) }
                                put("pdfIndex", p.pdfIndex)
                                put("image", p.image)
                                p.text?.let { put("text", it) }
                            })
                        }
                    })
                    .put("found", JSONArray().apply { found.forEach { put(it.toJson()) } })
                folder(c).mkdirs()
                val tmp = File(folder(c), "session.json.new")
                tmp.writeText(o.toString())
                if (!tmp.renameTo(f)) {
                    f.delete()
                    tmp.renameTo(f)
                }
            } catch (_: Exception) {
            }
        }
    }

    /**
     * Ends the scan. [kept]: the photos the saved recipes use (their pages); every other photo this scan made goes,
     * with the page photos waiting to be read.
     */
    fun clear(c: Context, kept: Set<String> = emptySet()) {
        stop.set(true)
        val store = RecipeStore.get(c)
        val made = pages.map { it.image } + found.flatMap { listOf(it.photo) + it.pages }
        made.filter { it.isNotEmpty() && it !in kept }.forEach { name -> store.photoFile(name)?.delete() }
        synchronized(lock) {
            pages.clear()
            found.clear()
            book = ""
            isPdf = false
            reading = false
            progress = ""
            file(c).delete()
            pageFolder(c).listFiles().orEmpty().forEach { it.delete() }
            loaded = true
        }
    }

    /** The recipe store's photos this scan uses (so tidying unused photos leaves them alone). */
    fun photosInUse(c: Context): Set<String> {
        load(c)
        return (pages.map { it.image } + found.flatMap { listOf(it.photo) + it.pages }).filter { it.isNotEmpty() }.toSet()
    }

    // ---------------------------------------------------------------------------------------------- reading

    /** Reads every page not read yet, in a service of its own so it carries on when you switch apps. */
    fun startReading(c: Context) {
        if (reading) return
        reading = true
        stop.set(false)
        update()
        val i = Intent(c, ScanService::class.java)
        try {
            if (Build.VERSION.SDK_INT >= 26) c.startForegroundService(i) else c.startService(i)
        } catch (_: Exception) {
            // not allowed to start one now (Android's rules for the background): read here instead
            Thread { readAll(c.applicationContext) }.start()
        }
    }

    /** The reading itself (on a background thread). */
    fun readAll(app: Context, onProgress: (done: Int, of: Int) -> Unit = { _, _ -> }) {
        reading = true
        val store = RecipeStore.get(app)
        val todo = pages.withIndex().filter { it.value.text == null }
        var problem: String? = null
        try {
            for ((n, item) in todo.withIndex()) {
                if (stop.get()) break
                val p = item.value
                progress = app.getString(R.string.rc_reading_page, n + 1, todo.size)
                onProgress(n, todo.size)
                update()
                try {
                    val bmp = when {
                        p.pdf != null -> PageReader.pdfPage(app, p.pdf, p.pdfIndex)
                        p.uri != null -> app.contentResolver.openInputStream(p.uri)?.use { it.readBytes() }?.let { store.decodeForReading(it) }
                        else -> null
                    }
                    if (bmp == null) {
                        // gone (a picked photo whose permission ended): nothing to read on it
                        p.text = ""
                    } else {
                        p.image = store.savePhoto(scaled(bmp, 1600), 80)
                        p.text = PageReader.read(app, bmp)
                    }
                    // the page's own copy isn't needed once it's in the store
                    p.uri?.takeIf { it.scheme == "file" }?.path?.let { File(it) }?.takeIf { it.parentFile == pageFolder(app) }?.delete()
                } catch (e: Exception) {
                    p.text = ""
                    problem = e.message
                }
                // written down after every page: if Android closes the app now, only this page is read again
                save(app)
            }
            // split what's been read into recipes (again, so a recipe running onto a new page is joined up)
            val read = pages.filter { it.text != null }
            val split = RecipeText.split(read.map { it.text.orEmpty() })
            val b = book
            val made = split.map { (r, pageIdx) ->
                r.copy(pages = pageIdx.mapNotNull { read.getOrNull(it)?.image?.ifEmpty { null } }, books = listOfNotNull(b.ifEmpty { null }), sourceName = b)
            }
            // keep the ones already checked and changed by hand
            val keep = found.filter { it.unsure.isEmpty() && it.name !in made.map { m -> m.name } }
            found.clear()
            found.addAll(made + keep)
        } finally {
            reading = false
            progress = ""
            save(app)
            lastProblem = problem
            update()
        }
    }

    /** What went wrong while reading last time, said once by the scan screen. */
    @Volatile var lastProblem: String? = null

    private fun scaled(b: Bitmap, max: Int): Bitmap {
        val side = maxOf(b.width, b.height)
        if (side <= max) return b
        val f = max.toFloat() / side
        return Bitmap.createScaledBitmap(b, (b.width * f).toInt(), (b.height * f).toInt(), true)
    }
}

/**
 * Reads scanned pages while you do something else: a notification shows how far it's got (with Stop), and says when
 * it's done. Android keeps an app with one of these running, so a long PDF isn't cut short by switching apps.
 */
class ScanService : Service() {
    private var wake: PowerManager.WakeLock? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            ScanSession.stop.set(true)
            return START_NOT_STICKY
        }
        channel(this)
        val type = if (Build.VERSION.SDK_INT >= 34) ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE else 0
        try {
            ServiceCompat.startForeground(this, ID_READING, reading(0, ScanSession.pages.count { it.text == null }), type)
        } catch (_: Exception) {
            // Android said no (from the background on newer versions): read without the notification
        }
        if (running.compareAndSet(false, true)) {
            wake = (getSystemService(POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "plenty-recipes:scan").apply {
                setReferenceCounted(false)
                acquire(6 * 60 * 60 * 1000L)
            }
            val app = applicationContext
            Thread {
                try {
                    ScanSession.load(app)
                    ScanSession.readAll(app) { done, of ->
                        try {
                            getSystemService(NotificationManager::class.java).notify(ID_READING, reading(done, of))
                        } catch (_: Exception) {
                        }
                    }
                } finally {
                    running.set(false)
                    wake?.let { if (it.isHeld) it.release() }
                    done(app)
                    ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
                    stopSelf()
                }
            }.start()
        }
        return START_NOT_STICKY
    }

    /** Android 15 and later limit how long a service like this runs; what's read so far is kept, and it can carry on. */
    override fun onTimeout(startId: Int, fgsType: Int) {
        ScanSession.stop.set(true)
    }

    override fun onDestroy() {
        wake?.let { if (it.isHeld) it.release() }
        super.onDestroy()
    }

    private fun reading(done: Int, of: Int): Notification = NotificationCompat.Builder(this, CHANNEL)
        .setSmallIcon(R.drawable.rc_ic_books)
        .setContentTitle(getString(R.string.rc_scan_reading_title))
        .setContentText(if (of > 0) getString(R.string.rc_reading_page, done + 1, of) else getString(R.string.rc_reading))
        .setProgress(of, done, of == 0)
        .setOngoing(true)
        .setOnlyAlertOnce(true)
        .setCategory(NotificationCompat.CATEGORY_PROGRESS)
        .setContentIntent(open(this))
        .addAction(0, getString(R.string.rc_stop_reading), PendingIntent.getService(this, 1, Intent(this, ScanService::class.java).setAction(ACTION_STOP), PendingIntent.FLAG_IMMUTABLE))
        .build()

    companion object {
        const val CHANNEL = "scan"
        private const val ID_READING = 4101
        private const val ID_DONE = 4102
        private const val ACTION_STOP = "org.plentysoftware.recipes.STOP_SCAN"
        private val running = AtomicBoolean(false)

        fun channel(c: Context) {
            if (Build.VERSION.SDK_INT < 26) return
            c.getSystemService(NotificationManager::class.java).createNotificationChannel(
                NotificationChannel(CHANNEL, c.getString(R.string.rc_channel_scan), NotificationManager.IMPORTANCE_LOW).apply { setShowBadge(false) })
        }

        private fun open(c: Context) = PendingIntent.getActivity(c, 0,
            Intent(c, ScanActivity::class.java).putExtra(ScanActivity.EXTRA_RESUME, true).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)

        /** Done: says what it found, unless the scan is on screen (it shows it there). */
        private fun done(c: Context) {
            if (ScanSession.onUpdate != null) return
            val n = ScanSession.found.size
            try {
                c.getSystemService(NotificationManager::class.java).notify(ID_DONE, NotificationCompat.Builder(c, CHANNEL)
                    .setSmallIcon(R.drawable.rc_ic_books)
                    .setContentTitle(c.getString(if (ScanSession.pages.any { it.text == null }) R.string.rc_scan_paused_title else R.string.rc_scan_done_title))
                    .setContentText(c.resources.getQuantityString(R.plurals.rc_found_recipes, n, n))
                    .setAutoCancel(true)
                    .setContentIntent(open(c))
                    .build())
            } catch (_: Exception) {
            }
        }
    }
}
