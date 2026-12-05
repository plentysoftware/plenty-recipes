package org.plentysoftware.recipes

import android.app.Activity
import android.content.Intent
import android.graphics.BitmapFactory
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.Spannable
import android.text.TextWatcher
import android.text.style.BackgroundColorSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.json.JSONObject
import java.util.Locale

/**
 * Writing and fixing recipes. Tidy view has a box for each part (one ingredient per line, a blank line between
 * steps); Plain text is the whole recipe as one page of text, the way it was pasted or scanned; Next to scan shows
 * the scanned page above, to check the words against. Lines the scan wasn't sure of are highlighted. The tool row
 * adds fractions, turns °F into °C and cups into grams for common ingredients, and splits steps.
 *
 * Opens an existing recipe ([EXTRA_ID]), a new one, or a draft ([EXTRA_DRAFT], a recipe's JSON) from an import,
 * which comes back as the result instead of being saved.
 */
class EditorActivity : RecipesBaseActivity() {
    private val store by lazy { RecipeStore.get(this) }
    private var original: Recipe? = null
    private var draftMode = false
    /** A recipe that isn't saved yet (new, or pasted text): it opens after saving. */
    private var isNew = false
    private var mode = TIDY
    private lateinit var top: PlentyTopBar
    private lateinit var content: LinearLayout

