package org.plentysoftware.recipes

import android.content.ClipboardManager
import android.content.Intent
import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.GridLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import androidx.activity.result.contract.ActivityResultContracts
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

/**
 * Adding a recipe: paste a link (or share one from the browser), scan a cookbook, paste text, write your own, or
 * bring in a file from another recipe app. Every way ends in a normal recipe you can change.
 */
class AddActivity : RecipesBaseActivity() {
    private lateinit var top: PlentyTopBar
    private lateinit var url: EditText
    private var busy: View? = null
    private val book get() = intent.getStringExtra(EXTRA_BOOK)

    private val pickFile = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri == null) return@registerForActivityResult
        busy(true)
        ensureBackgroundThread {
            val message = try {
                val name = contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
                // a PDF is read a page at a time on the scan screen, however big it is
                if (name?.endsWith(".pdf", true) == true || contentResolver.getType(uri) == "application/pdf") return@ensureBackgroundThread runOnUiThread {
                    busy(false)
                    startActivity(Intent(this, ScanActivity::class.java).putExtra(ScanActivity.EXTRA_PDF_URI, uri.toString()).putExtra(EXTRA_BOOK, book))
                }
                // a size the phone can hold: a bigger file is turned away instead of closing the app
                val size = contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.SIZE), null, null, null)?.use { c -> if (c.moveToFirst() && !c.isNull(0)) c.getLong(0) else -1L } ?: -1L
                if (size > MAX_FILE) throw IllegalArgumentException(getString(R.string.rc_file_too_big))
                val bytes = contentResolver.openInputStream(uri)?.use { input ->
                    val out = java.io.ByteArrayOutputStream()
                    val buf = ByteArray(64 * 1024)
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        if (out.size() > MAX_FILE) throw IllegalArgumentException(getString(R.string.rc_file_too_big))
                    }
                    out.toByteArray()
                } ?: throw IllegalArgumentException(getString(R.string.rc_cant_open_file))
                if (name?.endsWith(".pdf", true) == true || (bytes.size > 4 && String(bytes, 0, 4) == "%PDF")) null
                else RecipesData.import(this, bytes, name)
            } catch (e: Exception) {
                e.message ?: getString(R.string.rc_import_nothing)
            } catch (_: OutOfMemoryError) {
                getString(R.string.rc_file_too_big)
            }
            runOnUiThread {
                busy(false)
                if (message == null) {
                    startActivity(Intent(this, ScanActivity::class.java).putExtra(ScanActivity.EXTRA_PDF_URI, uri.toString()).putExtra(EXTRA_BOOK, book))
                } else {
                    toast(message)
                    finish()
                }
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(R.string.rc_add_recipe))
        root.addView(top)
        val scroll = ScrollView(this)
        val col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val p = Bits.dp(context, 16)
            setPadding(p, Bits.dp(context, 12), p, Bits.dp(context, 24))
        }
        scroll.addView(Wide.centred(col, 720))
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)

        // from a website
        col.addView(Bits.label(this, getString(R.string.rc_from_website)))
        url = EditText(this).apply {
            hint = getString(R.string.rc_paste_link)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            isSingleLine = true
            imeOptions = EditorInfo.IME_ACTION_GO
            setTextColor(getProperTextColor())
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 14, stroke = PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.75f))
            val p = Bits.dp(context, 14)
            setPadding(p, p, p, p)
            minHeight = Bits.dp(context, 52)
            contentDescription = getString(R.string.rc_paste_link)
            setOnEditorActionListener { _, _, _ -> fetch(); true }
        }
        col.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            addView(url, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(Bits.button(context, getString(R.string.rc_get_it), true) { fetch() })
        })
        val clip = clipboardLink()
        if (clip != null) col.addView(Bits.card(this) {
            addView(PlentyUi.text(context, getString(R.string.rc_link_copied, clip.removePrefix("https://").removePrefix("www.").take(60)), 0.88f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.text(context, getString(R.string.rc_use), 0.95f, color = PlentyTheme.readableAccent(PlentyTheme.buttonColor(context), PlentyUi.cardColor(context), PlentyTheme.highContrast(context)), bold = true))
            Bits.clickable(this) {
                url.setText(clip)
                fetch()
            }
        })
        busy = ProgressBar(this).apply { visibility = View.GONE; isIndeterminate = true }
        col.addView(busy)

        // the other ways
        col.addView(Bits.label(this, getString(R.string.rc_other_ways)))
        val grid = GridLayout(this).apply { columnCount = 2 }
        fun tile(icon: Int, title: String, body: String, onClick: () -> Unit) = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            PlentyUi.card(this)
            val p = Bits.dp(context, 14)
            setPadding(p, p, p, p)
            minimumHeight = Bits.dp(context, 132)
            addView(ImageView(context).apply {
                setImageResource(icon)
                imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(context))
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(Bits.dp(context, 28), Bits.dp(context, 28)))
            addView(PlentyUi.text(context, title, 1f, bold = true).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
            addView(PlentyUi.text(context, body, 0.78f).apply { alpha = 0.8f; setPadding(0, Bits.dp(context, 4), 0, 0) })
            contentDescription = "$title. $body"
            Bits.clickable(this) { onClick() }
        }
        val tiles = listOf(
            tile(R.drawable.rc_ic_scan, getString(R.string.rc_scan_cookbook), getString(R.string.rc_scan_cookbook_info)) {
                startActivity(Intent(this, ScanActivity::class.java).putExtra(EXTRA_BOOK, book))
            },
            tile(R.drawable.rc_ic_text, getString(R.string.rc_paste_text), getString(R.string.rc_paste_text_info)) { pasteText() },
            tile(org.fossify.commons.R.drawable.ic_edit_vector, getString(R.string.rc_write_own), getString(R.string.rc_write_own_info)) {
                startActivity(Intent(this, EditorActivity::class.java).putExtra(EXTRA_BOOK, book))
                finish()
            },
            tile(R.drawable.rc_ic_import, getString(R.string.rc_import_file), getString(R.string.rc_import_file_info)) {
                try {
                    pickFile.launch(arrayOf("*/*"))
                } catch (_: Exception) {
                    toast(org.fossify.commons.R.string.system_service_disabled)
                }
            },
        )
        tiles.forEachIndexed { i, t ->
            grid.addView(t, GridLayout.LayoutParams(GridLayout.spec(i / 2), GridLayout.spec(i % 2, 1f)).apply {
                width = 0
                setMargins(if (i % 2 == 0) 0 else Bits.dp(this@AddActivity, 5), Bits.dp(this@AddActivity, 5), if (i % 2 == 0) Bits.dp(this@AddActivity, 5) else 0, Bits.dp(this@AddActivity, 5))
            })
        }
        col.addView(grid)
        col.addView(Bits.card(this) {
            addView(PlentyUi.text(context, getString(R.string.rc_share_tip), 0.88f))
        })
        col.addView(PlentyUi.text(this, getString(R.string.rc_private_note), 0.82f).apply { alpha = 0.75f; setPadding(Bits.dp(context, 6), Bits.dp(context, 10), Bits.dp(context, 6), 0) })

        // shared to the app from the browser (a link) or another app (text)
        val shared = intent.getStringExtra(Intent.EXTRA_TEXT)
        if (savedInstanceState == null && shared != null) {
            val link = LinkReader.findUrl(shared)
            if (link != null) {
                url.setText(link)
                fetch()
            } else {
                startActivity(Intent(this, EditorActivity::class.java).putExtra(EditorActivity.EXTRA_TEXT, shared).putExtra(EXTRA_BOOK, book))
                finish()
            }
        }
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        window.decorView.setBackgroundColor(getProperBackgroundColor())
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
    }

    private fun clipboardLink(): String? = try {
        val cm = getSystemService(ClipboardManager::class.java)
        val desc = cm.primaryClipDescription
        // only peek when it's plain text (Android shows "pasted from" either way, so only when it's likely a link)
        if (desc != null && (desc.hasMimeType("text/plain") || desc.hasMimeType("text/uri-list"))) LinkReader.findUrl(cm.primaryClip?.getItemAt(0)?.coerceToText(this)?.toString()) else null
    } catch (_: Exception) {
        null
    }

    private fun busy(on: Boolean) {
        busy?.visibility = if (on) View.VISIBLE else View.GONE
    }

    private fun fetch() {
        val link = LinkReader.findUrl(url.text.toString().trim()) ?: url.text.toString().trim().let { if (it.contains('.') && !it.contains(' ')) "https://$it" else null }
        if (link == null) {
            toast(R.string.rc_paste_link_first)
            return
        }
        PlentyUi.hideKeyboard(url)
        busy(true)
        ensureBackgroundThread {
            val result = try {
                Result.success(LinkReader.read(this, link))
            } catch (e: Exception) {
                Result.failure(e)
            }
            runOnUiThread {
                busy(false)
                if (isDestroyed) return@runOnUiThread
                result.onSuccess { r ->
                    val saved = r.copy(books = listOfNotNull(book))
                    RecipeStore.get(this).save(saved)
                    RecipesSync.maybeSync(this, force = true)
                    toast(getString(R.string.rc_saved_x, saved.name))
                    startActivity(Intent(this, RecipeActivity::class.java).putExtra(RecipeActivity.EXTRA_ID, saved.id))
                    finish()
                }.onFailure { e ->
                    androidx.appcompat.app.AlertDialog.Builder(this)
                        .setTitle(R.string.rc_link_failed)
                        .setMessage((e.message ?: getString(R.string.rc_link_no_recipe)) + "\n\n" + getString(R.string.rc_link_failed_body))
                        .setPositiveButton(R.string.rc_paste_text) { _, _ -> pasteText() }
                        .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                        .showPlenty(this)
                }
            }
        }
    }

    private fun pasteText() {
        val field = EditText(this).apply {
            hint = getString(R.string.rc_paste_here)
            minLines = 8
            gravity = Gravity.TOP or Gravity.START
            setTextColor(getProperTextColor())
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE
            try {
                val cm = getSystemService(ClipboardManager::class.java)
                cm.primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.takeIf { it.length > 40 }?.let { setText(it) }
            } catch (_: Exception) {
            }
        }
        val box = android.widget.FrameLayout(this).apply {
            val p = Bits.dp(context, 20)
            setPadding(p, Bits.dp(context, 8), p, 0)
            addView(field)
        }
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.rc_paste_text)
            .setMessage(R.string.rc_paste_text_body)
            .setView(box)
            .setPositiveButton(R.string.rc_sort_it_out) { _, _ ->
                val text = field.text.toString()
                if (text.isBlank()) return@setPositiveButton
                startActivity(Intent(this, EditorActivity::class.java).putExtra(EditorActivity.EXTRA_TEXT, text).putExtra(EXTRA_BOOK, book))
                finish()
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    companion object {
        const val EXTRA_BOOK = "book"
        /** The biggest file brought in whole (a backup with its photos, another app's export). */
        private const val MAX_FILE = 200L * 1024 * 1024
    }
}
