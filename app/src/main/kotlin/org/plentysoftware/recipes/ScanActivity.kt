package org.plentysoftware.recipes

import android.app.Activity
import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.FileProvider
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONObject
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Scanning a cookbook (or bringing in a PDF one): photograph page after page, or pick photos or a PDF, and every
 * page is read on the phone. Each recipe found is split out on its own, with the pages it came from kept beside it.
 * Then check the ones marked "Check this" and save them all into a book.
 */
class ScanActivity : RecipesBaseActivity() {
    /** What's been scanned so far: kept while the screen turns, or the phone is busy elsewhere. */
    private object Session {
        class Page(val uri: Uri?, val pdf: Uri?, val pdfIndex: Int) {
            var image: String = ""
            var text: String? = null
        }
        val pages = ArrayList<Page>()
        val found = ArrayList<Recipe>()
        var book = ""
        var isPdf = false
        var reading = false
        var progress = ""
        val stop = AtomicBoolean(false)
        /** The screen showing the scan now (it changes when the phone turns). */
        var onUpdate: (() -> Unit)? = null
        private val main = android.os.Handler(android.os.Looper.getMainLooper())
        fun update() = main.post { onUpdate?.invoke() }
        fun clear() {
            pages.clear(); found.clear(); book = ""; isPdf = false; reading = false; progress = ""
        }
    }

    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout
    private lateinit var bottom: LinearLayout
    private var cameraFile: File? = null
    private var editing = -1

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        cameraFile?.let { outState.putString(STATE_CAMERA, it.path) }
    }

    private val takePhoto = registerForActivityResult(ActivityResultContracts.TakePicture()) { ok ->
        val f = cameraFile
        if (ok && f != null && f.exists()) {
            // a file of its own per page (the camera overwrites the same one each time)
            val keep = File(File(cacheDir, "scan").apply { mkdirs() }, "page_${System.currentTimeMillis()}.jpg")
            f.renameTo(keep)
            Session.pages.add(Session.Page(Uri.fromFile(keep), null, 0))
            draw()
            // straight on to the next page
            camera()
        } else draw()
    }
    private val pickPhotos = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia(200)) { uris ->
        uris.forEach { Session.pages.add(Session.Page(it, null, 0)) }
        draw()
    }
    private val pickPdf = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) addPdf(uri) else if (Session.pages.isEmpty()) finish()
    }
    private val editDraft = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { res ->
        val json = res.data?.getStringExtra(EditorActivity.EXTRA_DRAFT)
        if (res.resultCode == Activity.RESULT_OK && json != null && editing in Session.found.indices) {
            Session.found[editing] = Recipe.fromJson(JSONObject(json)).copy(unsure = emptyList())
        }
        editing = -1
        draw()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // the camera's file survives the app being closed behind the camera (common on phones short of memory)
        savedInstanceState?.getString(STATE_CAMERA)?.let { cameraFile = File(it) }
        if (savedInstanceState == null && !Session.reading) {
            Session.clear()
            Session.book = intent.getStringExtra(AddActivity.EXTRA_BOOK).orEmpty()
        }
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { leave() }
        root.addView(top)
        val scroll = ScrollView(this)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val p = Bits.dp(context, 16)
            setPadding(p, Bits.dp(context, 12), p, Bits.dp(context, 24))
        }
        scroll.addView(col)
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        bottom = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            val p = Bits.dp(context, 16)
            setPadding(p, Bits.dp(context, 10), p, Bits.dp(context, 14))
        }
        root.addView(bottom)
        androidx.core.view.ViewCompat.setOnApplyWindowInsetsListener(bottom) { v, insets ->
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, Bits.dp(v.context, 14) + insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.navigationBars()).bottom)
            insets
        }
        setContentView(root)
        if (savedInstanceState == null && !Session.reading) {
            intent.getStringExtra(EXTRA_PDF_URI)?.let { addPdf(Uri.parse(it)) }
            if (intent.getBooleanExtra(EXTRA_PDF, false)) try {
                pickPdf.launch(arrayOf("application/pdf"))
            } catch (_: Exception) {
                toast(org.fossify.commons.R.string.system_service_disabled)
            }
        }
        draw()
    }

    override fun onPause() {
        Session.onUpdate = null
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        Session.onUpdate = { if (!isDestroyed) draw() }
        draw()
        top.colour()
        window.decorView.setBackgroundColor(getProperBackgroundColor())
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
    }

    override fun onBackPressedCompat(): Boolean {
        leave()
        return true
    }

    private fun leave() {
        if (Session.pages.isEmpty() && Session.found.isEmpty()) {
            finish()
            return
        }
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.rc_leave_scan)
            .setMessage(R.string.rc_leave_scan_body)
            .setPositiveButton(R.string.rc_leave) { _, _ ->
                Session.stop.set(true)
                Session.clear()
                finish()
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    private fun addPdf(uri: Uri) {
        try {
            contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        } catch (_: Exception) {
        }
        ensureBackgroundThread {
            val n = try {
                PageReader.pdfPages(this, uri)
            } catch (_: Exception) {
                -1
            }
            runOnUiThread {
                if (n <= 0) {
                    toast(R.string.rc_cant_open_file)
                    return@runOnUiThread
                }
                Session.isPdf = true
                if (Session.book.isEmpty()) Session.book = (try {
                    contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
                } catch (_: Exception) {
                    null
                })?.substringBeforeLast('.')?.replace('_', ' ').orEmpty()
                for (i in 0 until n) Session.pages.add(Session.Page(null, uri, i))
                draw()
            }
        }
    }

    private fun camera() {
        try {
            val f = File(File(cacheDir, "camera").apply { mkdirs() }, "page.jpg")
            cameraFile = f
            takePhoto.launch(FileProvider.getUriForFile(this, "$packageName.provider", f))
        } catch (_: Exception) {
            toast(org.fossify.commons.R.string.no_app_found)
        }
    }

    // -------------------------------------------------------------------------------------------- drawing

    private fun draw() {
        top.setTitle(getString(if (Session.isPdf) R.string.rc_pdf_book else R.string.rc_scan_cookbook))
        val unread = Session.pages.count { it.text == null }
        top.setSubtitle(when {
            Session.found.isNotEmpty() -> resources.getQuantityString(R.plurals.rc_pages_n, Session.pages.size, Session.pages.size) + " · " + resources.getQuantityString(R.plurals.rc_found_recipes, Session.found.size, Session.found.size)
            Session.pages.isNotEmpty() -> resources.getQuantityString(R.plurals.rc_pages_n, Session.pages.size, Session.pages.size)
            else -> null
        })
        top.colour()
        col.removeAllViews()
        bottom.removeAllViews()

        // the book they go in
        col.addView(Bits.label(this, getString(R.string.rc_book)))
        col.addView(EditText(this).apply {
            hint = getString(R.string.rc_book_name_hint)
            setText(Session.book)
            isSingleLine = true
            setTextColor(getProperTextColor())
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 14, stroke = PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.75f))
            val p = Bits.dp(context, 14)
            setPadding(p, p, p, p)
            contentDescription = getString(R.string.rc_book)
            addTextChangedListener(object : android.text.TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
                override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
                override fun afterTextChanged(s: android.text.Editable?) {
                    Session.book = s.toString().trim()
                }
            })
        })

        if (Session.reading) {
            col.addView(Bits.card(this, vertical = true) {
                addView(PlentyUi.text(context, Session.progress.ifEmpty { getString(R.string.rc_reading) }, 1f, bold = true))
                addView(ProgressBar(context, null, android.R.attr.progressBarStyleHorizontal).apply {
                    max = Session.pages.size
                    progress = Session.pages.count { it.text != null }
                }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(context, 8) })
                addView(PlentyUi.text(context, getString(R.string.rc_reading_info), 0.82f).apply { alpha = 0.8f; setPadding(0, Bits.dp(context, 8), 0, 0) })
            }.apply { (layoutParams as LinearLayout.LayoutParams).topMargin = Bits.dp(this@ScanActivity, 16) })
            bottom.addView(Bits.button(this, getString(R.string.rc_stop_reading), false) { Session.stop.set(true) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            return
        }

        // the pages
        if (Session.pages.isNotEmpty()) {
            col.addView(Bits.label(this, resources.getQuantityString(R.plurals.rc_pages_n, Session.pages.size, Session.pages.size)))
            val strip = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            Session.pages.take(40).forEachIndexed { i, p ->
                strip.addView(pageThumb(p, i), LinearLayout.LayoutParams(Bits.dp(this, 56), Bits.dp(this, 74)).apply { marginEnd = Bits.dp(this@ScanActivity, 6) })
            }
            if (Session.pages.size > 40) strip.addView(PlentyUi.text(this, "+" + (Session.pages.size - 40), 1f, bold = true).apply { gravity = Gravity.CENTER }, LinearLayout.LayoutParams(Bits.dp(this, 56), Bits.dp(this, 74)))
            col.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(strip) })
        } else {
            col.addView(Bits.card(this, vertical = true) {
                addView(PlentyUi.text(context, getString(R.string.rc_scan_how), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.rc_scan_how_body), 0.88f).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
            }.apply { (layoutParams as LinearLayout.LayoutParams).topMargin = Bits.dp(this@ScanActivity, 16) })
        }
        if (!Session.isPdf) col.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, Bits.dp(context, 12), 0, 0)
            addView(Bits.button(context, getString(R.string.rc_take_photos), Session.pages.isEmpty(), org.fossify.commons.R.drawable.ic_camera_vector) { camera() },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(Bits.button(context, getString(R.string.rc_from_gallery), false) {
                pickPhotos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        })

        // what was found
        if (Session.found.isNotEmpty()) {
            val check = Session.found.count { it.unsure.isNotEmpty() || it.ingredients.isEmpty() || it.steps.isEmpty() }
            col.addView(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, Bits.dp(context, 16), 0, 0)
                addView(Bits.chip(context, getString(R.string.rc_n_ready, Session.found.size - check), false) {}.apply { background = PlentyUi.rounded(context, 0xFFE4EEDC.toInt(), 14); setTextColor(0xFF1F5A2A.toInt()) })
                if (check > 0) addView(Bits.chip(context, getString(R.string.rc_n_to_check, check), false) {}.apply { background = PlentyUi.rounded(context, 0xFFFCEFD2.toInt(), 14); setTextColor(0xFF7A4E00.toInt()) },
                    LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = Bits.dp(context, 8) })
            })
            Session.found.forEachIndexed { i, r ->
                val needs = r.unsure.isNotEmpty() || r.ingredients.isEmpty() || r.steps.isEmpty()
                val pagesWords = r.pages.size.let { n -> resources.getQuantityString(R.plurals.rc_pages_n, n, n) }
                val why = when {
                    r.ingredients.isEmpty() -> getString(R.string.rc_check_no_ingredients)
                    r.steps.isEmpty() -> getString(R.string.rc_check_no_steps)
                    r.unsure.isNotEmpty() -> resources.getQuantityString(R.plurals.rc_check_lines, r.unsure.size, r.unsure.size)
                    else -> getString(R.string.rc_ready_counts, r.ingredients.count { !it.heading }, r.steps.size)
                }
                col.addView(Bits.card(this) {
                    addView(PlentyUi.text(context, if (needs) "!" else "✓", 1f, color = if (needs) 0xFF7A4E00.toInt() else 0xFF1F5A2A.toInt(), bold = true).apply {
                        gravity = Gravity.CENTER
                        background = PlentyUi.rounded(context, if (needs) 0xFFFCEFD2.toInt() else 0xFFE4EEDC.toInt(), 14)
                        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                    }, LinearLayout.LayoutParams(Bits.dp(context, 28), Bits.dp(context, 28)).apply { marginEnd = Bits.dp(context, 12) })
                    addView(LinearLayout(context).apply {
                        orientation = LinearLayout.VERTICAL
                        addView(PlentyUi.text(context, r.name, 1f, bold = true))
                        addView(PlentyUi.text(context, "$pagesWords · $why", 0.8f).apply { alpha = 0.8f })
                    }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                    contentDescription = r.name + ". " + (if (needs) getString(R.string.rc_to_check) + ". " else "") + why
                    Bits.clickable(this) {
                        editing = i
                        editDraft.launch(Intent(this@ScanActivity, EditorActivity::class.java).putExtra(EditorActivity.EXTRA_DRAFT, r.toJson().toString()))
                    }
                    setOnLongClickListener {
                        androidx.appcompat.app.AlertDialog.Builder(this@ScanActivity)
                            .setTitle(r.name)
                            .setItems(arrayOf(getString(R.string.rc_leave_out))) { _, _ ->
                                Session.found.removeAt(i)
                                draw()
                            }
                            .showPlenty(this@ScanActivity)
                        true
                    }
                })
            }
        }

        // the buttons along the bottom
        when {
            unread > 0 -> bottom.addView(Bits.button(this, resources.getQuantityString(R.plurals.rc_read_pages, unread, unread), true) { read() }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            Session.found.isNotEmpty() -> {
                if (!Session.isPdf) bottom.addView(Bits.button(this, getString(R.string.rc_scan_more), false) { camera() }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(this@ScanActivity, 8) })
                bottom.addView(Bits.button(this, resources.getQuantityString(R.plurals.rc_save_n, Session.found.size, Session.found.size), true) { saveAll() }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            }
            Session.pages.isNotEmpty() -> col.addView(PlentyUi.text(this, getString(R.string.rc_none_found), 0.95f).apply { setPadding(0, Bits.dp(context, 16), 0, 0) })
        }
    }

    private fun pageThumb(p: Session.Page, i: Int): View {
        val img = ImageView(this).apply {
            scaleType = ImageView.ScaleType.CENTER_CROP
            background = PlentyUi.rounded(context, 0xFFF7F3EA.toInt(), 6)
            clipToOutline = true
            contentDescription = getString(R.string.rc_page_n, i + 1)
        }
        ensureBackgroundThread {
            val b: Bitmap? = try {
                when {
                    p.image.isNotEmpty() -> RecipeStore.get(this).thumb(p.image, 160)
                    p.uri != null -> contentResolver.openInputStream(p.uri)?.use { android.graphics.BitmapFactory.decodeStream(it, null, android.graphics.BitmapFactory.Options().apply { inSampleSize = 8 }) }
                    else -> null
                }
            } catch (_: Exception) {
                null
            }
            if (b != null) runOnUiThread { img.setImageBitmap(b) }
        }
        return img
    }

    // -------------------------------------------------------------------------------------------- reading

    private fun read() {
        if (Session.reading) return
        Session.reading = true
        Session.stop.set(false)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        draw()
        val app = applicationContext
        ensureBackgroundThread {
            val store = RecipeStore.get(app)
            val todo = Session.pages.withIndex().filter { it.value.text == null }
            var problem: String? = null
            for ((n, item) in todo.withIndex()) {
                if (Session.stop.get()) break
                val p = item.value
                Session.progress = app.getString(R.string.rc_reading_page, n + 1, todo.size)
                Session.update()
                try {
                    val bmp = when {
                        p.pdf != null -> PageReader.pdfPage(app, p.pdf, p.pdfIndex)
                        p.uri != null -> app.contentResolver.openInputStream(p.uri)?.use { it.readBytes() }?.let { store.decodeForReading(it) }
                        else -> null
                    } ?: continue
                    p.image = store.savePhoto(scaled(bmp, 1600), 80)
                    p.text = PageReader.read(app, bmp)
                } catch (e: Exception) {
                    p.text = ""
                    problem = e.message
                }
            }
            // split what's been read into recipes (again, so a recipe running onto a new page is joined up)
            val read = Session.pages.filter { it.text != null }
            val split = RecipeText.split(read.map { it.text.orEmpty() })
            val book = Session.book
            val made = split.map { (r, pageIdx) ->
                r.copy(pages = pageIdx.mapNotNull { read.getOrNull(it)?.image?.ifEmpty { null } }, books = listOfNotNull(book.ifEmpty { null }), sourceName = book)
            }
            // keep the ones already checked and changed by hand
            val keep = Session.found.filter { it.unsure.isEmpty() && it.name !in made.map { m -> m.name } }
            Session.found.clear()
            Session.found.addAll(made + keep)
            Session.reading = false
            Session.progress = ""
            val said = problem
            runOnUiThread {
                window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                if (said != null) app.toast(said)
            }
            Session.update()
        }
    }

    private fun scaled(b: Bitmap, max: Int): Bitmap {
        val side = maxOf(b.width, b.height)
        if (side <= max) return b
        val f = max.toFloat() / side
        return Bitmap.createScaledBitmap(b, (b.width * f).toInt(), (b.height * f).toInt(), true)
    }

    private fun saveAll() {
        val store = RecipeStore.get(this)
        val book = Session.book.trim()
        if (book.isNotEmpty()) store.addBook(Book(book, if (Session.isPdf) Book.KIND_PDF else Book.KIND_SCANNED, Session.pages.size))
        val n = Session.found.size
        store.saveAll(Session.found.map { it.copy(books = listOfNotNull(book.ifEmpty { null }), modified = System.currentTimeMillis()) })
        RecipesSync.maybeSync(this, force = true)
        toast(resources.getQuantityString(R.plurals.rc_imported, n, n))
        Session.clear()
        startActivity(Intent(this, RecipesActivity::class.java).putExtra(RecipesActivity.EXTRA_TAB, RecipesActivity.BOOKS).addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP))
        finish()
    }

    companion object {
        const val EXTRA_PDF = "pdf"
        const val EXTRA_PDF_URI = "pdf_uri"
        private const val STATE_CAMERA = "camera_file"
    }
}