    // the fields (Tidy view)
    private lateinit var name: EditText
    private lateinit var description: EditText
    private lateinit var ingredients: EditText
    private lateinit var steps: EditText
    private lateinit var notes: EditText
    private lateinit var prep: EditText
    private lateinit var cook: EditText
    private lateinit var servesField: EditText
    private lateinit var tags: EditText
    private lateinit var source: EditText
    private var effort: Effort? = null
    private var books = listOf<String>()
    private lateinit var plain: EditText
    /** Nutrition for one serve, by [Nutrition] key. */
    private val nutritionFields = LinkedHashMap<String, EditText>()
    private var focused: EditText? = null
    private var unsure = listOf<Int>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val draft = intent.getStringExtra(EXTRA_DRAFT)
        draftMode = draft != null
        isNew = draft == null && intent.getStringExtra(EXTRA_ID) == null
        original = when {
            draft != null -> Recipe.fromJson(JSONObject(draft))
            else -> intent.getStringExtra(EXTRA_ID)?.let { store.get(it) }
        }
        val pasted = intent.getStringExtra(EXTRA_TEXT)
        if (original == null && pasted != null) original = RecipeText.parse(pasted) ?: Recipe(name = "", notes = pasted)
        val start = original ?: Recipe(serves = RecipesPrefs(this).defaultServes, books = listOfNotNull(intent.getStringExtra(AddActivity.EXTRA_BOOK)))
        effort = start.effort
        books = start.books
        unsure = start.unsure
        mode = savedInstanceState?.getString("mode") ?: if (intent.getBooleanExtra(EXTRA_PLAIN, false)) PLAIN else TIDY

        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { leave() }
        top.setTitle(getString(if (isNew) R.string.rc_new_recipe else R.string.rc_edit_recipe))
        top.addAction(org.fossify.commons.R.drawable.ic_check_vector, getString(R.string.rc_save)) { save() }
        root.addView(top)
        val modes = listOfNotNull(TIDY to getString(R.string.rc_tidy_view), PLAIN to getString(R.string.rc_plain_text), if (start.pages.isNotEmpty()) SCAN to getString(R.string.rc_next_to_scan) else null)
        top.setChips(modes, mode) { switchMode(it) }
        val scroll = ScrollView(this).apply { isFillViewport = true }
        content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val p = Bits.dp(context, 16)
            setPadding(p, Bits.dp(context, 12), p, Bits.dp(context, 24))
        }
        scroll.addView(Wide.centred(content, 840))
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.addView(toolRow())
        setContentView(root)
        buildFields(start)
        if (savedInstanceState != null) {
            savedInstanceState.getString("plain")?.let { plain.setText(it) }
        }
        show()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("mode", mode)
        if (mode == PLAIN) outState.putString("plain", plain.text.toString())
    }

    override fun onResume() {
        super.onResume()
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
        val now = current()
        val before = original
        val changed = before == null && (now.name.isNotBlank() || now.ingredients.isNotEmpty() || now.steps.isNotEmpty()) ||
            before != null && (now.name != before.name || now.ingredients != before.ingredients || now.steps != before.steps || now.notes != before.notes || now.description != before.description ||
                now.nutrition != before.nutrition || now.sourceUrl != before.sourceUrl || now.tags != before.tags || now.serves != before.serves || now.books != before.books)
        if (!changed) {
            finish()
            return
        }
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.rc_unsaved)
            .setMessage(R.string.rc_unsaved_body)
            .setPositiveButton(R.string.rc_save) { _, _ -> save() }
            .setNegativeButton(R.string.rc_dont_save) { _, _ -> finish() }
            .setNeutralButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    // -------------------------------------------------------------------------------------------- fields

    private fun field(hint: String, multi: Boolean, value: String, big: Boolean = false, number: Boolean = false): EditText = EditText(this).apply {
        this.hint = hint
        setText(value)
        setTextColor(getProperTextColor())
        setHintTextColor(PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), if (PlentyTheme.highContrast(context)) 0.25f else 0.38f))
        textSize = if (big) 20f else 16f
        if (big) setTypeface(typeface, android.graphics.Typeface.BOLD)
        inputType = when {
            number -> InputType.TYPE_CLASS_NUMBER
            multi -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            else -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        }
        if (multi) {
            isSingleLine = false
            minLines = 3
            gravity = Gravity.TOP or Gravity.START
        }
        background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 12, stroke = PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.75f))
        val p = Bits.dp(context, 12)
        setPadding(p, p, p, p)
        contentDescription = hint
        setOnFocusChangeListener { v, has -> if (has) focused = v as EditText }
    }

    private fun buildFields(r: Recipe) {
        name = field(getString(R.string.rc_name), false, r.name, big = true)
        description = field(getString(R.string.rc_description), true, r.description).apply { minLines = 1 }
        prep = field(getString(R.string.rc_prep_min), false, if (r.prepMinutes > 0) r.prepMinutes.toString() else "", number = true)
        cook = field(getString(R.string.rc_cook_min), false, if (r.cookMinutes > 0) r.cookMinutes.toString() else if (r.totalMinutes > 0) r.totalMinutes.toString() else "", number = true)
        servesField = field(getString(R.string.rc_serves), false, if (r.serves > 0) r.serves.toString() else "", number = true)
        ingredients = field(getString(R.string.rc_ingredients_hint), true, r.ingredients.joinToString("\n") { if (it.heading) it.text + ":" else it.text })
        steps = field(getString(R.string.rc_steps_hint), true, r.steps.joinToString("\n\n"))
        notes = field(getString(R.string.rc_notes), true, r.notes).apply { minLines = 2 }
        tags = field(getString(R.string.rc_tags_hint), false, r.tags.joinToString(", "))
        source = field(getString(R.string.rc_source_hint), false, r.sourceUrl).apply { inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI }
        Nutrition.KEYS.forEach { k ->
            nutritionFields[k] = field(NutritionNames.name(this, k) + " (" + Nutrition.UNITS[k] + ")", false, r.nutrition[k].orEmpty()).apply {
                inputType = InputType.TYPE_CLASS_TEXT
            }
        }
        plain = field(getString(R.string.rc_plain_hint), true, RecipeText.toText(r)).apply {
            minLines = 18
            typeface = android.graphics.Typeface.MONOSPACE
            textSize = 15f
        }
        markUnsure()
        ingredients.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) {
                // once a line's been changed, it's checked
                if (unsure.isNotEmpty() && s != null) {
                    s.getSpans(0, s.length, BackgroundColorSpan::class.java).forEach { s.removeSpan(it) }
                    unsure = emptyList()
                }
            }
        })
    }

    /** Lines the scan wasn't sure of, in yellow. */
    private fun markUnsure() {
        if (unsure.isEmpty()) return
        val s = ingredients.text
        val lines = s.toString().split('\n')
        var at = 0
        lines.forEachIndexed { i, l ->
            if (i in unsure && l.isNotEmpty()) s.setSpan(BackgroundColorSpan(0x66FFC83D), at, at + l.length, Spannable.SPAN_EXCLUSIVE_EXCLUSIVE)
            at += l.length + 1
        }
    }

    private fun switchMode(to: String) {
        if (to == mode) return
        if (mode == PLAIN) fromPlain()
        if (to == PLAIN) plain.setText(RecipeText.toText(current()))
        mode = to
        top.setChips((listOfNotNull(TIDY to getString(R.string.rc_tidy_view), PLAIN to getString(R.string.rc_plain_text), if (original?.pages?.isNotEmpty() == true) SCAN to getString(R.string.rc_next_to_scan) else null)), mode) { switchMode(it) }
        top.colour()
        show()
    }

    /** Plain text back into the boxes. */
    private fun fromPlain() {
        val r = RecipeText.parse(plain.text.toString()) ?: return
        name.setText(r.name.takeIf { it != "Untitled recipe" } ?: name.text.toString())
        description.setText(r.description)
        ingredients.setText(r.ingredients.joinToString("\n") { if (it.heading) it.text + ":" else it.text })
        steps.setText(r.steps.joinToString("\n\n"))
        notes.setText(r.notes)
        if (r.prepMinutes > 0) prep.setText(r.prepMinutes.toString())
        if (r.cookMinutes > 0) cook.setText(r.cookMinutes.toString())
        if (r.serves > 0) servesField.setText(r.serves.toString())
    }

    private fun show() {
        (listOf(name, description, prep, cook, servesField, ingredients, steps, notes, tags, source, plain) + nutritionFields.values).forEach { (it.parent as? ViewGroup)?.removeView(it) }
        content.removeAllViews()
        if (mode == SCAN) scanPages()
        if (mode == PLAIN) {
            content.addView(PlentyUi.text(this, getString(R.string.rc_plain_info), 0.85f).apply { alpha = 0.8f; setPadding(Bits.dp(context, 4), 0, 0, Bits.dp(context, 8)) })
            content.addView(plain)
            return
        }
        content.addView(name, full())
        content.addView(description, full(8))
        content.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            addView(prep, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(cook, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(servesField, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }, full(8))
        content.addView(Bits.label(this, getString(R.string.rc_effort)))
        content.addView(Bits.flow(this, listOf(null to getString(R.string.rc_effort_auto)) .plus(Effort.entries.map { it to Bits.effortName(this, it) }).map { (e, label) ->
            Bits.chip(this, label, effort == e) { effort = e; show() }
        }))
        content.addView(Bits.label(this, getString(R.string.rc_ingredients)))
        content.addView(PlentyUi.text(this, getString(R.string.rc_ingredients_info), 0.8f).apply { alpha = 0.75f; setPadding(Bits.dp(context, 4), 0, 0, Bits.dp(context, 6)) })
        if (unsure.isNotEmpty()) content.addView(PlentyUi.text(this, getString(R.string.rc_unsure_info), 0.85f, color = 0xFF7A4E00.toInt(), bold = true).apply {
            background = PlentyUi.rounded(context, 0xFFFCEFD2.toInt(), 10)
            setPadding(Bits.dp(context, 10), Bits.dp(context, 8), Bits.dp(context, 10), Bits.dp(context, 8))
        }, full(0, 6))
        content.addView(ingredients, full())
        content.addView(Bits.label(this, getString(R.string.rc_method)))
        content.addView(PlentyUi.text(this, getString(R.string.rc_steps_info), 0.8f).apply { alpha = 0.75f; setPadding(Bits.dp(context, 4), 0, 0, Bits.dp(context, 6)) })
        content.addView(steps, full())
        content.addView(Bits.label(this, getString(R.string.rc_notes)))
        content.addView(notes, full())
        content.addView(Bits.label(this, getString(R.string.rc_tags_books)))
        content.addView(tags, full())
        content.addView(Bits.flow(this, store.books().map { b ->
            Bits.chip(this, b.name, b.name in books) {
                books = if (b.name in books) books - b.name else books + b.name
                show()
            }
        } + Bits.chip(this, "+ " + getString(R.string.rc_new_book), false) {
            PlanDialogs.askName(this, getString(R.string.rc_new_book), "") { n ->
                store.addBook(Book(n))
                books = books + n
                show()
            }
        }).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
        content.addView(Bits.label(this, getString(R.string.rc_source)))
        content.addView(source, full())
        // nutrition for one serve: filled in from the web page when it gives it, or typed here (optional)
        content.addView(Bits.label(this, getString(R.string.rc_nutrition_per_serve)))
        content.addView(PlentyUi.text(this, getString(R.string.rc_nutrition_info), 0.8f).apply { alpha = 0.75f; setPadding(Bits.dp(context, 4), 0, 0, Bits.dp(context, 6)) })
        nutritionFields.values.chunked(2).forEach { pair ->
            content.addView(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                pair.forEachIndexed { i, f -> addView(f, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { if (i == 0) marginEnd = Bits.dp(context, 8) }) }
                if (pair.size == 1) addView(android.view.View(this@EditorActivity), LinearLayout.LayoutParams(0, 1, 1f))
            }, full(0, 8))
        }
    }

    private fun full(top: Int = 0, bottom: Int = 0) = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
        topMargin = Bits.dp(this@EditorActivity, top)
        bottomMargin = Bits.dp(this@EditorActivity, bottom)
    }

    /** The scanned pages above the boxes, to check the words against. */
    private fun scanPages() {
        val pages = original?.pages.orEmpty()
        val strip = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        for (p in pages) {
            val f = store.photoFile(p) ?: continue
            val img = ImageView(this).apply {
                adjustViewBounds = true
                scaleType = ImageView.ScaleType.FIT_CENTER
                contentDescription = getString(R.string.rc_scanned_page)
                setImageBitmap(BitmapFactory.decodeFile(f.path, BitmapFactory.Options().apply { inSampleSize = 2 }))
                Bits.clickable(this) {
                    // full size, to zoom into in the phone's photo viewer
                    try {
                        // a copy in the cache goes to the viewer: the recipe store itself is never shared out
                        val copy = java.io.File(java.io.File(cacheDir, "view").apply { mkdirs() }, "page.jpg")
                        f.copyTo(copy, overwrite = true)
                        val uri = androidx.core.content.FileProvider.getUriForFile(this@EditorActivity, "$packageName.provider", copy)
                        startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(uri, "image/jpeg").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
                    } catch (_: Exception) {
                    }
                }
            }
            strip.addView(img, LinearLayout.LayoutParams(Bits.dp(this, if (pages.size == 1) 340 else 260), ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = Bits.dp(this@EditorActivity, 8) })
        }
        content.addView(HorizontalScrollView(this).apply { addView(strip) }, full(0, 8))
    }

    // -------------------------------------------------------------------------------------------- tools

    private fun toolRow(): View {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(PlentyUi.cardColor(context))
            val p = Bits.dp(context, 8)
            setPadding(p, p, p, p)
        }
        fun tool(label: String, desc: String, onClick: () -> Unit) = Bits.chip(this, label, false) { onClick() }.apply { contentDescription = desc }
        val tools = listOf(
            tool("½", getString(R.string.rc_tool_fraction)) { fractions() },
            tool("°F→°C", getString(R.string.rc_tool_celsius)) { replaceInFocused { Converter.fahrenheitToCelsius(it) } },
            tool(getString(R.string.rc_tool_cups), getString(R.string.rc_tool_cups_info)) { replaceInFocused { Converter.cupsToGrams(it) } },
            tool(getString(R.string.rc_tool_split), getString(R.string.rc_tool_split_info)) { insert("\n\n") },
            tool(getString(R.string.rc_tool_heading), getString(R.string.rc_tool_heading_info)) { insert("\n" + getString(R.string.rc_tool_heading_text) + ":\n") },
        )
        val inner = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        tools.forEach { inner.addView(it, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = Bits.dp(this@EditorActivity, 6) }) }
        row.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(inner) })
        ViewCompat.setOnApplyWindowInsetsListener(row) { v, insets ->
            val b = insets.getInsets(WindowInsetsCompat.Type.navigationBars() or WindowInsetsCompat.Type.ime()).bottom
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, Bits.dp(v.context, 8) + b)
            insets
        }
        return row
    }

    private fun target(): EditText = focused?.takeIf { it.isAttachedToWindow } ?: if (mode == PLAIN) plain else ingredients

    private fun insert(text: String) {
        val f = target()
        val s = f.selectionStart.coerceAtLeast(0)
        val e = f.selectionEnd.coerceAtLeast(0)
        f.text.replace(minOf(s, e), maxOf(s, e), text)
        f.requestFocus()
    }

    private fun fractions() {
        val list = arrayOf("½", "⅓", "⅔", "¼", "¾", "⅛")
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.rc_tool_fraction)
            .setItems(list) { _, i -> insert(list[i]) }
            .showPlenty(this)
    }

    /** Changes the selected words, or the whole box when nothing's selected. */
    private fun replaceInFocused(change: (String) -> String) {
        val f = target()
        val s = minOf(f.selectionStart, f.selectionEnd).coerceAtLeast(0)
        val e = maxOf(f.selectionStart, f.selectionEnd).coerceAtLeast(0)
        val whole = s == e
        val before = if (whole) f.text.toString() else f.text.substring(s, e)
        val after = change(before)
        if (after == before) {
            toast(R.string.rc_nothing_to_convert)
            return
        }
        if (whole) f.setText(after) else f.text.replace(s, e, after)
    }

    // -------------------------------------------------------------------------------------------- saving

    private fun current(): Recipe {
        if (mode == PLAIN) fromPlain()
        val base = original ?: Recipe()
        val ingLines = ingredients.text.toString().lines().map { it.trim() }.filter { it.isNotEmpty() }
        val ings = ingLines.map { l ->
            if (l.endsWith(":") && l.length < 50 && IngredientParser.parse(l).amount == null) Ingredient(l.removeSuffix(":").trim(), heading = true) else Ingredient(l)
        }
        val stepList = steps.text.toString().split(Regex("\n\\s*\n")).flatMap { block ->
            // numbered lines in one block are separate steps too
            if (Regex("(?m)^\\s*\\d{1,2}[.)]\\s").findAll(block).count() > 1) block.split(Regex("\n(?=\\s*\\d{1,2}[.)]\\s)")) else listOf(block)
        }.map { it.trim().replace(Regex("^\\d{1,2}[.)]\\s+"), "").replace(Regex("\\s*\n\\s*"), " ") }.filter { it.isNotEmpty() }
        return base.copy(
            name = name.text.toString().trim(),
            description = description.text.toString().trim(),
            ingredients = ings,
            steps = stepList,
            notes = notes.text.toString().trim(),
            prepMinutes = prep.text.toString().toIntOrNull() ?: 0,
            cookMinutes = cook.text.toString().toIntOrNull() ?: 0,
            totalMinutes = if ((prep.text.toString().toIntOrNull() ?: 0) + (cook.text.toString().toIntOrNull() ?: 0) > 0) 0 else base.totalMinutes,
            serves = servesField.text.toString().toIntOrNull() ?: 0,
            effort = effort,
            tags = tags.text.toString().split(',', '#').map { it.trim() }.filter { it.isNotEmpty() }.distinct(),
            books = books,
            sourceUrl = source.text.toString().trim(),
            unsure = unsure,
            nutrition = nutritionFields.mapValues { (k, f) -> Nutrition.tidy(k, f.text.toString()) }.filterValues { it.isNotEmpty() },
        )
    }

    private fun save() {
        val r = current()
        if (r.name.isBlank()) {
            toast(R.string.rc_needs_name)
            name.requestFocus()
            if (mode != TIDY) switchMode(TIDY)
            return
        }
        books.forEach { b -> if (store.books().none { it.name == b }) store.addBook(Book(b)) }
        val out = r.copy(dirty = r.remote.isNotEmpty(), unsure = unsure)
        if (draftMode) {
            setResult(Activity.RESULT_OK, Intent().putExtra(EXTRA_DRAFT, out.toJson().toString()))
            finish()
            return
        }
        store.save(out)
        RecipesSync.maybeSync(this, force = true)
        if (isNew) startActivity(Intent(this, RecipeActivity::class.java).putExtra(RecipeActivity.EXTRA_ID, out.id))
        finish()
    }

    companion object {
        const val EXTRA_ID = "recipe_id"
        const val EXTRA_DRAFT = "recipe_draft"
        const val EXTRA_TEXT = "recipe_text"
        const val EXTRA_PLAIN = "plain"
        private const val TIDY = "tidy"
        private const val PLAIN = "plain"
        private const val SCAN = "scan"
    }
}

