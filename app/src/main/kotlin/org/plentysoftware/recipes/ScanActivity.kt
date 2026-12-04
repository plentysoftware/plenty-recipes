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
            // kept with the scan (not in the cache, which Android can empty before the page is read)
            val keep = File(ScanSession.pageFolder(this), "page_${System.currentTimeMillis()}.jpg")
            if (!f.renameTo(keep)) f.copyTo(keep, overwrite = true).also { f.delete() }
            ScanSession.pages.add(ScanSession.Page(Uri.fromFile(keep), null, 0))
            ScanSession.save(this)
            draw()
            // straight on to the next page
            camera()
        } else draw()
    }
    private val pickPhotos = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia(200)) { uris ->
        if (uris.isEmpty()) return@registerForActivityResult
        // copied in now: the picker's permission to read them ends when the app is closed, the scan's doesn't
        val app = applicationContext
        ensureBackgroundThread {
            val folder = ScanSession.pageFolder(app)
            val added = uris.mapIndexedNotNull { i, uri ->
                try {
                    val to = File(folder, "picked_${System.currentTimeMillis()}_$i.jpg")
                    app.contentResolver.openInputStream(uri)?.use { input -> to.outputStream().use { input.copyTo(it) } } ?: return@mapIndexedNotNull null
                    ScanSession.Page(Uri.fromFile(to), null, 0)
                } catch (_: Exception) {
                    null
                }
            }
            ScanSession.pages.addAll(added)
            ScanSession.save(app)
            runOnUiThread { if (!isDestroyed) draw() }
        }
    }
    private val pickPdf = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) addPdf(uri) else if (ScanSession.pages.isEmpty()) finish()
    }
    private val editDraft = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { res ->
        val json = res.data?.getStringExtra(EditorActivity.EXTRA_DRAFT)
        if (res.resultCode == Activity.RESULT_OK && json != null && editing in ScanSession.found.indices) {
            ScanSession.found[editing] = Recipe.fromJson(JSONObject(json)).copy(unsure = emptyList())
            ScanSession.save(this)
        }
        editing = -1
        draw()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // the camera's file survives the app being closed behind the camera (common on phones short of memory)
        savedInstanceState?.getString(STATE_CAMERA)?.let { cameraFile = File(it) }
        // a scan from before Android closed the app comes back
        ScanSession.load(this)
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
        scroll.addView(Wide.centred(col, 840))
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        bottom = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            val p = Bits.dp(context, 16)
            setPadding(p, Bits.dp(context, 10), p, Bits.dp(context, 14))
        }
        root.addView(Wide.centred(bottom, 720))
        androidx.core.view.ViewCompat.setOnApplyWindowInsetsListener(bottom) { v, insets ->
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, Bits.dp(v.context, 14) + insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.navigationBars()).bottom)
            insets
        }
        setContentView(root)
        if (savedInstanceState == null && !ScanSession.reading) when {
            ScanSession.isEmpty -> startNew()
            // from the notification, or Carry on on the main screen
            intent.getBooleanExtra(EXTRA_RESUME, false) -> {}
            else -> askCarryOn()
        }
        draw()
    }

    /** A new scan: the book it's for, and the PDF when it's one. */
    private fun startNew() {
        ScanSession.clear(this)
        ScanSession.book = intent.getStringExtra(AddActivity.EXTRA_BOOK).orEmpty()
        intent.getStringExtra(EXTRA_PDF_URI)?.let { addPdf(Uri.parse(it)) }
        if (intent.getBooleanExtra(EXTRA_PDF, false)) try {
            pickPdf.launch(arrayOf("application/pdf"))
        } catch (_: Exception) {
            toast(org.fossify.commons.R.string.system_service_disabled)
        }
    }

    /** There's a scan not finished: carry on with it, or throw it away for the new one. */
    private fun askCarryOn() {
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.rc_scan_carry_on_title)
            .setMessage(getString(R.string.rc_scan_carry_on_body, sizeWords(this)))
            .setPositiveButton(R.string.rc_scan_carry_on) { _, _ -> draw() }
            .setNegativeButton(R.string.rc_scan_start_new) { _, _ ->
                startNew()
                draw()
            }
            .setCancelable(false)
            .showPlenty(this)
    }

    override fun onPause() {
        ScanSession.onUpdate = null
        // the book's name as typed, and anything else changed, written down before Android can close the app
        ScanSession.save(this)
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        ScanSession.onUpdate = { if (!isDestroyed) draw() }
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
        if (ScanSession.pages.isEmpty() && ScanSession.found.isEmpty()) {
            finish()
            return
        }
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.rc_leave_scan)
            .setMessage(R.string.rc_leave_scan_body)
            // kept: it waits on the main screen, and reading carries on in the background if it was going
            .setPositiveButton(R.string.rc_scan_keep) { _, _ ->
                ScanSession.save(this)
                finish()
            }
            .setNegativeButton(R.string.rc_scan_throw_away) { _, _ ->
                ScanSession.clear(this)
                finish()
            }
            .setNeutralButton(org.fossify.commons.R.string.cancel, null)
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
                ScanSession.isPdf = true
                if (ScanSession.book.isEmpty()) ScanSession.book = (try {
                    contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
                } catch (_: Exception) {
                    null
                })?.substringBeforeLast('.')?.replace('_', ' ').orEmpty()
                for (i in 0 until n) ScanSession.pages.add(ScanSession.Page(null, uri, i))
                ScanSession.save(this)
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
        // the screen stays on while reading with the scan in front of you (the notification carries on without it)
        if (ScanSession.reading) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        ScanSession.lastProblem?.takeIf { !ScanSession.reading }?.let {
            ScanSession.lastProblem = null
            toast(it)
        }
        top.setTitle(getString(if (ScanSession.isPdf) R.string.rc_pdf_book else R.string.rc_scan_cookbook))
        val unread = ScanSession.pages.count { it.text == null }
        top.setSubtitle(when {
            ScanSession.found.isNotEmpty() -> resources.getQuantityString(R.plurals.rc_pages_n, ScanSession.pages.size, ScanSession.pages.size) + " · " + resources.getQuantityString(R.plurals.rc_found_recipes, ScanSession.found.size, ScanSession.found.size)
            ScanSession.pages.isNotEmpty() -> resources.getQuantityString(R.plurals.rc_pages_n, ScanSession.pages.size, ScanSession.pages.size)
            else -> null
        })
        top.colour()
        col.removeAllViews()
        bottom.removeAllViews()

        // the book they go in
        col.addView(Bits.label(this, getString(R.string.rc_book)))
        col.addView(EditText(this).apply {
            hint = getString(R.string.rc_book_name_hint)
            setText(ScanSession.book)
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
                    ScanSession.book = s.toString().trim()
                }
            })
        })

        if (ScanSession.reading) {
            col.addView(Bits.card(this, vertical = true) {
                addView(PlentyUi.text(context, ScanSession.progress.ifEmpty { getString(R.string.rc_reading) }, 1f, bold = true))
                addView(ProgressBar(context, null, android.R.attr.progressBarStyleHorizontal).apply {
                    max = ScanSession.pages.size
                    progress = ScanSession.pages.count { it.text != null }
                }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(context, 8) })
                addView(PlentyUi.text(context, getString(R.string.rc_reading_info), 0.82f).apply { alpha = 0.8f; setPadding(0, Bits.dp(context, 8), 0, 0) })
            }.apply { (layoutParams as LinearLayout.LayoutParams).topMargin = Bits.dp(this@ScanActivity, 16) })
            bottom.addView(Bits.button(this, getString(R.string.rc_stop_reading), false) { ScanSession.stop.set(true) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            return
        }

        // the pages
        if (ScanSession.pages.isNotEmpty()) {
            col.addView(Bits.label(this, resources.getQuantityString(R.plurals.rc_pages_n, ScanSession.pages.size, ScanSession.pages.size)))
            val strip = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            ScanSession.pages.take(40).forEachIndexed { i, p ->
                strip.addView(pageThumb(p, i), LinearLayout.LayoutParams(Bits.dp(this, 56), Bits.dp(this, 74)).apply { marginEnd = Bits.dp(this@ScanActivity, 6) })
            }
            if (ScanSession.pages.size > 40) strip.addView(PlentyUi.text(this, "+" + (ScanSession.pages.size - 40), 1f, bold = true).apply { gravity = Gravity.CENTER }, LinearLayout.LayoutParams(Bits.dp(this, 56), Bits.dp(this, 74)))
            col.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(strip) })
        } else {
            col.addView(Bits.card(this, vertical = true) {
                addView(PlentyUi.text(context, getString(R.string.rc_scan_how), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.rc_scan_how_body), 0.88f).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
            }.apply { (layoutParams as LinearLayout.LayoutParams).topMargin = Bits.dp(this@ScanActivity, 16) })
        }
        if (!ScanSession.isPdf) col.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, Bits.dp(context, 12), 0, 0)
            addView(Bits.button(context, getString(R.string.rc_take_photos), ScanSession.pages.isEmpty(), org.fossify.commons.R.drawable.ic_camera_vector) { camera() },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(Bits.button(context, getString(R.string.rc_from_gallery), false) {
                pickPhotos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        })

        // what was found
        if (ScanSession.found.isNotEmpty()) {
            val check = ScanSession.found.count { it.unsure.isNotEmpty() || it.ingredients.isEmpty() || it.steps.isEmpty() }
            col.addView(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                setPadding(0, Bits.dp(context, 16), 0, 0)
                addView(Bits.chip(context, getString(R.string.rc_n_ready, ScanSession.found.size - check), false) {}.apply { background = PlentyUi.rounded(context, 0xFFE4EEDC.toInt(), 14); setTextColor(0xFF1F5A2A.toInt()) })
                if (check > 0) addView(Bits.chip(context, getString(R.string.rc_n_to_check, check), false) {}.apply { background = PlentyUi.rounded(context, 0xFFFCEFD2.toInt(), 14); setTextColor(0xFF7A4E00.toInt()) },
                    LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = Bits.dp(context, 8) })
            })
            ScanSession.found.forEachIndexed { i, r ->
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
                                ScanSession.found.removeAt(i)
                                ScanSession.save(this@ScanActivity)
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
            ScanSession.found.isNotEmpty() -> {
                if (!ScanSession.isPdf) bottom.addView(Bits.button(this, getString(R.string.rc_scan_more), false) { camera() }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(this@ScanActivity, 8) })
                bottom.addView(Bits.button(this, resources.getQuantityString(R.plurals.rc_save_n, ScanSession.found.size, ScanSession.found.size), true) { saveAll() }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            }
            ScanSession.pages.isNotEmpty() -> col.addView(PlentyUi.text(this, getString(R.string.rc_none_found), 0.95f).apply { setPadding(0, Bits.dp(context, 16), 0, 0) })
        }
    }

    private fun pageThumb(p: ScanSession.Page, i: Int): View {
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

    /** Reads the pages in a service of its own, so it carries on when you switch apps (see ScanSession). */
    private fun read() {
        ScanSession.startReading(this)
        draw()
    }

    private fun saveAll() {
        val store = RecipeStore.get(this)
        val book = ScanSession.book.trim()
        if (book.isNotEmpty()) store.addBook(Book(book, if (ScanSession.isPdf) Book.KIND_PDF else Book.KIND_SCANNED, ScanSession.pages.size))
        val n = ScanSession.found.size
        store.saveAll(ScanSession.found.map { it.copy(books = listOfNotNull(book.ifEmpty { null }), modified = System.currentTimeMillis()) })
        RecipesSync.maybeSync(this, force = true)
        toast(resources.getQuantityString(R.plurals.rc_imported, n, n))
        // the saved recipes keep their pages' photos; the rest of the scan's photos go
        ScanSession.clear(this, kept = ScanSession.found.flatMap { listOf(it.photo) + it.pages }.toSet())
        startActivity(Intent(this, RecipesActivity::class.java).putExtra(RecipesActivity.EXTRA_TAB, RecipesActivity.BOOKS).addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP))
        finish()
    }

    companion object {
        const val EXTRA_PDF = "pdf"
        const val EXTRA_PDF_URI = "pdf_uri"
        /** Open the scan that's going (from its notification, or the main screen's Carry on). */
        const val EXTRA_RESUME = "resume"

        /** "12 pages · 3 recipes found". */
        fun sizeWords(c: android.content.Context): String {
            val r = c.resources
            val pages = r.getQuantityString(R.plurals.rc_pages_n, ScanSession.pages.size, ScanSession.pages.size)
            return if (ScanSession.found.isEmpty()) pages else pages + " · " + r.getQuantityString(R.plurals.rc_found_recipes, ScanSession.found.size, ScanSession.found.size)
        }
        private const val STATE_CAMERA = "camera_file"
    }
}