/** The editor's converters: °F to °C, and cups of common ingredients to grams (Australian 250 mL cups). */
object Converter {
    fun fahrenheitToCelsius(text: String): String = Regex("(\\d{2,3})\\s*°?\\s*F\\b").replace(text) { m ->
        val f = m.groupValues[1].toInt()
        val raw = (f - 32) * 5.0 / 9.0
        // oven temperatures to the nearest 10 (350°F is 180°C on every oven dial), the rest to the nearest 5
        val c = if (raw >= 100) Math.round(raw / 10) * 10 else Math.round(raw / 5) * 5
        "$c°C"
    }

    private val GRAMS_PER_CUP = linkedMapOf(
        "plain flour" to 150, "self-raising flour" to 150, "self raising flour" to 150, "flour" to 150, "caster sugar" to 220,
        "brown sugar" to 200, "icing sugar" to 150, "sugar" to 220, "butter" to 250, "rice" to 200, "rolled oats" to 90, "oats" to 90,
        "cocoa" to 100, "milk" to 250, "water" to 250, "cream" to 250, "honey" to 340, "desiccated coconut" to 75, "coconut" to 75,
        "almond meal" to 100, "breadcrumbs" to 100, "grated cheese" to 100, "cheese" to 100, "chocolate chips" to 175, "sultanas" to 160,
    )

    /** "1½ cups plain flour" -> "225 g plain flour". Lines it doesn't know stay as they are. */
    fun cupsToGrams(text: String): String = text.lines().joinToString("\n") { line ->
        val p = IngredientParser.parse(line)
        val r = p.amountRange
        if (p.amount == null || r == null || !p.unit.lowercase(Locale.ROOT).startsWith("cup")) return@joinToString line
        val per = GRAMS_PER_CUP.entries.firstOrNull { p.item.contains(it.key) }?.value ?: return@joinToString line
        val g = (p.amount * per / 5).let { Math.round(it) * 5 }
        val liquid = p.item.contains("milk") || p.item.contains("water") || p.item.contains("cream")
        val unitEnd = line.indexOf(p.unit, r.last + 1).let { if (it < 0) r.last + 1 else it + p.unit.length }
        line.substring(0, r.first) + "$g " + (if (liquid) "ml" else "g") + line.substring(unitEnd)
    }
}
