package org.plentysoftware.recipes

import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.BitmapFactory
import android.graphics.Typeface
import android.net.Uri
import android.os.Bundle
import android.text.SpannableString
import android.text.Spanned
import android.text.style.StyleSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.CheckBox
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.plentysoftware.share.ShareSheet
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.File
import java.util.Date

/**
 * One recipe: its photo, time, effort and serves (change serves and every amount changes), the ingredients to tick
 * off, the method with a timer button on every step that has a time in it, and Start cooking / Add to plan.
 */
class RecipeActivity : RecipesBaseActivity() {
    private val store by lazy { RecipeStore.get(this) }
    private var recipe: Recipe? = null
    private var serves = 0
    private var showMethod = false
    private val ticked = HashSet<Int>()
    private var cameraFile: File? = null

    private val pickPhoto = registerForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri -> if (uri != null) setPhoto(uri) }
    private val takePhoto = registerForActivityResult(ActivityResultContracts.TakePicture()) { ok ->
        // the camera's file is always the same one, so it's found even when the app was closed behind the camera
        if (ok) (cameraFile ?: File(File(cacheDir, "camera"), "photo.jpg")).takeIf { it.exists() }?.let { setPhoto(Uri.fromFile(it)) }
    }

    private val changed = { runOnUiThread { if (!isDestroyed) load() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        RecipeStore.onChange(changed)
        savedInstanceState?.getIntegerArrayList("ticked")?.let { ticked.addAll(it) }
        showMethod = savedInstanceState?.getBoolean("method") ?: false
        serves = savedInstanceState?.getInt("serves") ?: 0
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putIntegerArrayList("ticked", ArrayList(ticked))
        outState.putBoolean("method", showMethod)
        outState.putInt("serves", serves)
    }

    override fun onDestroy() {
        RecipeStore.removeListener(changed)
        super.onDestroy()
    }

    override fun onResume() {
        super.onResume()
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(getProperBackgroundColor())
        load()
    }

    private fun load() {
        val r = store.get(intent.getStringExtra(EXTRA_ID).orEmpty())
        if (r == null) {
            finish()
            return
        }
        recipe = r
        if (serves == 0) serves = r.serves
        draw(r)
    }

    private val factor get() = recipe?.let { if (it.serves > 0 && serves > 0) serves.toDouble() / it.serves else 1.0 } ?: 1.0

    private fun draw(r: Recipe) {
        val page = getProperBackgroundColor()
        val ink = getProperTextColor()
        val root = FrameLayout(this).apply { setBackgroundColor(page) }
        val scroll = ScrollView(this).apply { isFillViewport = true }
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(0, 0, 0, Bits.dp(context, 100)) }
        scroll.addView(col)
        root.addView(scroll)

        // the photo, with the buttons over it
        val hero = FrameLayout(this)
        // side by side on a tablet (or a phone turned sideways): the ingredients next to the method
        val twoPanes = Wide.twoPanes(this)
        val heroH = Bits.dp(this, if (twoPanes) 300 else 230)
        hero.background = PlentyUi.rounded(this, Bits.tint(this, r.name), 28, top = false)
        hero.clipToOutline = true
        val img = ImageView(this).apply {
            scaleType = ImageView.ScaleType.CENTER_INSIDE
            setImageResource(R.drawable.rc_ic_pot)
            imageTintList = ColorStateList.valueOf(PlentyTheme.mix(Bits.tint(context, r.name), 0xFF000000.toInt(), 0.45f))
            val p = Bits.dp(context, 64)
            setPadding(p, p, p, p)
            contentDescription = getString(R.string.rc_photo_of, r.name)
        }
        hero.addView(img, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        store.photoFile(r.photo)?.let { f ->
            ensureBackgroundThread {
                val b = try {
                    val o = BitmapFactory.Options().apply { inSampleSize = 1 }
                    BitmapFactory.decodeFile(f.path, o)
                } catch (_: Exception) {
                    null
                }
                if (b != null) runOnUiThread {
                    img.setPadding(0, 0, 0, 0)
                    img.imageTintList = null
                    img.scaleType = ImageView.ScaleType.CENTER_CROP
                    img.setImageBitmap(b)
                }
            }
        }
        val buttons = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            val p = Bits.dp(context, 12)
            setPadding(p, p, p, p)
        }
        fun round(icon: Int, desc: String, tint: Int = 0xFF1E2419.toInt(), onClick: (View) -> Unit) = PlentyUi.iconButton(this, icon, desc, tint, onClick).apply {
            background = PlentyUi.rounded(context, 0xEEFFFFFF.toInt(), 24)
            layoutParams = LinearLayout.LayoutParams(Bits.dp(context, 48), Bits.dp(context, 48)).apply { marginStart = Bits.dp(context, 6) }
        }
        buttons.addView(round(org.fossify.commons.R.drawable.ic_arrow_left_vector, getString(R.string.rc_back)) { finish() }.apply { (layoutParams as LinearLayout.LayoutParams).marginStart = 0 })
        buttons.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        buttons.addView(round(if (r.favourite) org.fossify.commons.R.drawable.ic_heart_vector else R.drawable.rc_ic_heart_outline,
            getString(if (r.favourite) R.string.rc_unfavourite else R.string.rc_favourite), PlentyTheme.buttonColor(this)) {
            store.save(r.copy(favourite = !r.favourite, dirty = r.dirty), touch = false)
        })
        if (r.isMine) buttons.addView(round(org.fossify.commons.R.drawable.ic_share_vector, getString(R.string.rc_share)) { share(r) })
        if (!r.viewOnly) buttons.addView(round(org.fossify.commons.R.drawable.ic_edit_vector, getString(R.string.rc_edit)) { edit(r) })
        buttons.addView(round(org.fossify.commons.R.drawable.ic_three_dots_vector, getString(R.string.rc_more)) { more(r, it) })
        ViewCompat.setOnApplyWindowInsetsListener(buttons) { v, insets ->
            val t = insets.getInsets(WindowInsetsCompat.Type.statusBars()).top
            v.setPadding(v.paddingLeft, Bits.dp(v.context, 12) + t, v.paddingRight, v.paddingBottom)
            insets
        }
        hero.addView(buttons, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP))
        if (!r.viewOnly) hero.addView(Bits.chip(this, getString(R.string.rc_change_photo), false) { photoMenu(it) }.apply {
            background = PlentyUi.rounded(context, 0xEEFFFFFF.toInt(), 18)
            setTextColor(0xFF1E2419.toInt())
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.END).apply { setMargins(0, 0, Bits.dp(this@RecipeActivity, 14), Bits.dp(this@RecipeActivity, 14)) })
        col.addView(hero, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, heroH + Bits.dp(this, 24)))

        val body = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val p = Bits.dp(context, 20)
            setPadding(p, Bits.dp(context, 16), p, 0)
        }
        col.addView(Wide.centred(body, 1100))
        body.addView(PlentyUi.text(this, r.name, 1.5f, bold = true).apply { ViewCompat.setAccessibilityHeading(this, true) })
        val sub = listOfNotNull(Bits.whose(this, r), r.sourceName.ifEmpty { null }).joinToString(" · ")
        if (sub.isNotEmpty()) body.addView(PlentyUi.text(this, sub, 0.85f).apply { alpha = 0.8f; setPadding(0, Bits.dp(context, 4), 0, 0) })
        // shared through a book as well as (or instead of) on its own
        val viaBooks = store.sharedBooks(r)
        if (viaBooks.isNotEmpty()) body.addView(PlentyUi.text(this, getString(R.string.rc_shared_through_books, viaBooks.joinToString(", ") { it.name }), 0.85f,
            color = PlentyTheme.readableAccent(PlentyTheme.buttonColor(this), page, PlentyTheme.highContrast(this)), bold = true).apply { setPadding(0, Bits.dp(context, 4), 0, 0) })
        if (r.description.isNotEmpty()) body.addView(PlentyUi.text(this, r.description, 0.92f).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })

        // time, effort, serves
        val facts = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(0, Bits.dp(context, 14), 0, 0) }
        fun fact(label: String, value: String) = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 14)
            setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 8), Bits.dp(context, 8))
            addView(PlentyUi.text(context, label, 0.75f).apply { alpha = 0.75f })
            addView(PlentyUi.text(context, value, 1.05f, bold = true))
            contentDescription = "$label: $value"
        }
        val lp = { LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { marginEnd = Bits.dp(this@RecipeActivity, 8) } }
        facts.addView(fact(getString(R.string.rc_time), Durations.short(r.minutes).ifEmpty { "–" }), lp())
        facts.addView(fact(getString(R.string.rc_effort), Bits.effortName(this, r.effortOrGuess)), lp())
        val servesBox = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 14)
            setPadding(Bits.dp(context, 10), Bits.dp(context, 6), Bits.dp(context, 6), Bits.dp(context, 6))
            addView(PlentyUi.text(context, getString(R.string.rc_serves), 0.75f).apply { alpha = 0.75f })
            val row = LinearLayout(context).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
            row.addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_minus_vector, getString(R.string.rc_fewer_serves), ink) {
                if (serves > 1) { serves--; draw(r) }
            }.apply { layoutParams = LinearLayout.LayoutParams(Bits.dp(context, 48), Bits.dp(context, 48)) })
            row.addView(PlentyUi.text(context, if (serves > 0) serves.toString() else "–", 1.05f, bold = true).apply { gravity = Gravity.CENTER; contentDescription = getString(R.string.rc_serves_n, serves) },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_plus_vector, getString(R.string.rc_more_serves), ink) {
                serves = if (serves == 0) 1 else serves + 1
                if (r.serves == 0) toast(R.string.rc_no_serves_set)
                draw(r)
            }.apply { layoutParams = LinearLayout.LayoutParams(Bits.dp(context, 48), Bits.dp(context, 48)) })
            addView(row)
        }
        facts.addView(servesBox, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1.25f))
        body.addView(facts)

        // when it was last made, and "We cooked this"
        body.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, Bits.dp(context, 10), 0, 0)
            addView(PlentyUi.text(context, CookingHistory.words(context, r.id) ?: getString(R.string.rc_never_cooked), 0.88f).apply { alpha = 0.8f },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(Bits.chip(context, getString(R.string.rc_we_cooked_this), false) { cooked(r) }.apply {
                contentDescription = getString(R.string.rc_we_cooked_this_desc)
            })
        })

        // Ingredients | Method: one at a time on a phone, side by side when there's room
        val nIng = r.ingredients.count { !it.heading }
        val extrasTo: LinearLayout
        if (twoPanes) {
            val panes = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(0, Bits.dp(context, 8), 0, 0) }
            val left = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
            val right = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
            left.addView(Bits.label(this, getString(R.string.rc_ingredients_n, nIng)))
            ingredients(r, left, ink)
            shopButton(r, left)
            right.addView(Bits.label(this, getString(R.string.rc_method_n, r.steps.size)))
            steps(r, right)
            panes.addView(left, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.42f).apply { marginEnd = Bits.dp(this@RecipeActivity, 28) })
            panes.addView(right, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.58f))
            body.addView(panes)
            extrasTo = right
        } else {
            val switcher = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 14)
                setPadding(Bits.dp(context, 3), Bits.dp(context, 3), Bits.dp(context, 3), Bits.dp(context, 3))
            }
            listOf(false to getString(R.string.rc_ingredients_n, nIng), true to getString(R.string.rc_method_n, r.steps.size)).forEach { (m, label) ->
                switcher.addView(Bits.chip(this, label, showMethod == m) {
                    showMethod = m
                    draw(r)
                }.apply { background = if (showMethod == m) PlentyUi.rounded(context, PlentyTheme.buttonColor(context), 12) else null }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            }
            body.addView(switcher, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@RecipeActivity, 14) })
            if (!showMethod) {
                ingredients(r, body, ink)
                shopButton(r, body)
            } else steps(r, body)
            extrasTo = body
        }
        if (r.notes.isNotEmpty()) {
            extrasTo.addView(Bits.label(this, getString(R.string.rc_notes)))
            extrasTo.addView(PlentyUi.text(this, r.notes, 0.95f))
        }
        if (r.nutrition.isNotEmpty() && RecipesPrefs(this).showNutrition) nutrition(r, extrasTo)
        if (r.sourceUrl.isNotEmpty()) {
            extrasTo.addView(Bits.label(this, getString(R.string.rc_source)))
            extrasTo.addView(PlentyUi.text(this, r.sourceUrl, 0.9f, color = PlentyTheme.readableAccent(PlentyTheme.buttonColor(this), page, PlentyTheme.highContrast(this))).apply {
                Bits.clickable(this) {
                    try {
                        // only web links (a recipe shared with you could name anything)
                        if (r.sourceUrl.startsWith("https://", true) || r.sourceUrl.startsWith("http://", true)) startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(r.sourceUrl)))
                    } catch (_: Exception) {
                    }
                }
            })
        }
        if (r.tags.isNotEmpty() || r.books.isNotEmpty()) {
            extrasTo.addView(Bits.label(this, getString(R.string.rc_tags_books)))
            extrasTo.addView(Bits.flow(this, r.books.map { b -> Bits.chip(this, b, false) { startActivity(Intent(this, RecipesActivity::class.java).putExtra(RecipesActivity.EXTRA_TAB, RecipesActivity.BOOKS)) } } +
                r.tags.map { t -> Bits.chip(this, "#$t", false) { } }))
        }

        // Start cooking / Add to plan
        val bar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(page)
            val p = Bits.dp(context, 16)
            setPadding(p, Bits.dp(context, 10), p, Bits.dp(context, 14))
            addView(Bits.button(context, getString(R.string.rc_start_cooking), true, org.fossify.commons.R.drawable.ic_play_vector) {
                startActivity(Intent(this@RecipeActivity, CookActivity::class.java).putExtra(CookActivity.EXTRA_ID, r.id).putExtra(CookActivity.EXTRA_SERVES, serves))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.3f).apply { marginEnd = Bits.dp(context, 8) })
            addView(Bits.button(context, getString(R.string.rc_add_to_plan), false) {
                PlanDialogs.pickDay(this@RecipeActivity, RecipesActivity.DAY.format(Date())) { day ->
                    PlanDialogs.addMeal(this@RecipeActivity, day, emptyList(), r) {
                        toast(R.string.rc_added_to_plan)
                        RecipesSync.maybeSync(this@RecipeActivity, force = true)
                    }
                }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
        ViewCompat.setOnApplyWindowInsetsListener(bar) { v, insets ->
            val b = insets.getInsets(WindowInsetsCompat.Type.navigationBars()).bottom
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, Bits.dp(v.context, 14) + b)
            insets
        }
        // the bar's background goes edge to edge; its buttons stay a comfortable width on a tablet
        val barBox = FrameLayout(this).apply { setBackgroundColor(page) }
        barBox.addView(Wide.centred(bar, 720), FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(barBox, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM))
        val keepScroll = (window.decorView.findViewWithTag<ScrollView>("scroll"))?.scrollY ?: 0
        scroll.tag = "scroll"
        setContentView(root)
        scroll.post { scroll.scrollTo(0, keepScroll) }
    }

    /** The ingredients, ticked off as you go, scaled to the serves picked. */
    private fun ingredients(r: Recipe, to: LinearLayout, ink: Int) {
        r.ingredients.forEachIndexed { i, ing ->
            if (ing.heading) {
                to.addView(Bits.label(this, ing.text))
                return@forEachIndexed
            }
            val line = Amounts.show(this, IngredientParser.scale(ing.text, factor))
            to.addView(CheckBox(this).apply {
                text = bolded(line)
                // a long press puts just this one on the shopping list
                setOnLongClickListener {
                    ShopSheet.show(this@RecipeActivity, listOfNotNull(Shop.name(ing.text).ifEmpty { null }), getString(R.string.rc_shop_add_one))
                    true
                }
                textSize = 16f
                setTextColor(ink)
                buttonTintList = ColorStateList.valueOf(PlentyTheme.buttonColor(context))
                minHeight = Bits.dp(context, 48)
                isChecked = i in ticked
                alpha = if (isChecked) 0.55f else 1f
                setOnCheckedChangeListener { v, on ->
                    if (on) ticked.add(i) else ticked.remove(i)
                    v.alpha = if (on) 0.55f else 1f
                }
            })
        }
        if (r.ingredients.isEmpty()) to.addView(PlentyUi.text(this, getString(R.string.rc_no_ingredients), 0.95f).apply { alpha = 0.7f; setPadding(0, Bits.dp(context, 12), 0, 0) })
    }

    /** The method, a step at a time. */
    private fun steps(r: Recipe, to: LinearLayout) {
        r.steps.forEachIndexed { i, s -> to.addView(stepView(r, i, s)) }
        if (r.steps.isEmpty()) to.addView(PlentyUi.text(this, getString(R.string.rc_no_steps), 0.95f).apply { alpha = 0.7f; setPadding(0, Bits.dp(context, 12), 0, 0) })
    }

    /** The amount in bold: "**2 cups** plain flour". */
    private fun bolded(line: String): CharSequence {
        val p = IngredientParser.parse(line)
        val r = p.amountRange ?: return line
        val s = SpannableString(line)
        var end = r.last + 1
        if (p.unit.isNotEmpty()) {
            val u = line.indexOf(p.unit, end)
            if (u in end..end + 2) end = u + p.unit.length
        }
        s.setSpan(StyleSpan(Typeface.BOLD), r.first, end.coerceAtMost(line.length), Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        return s
    }

    private fun stepView(r: Recipe, i: Int, text: String): View = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        setPadding(0, Bits.dp(context, 12), 0, 0)
        val accent = PlentyTheme.shownBarColor(context)
        addView(PlentyUi.text(context, (i + 1).toString(), 0.85f, color = PlentyTheme.onColor(accent), bold = true).apply {
            gravity = Gravity.CENTER
            background = PlentyUi.rounded(context, accent, 14)
        }, LinearLayout.LayoutParams(Bits.dp(context, 28), Bits.dp(context, 28)).apply { marginEnd = Bits.dp(context, 12) })
        val col = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        col.addView(PlentyUi.text(context, Amounts.step(context, text), 1f))
        val times = Durations.find(text)
        if (times.isNotEmpty()) col.addView(Bits.flow(context, times.map { t ->
            Bits.chip(context, getString(R.string.rc_start_timer_x, t.words), false) {
                startTimer(t.seconds, r.name + " · " + getString(R.string.rc_step_n, i + 1), r.id, i) {
                    toast(getString(R.string.rc_timer_started, t.words))
                }
            }.apply { contentDescription = getString(R.string.rc_start_timer_x, t.words) }
        }).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
        addView(col, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
    }

    // ------------------------------------------------------------------------------------------------ actions

    private fun edit(r: Recipe) = startActivity(Intent(this, EditorActivity::class.java).putExtra(EditorActivity.EXTRA_ID, r.id))

    private fun share(r: Recipe) {
        val place = when (r.place) {
            Recipe.PLACE_FAMILY -> ShareSheet.Place.FAMILY
            Recipe.PLACE_DEVICE -> ShareSheet.Place.DEVICE
            else -> ShareSheet.Place.ACCOUNT
        }
        // a recipe in a shared book is shared with it, so it can't be kept on this phone only
        ShareSheet.show(this, r.name, r.share, place, allowDevice = store.sharedBooks(r).isEmpty()) { share, p ->
            val newPlace = when (p) {
                ShareSheet.Place.FAMILY -> Recipe.PLACE_FAMILY
                ShareSheet.Place.DEVICE -> Recipe.PLACE_DEVICE
                else -> Recipe.PLACE_ACCOUNT
            }
            store.save(r.copy(share = share, place = newPlace, dirty = r.remote.isNotEmpty()), touch = false)
            RecipesSync.maybeSync(this, force = true)
        }
    }

    private fun more(r: Recipe, anchor: View) {
        PlentyMenu.show(anchor, listOfNotNull(
            PlentyListItem(getString(R.string.rc_shop_add_title), icon = R.drawable.rc_ic_basket) { ShopSheet.show(this, Shop.names(r.ingredients)) },
            PlentyListItem(getString(R.string.rc_we_cooked_this), icon = R.drawable.rc_ic_cooked) { cooked(r) },
            PlentyListItem(getString(R.string.rc_pdf_card), icon = R.drawable.rc_ic_pdf) { RecipePdf.recipe(this, r, serves) },
            // Share with someone, once: to a phone nearby (QR code over Wi-Fi) or through another app
            PlentyListItem(getString(R.string.rc_send_once), icon = org.fossify.commons.R.drawable.ic_share_vector) { org.plentysoftware.share.SendOnce(this, r.name, RecipeText.toText(r)) },
            PlentyListItem(getString(R.string.rc_share_as_text), icon = R.drawable.rc_ic_text) {
                try {
                    startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_SUBJECT, r.name).putExtra(Intent.EXTRA_TEXT, RecipeText.toText(r)), r.name))
                } catch (_: Exception) {
                    toast(org.fossify.commons.R.string.no_app_found)
                }
            },
            PlentyListItem(getString(R.string.rc_add_to_book), icon = R.drawable.rc_ic_books) { addToBook(r) },
            if (!r.viewOnly) PlentyListItem(getString(R.string.rc_make_copy)) {
                val copy = r.copy(id = java.util.UUID.randomUUID().toString(), name = getString(R.string.rc_copy_of, r.name), remote = "", rev = 0, dirty = false, owner = "",
                    viewOnly = false, share = "private", place = Recipe.PLACE_ACCOUNT, created = System.currentTimeMillis())
                store.save(copy)
                startActivity(Intent(this, RecipeActivity::class.java).putExtra(EXTRA_ID, copy.id))
            } else null,
            if (r.isMine || !r.viewOnly) PlentyListItem(getString(R.string.rc_delete), icon = org.fossify.commons.R.drawable.ic_delete_vector, danger = true) {
                ConfirmationDialog(this, getString(R.string.rc_delete_confirm, r.name, RecipeStore.BIN_DAYS), 0, R.string.rc_delete, org.fossify.commons.R.string.cancel) {
                    store.trash(r.id)
                    if (r.remote.isNotEmpty()) RecipesSync.deleteRemote(this, RecipesSync.RECIPES, r.remote) else RecipesSync.maybeSync(this, force = true)
                    finish()
                }
            } else null,
        ))
    }

    /** "Add to shopping list": every ingredient, each name ready to change before it's added. */
    private fun shopButton(r: Recipe, to: LinearLayout) {
        if (r.ingredients.none { !it.heading }) return
        to.addView(Bits.button(this, getString(R.string.rc_shop_add_title), false, R.drawable.rc_ic_basket) { ShopSheet.show(this, Shop.names(r.ingredients)) },
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@RecipeActivity, 10) })
        to.addView(PlentyUi.text(this, getString(R.string.rc_shop_long_press_tip), 0.78f).apply { alpha = 0.7f; setPadding(Bits.dp(context, 4), Bits.dp(context, 6), 0, 0) })
    }

    /** Nutrition for one serve, as a small panel. */
    private fun nutrition(r: Recipe, to: LinearLayout) {
        to.addView(Bits.label(this, getString(R.string.rc_nutrition_per_serve)))
        to.addView(Bits.card(this, vertical = true) {
            Nutrition.KEYS.forEach { k ->
                val v = r.nutrition[k] ?: return@forEach
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.HORIZONTAL
                    setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4))
                    addView(PlentyUi.text(context, NutritionNames.name(context, k), 0.92f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                    addView(PlentyUi.text(context, v, 0.92f, bold = true))
                    contentDescription = NutritionNames.name(context, k) + ": " + v
                })
            }
        })
        to.addView(PlentyUi.text(this, getString(R.string.rc_nutrition_note), 0.75f).apply { alpha = 0.7f; setPadding(Bits.dp(context, 4), Bits.dp(context, 4), 0, 0) })
    }

    /** "We cooked this": today goes in the cooking history (once a day). */
    private fun cooked(r: Recipe) {
        ensureBackgroundThread {
            val added = CookingHistory.add(this, r, serves)
            runOnUiThread {
                toast(if (added) R.string.rc_cooked_added else R.string.rc_cooked_already)
                if (!isDestroyed) recipe?.let { draw(it) }
            }
        }
    }

    /** Which books it's in: a tick box for each (the same rows as the rest of the app), and New book. */
    private fun addToBook(r: Recipe) {
        val books = store.books().map { it.name }
        val box = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(Bits.dp(context, 20), Bits.dp(context, 4), Bits.dp(context, 20), 0) }
        val ticks = books.map { name ->
            CheckBox(this).apply {
                text = name
                textSize = 16f
                setTextColor(getProperTextColor())
                buttonTintList = ColorStateList.valueOf(PlentyTheme.buttonColor(context))
                minHeight = Bits.dp(context, 48)
                isChecked = name in r.books
            }.also { box.addView(it) }
        }
        var dialog: androidx.appcompat.app.AlertDialog? = null
        box.addView(Bits.button(this, getString(R.string.rc_new_book), false, org.fossify.commons.R.drawable.ic_plus_vector) {
            dialog?.dismiss()
            PlanDialogs.askName(this, getString(R.string.rc_new_book), "") { n ->
                store.addBook(Book(n))
                store.save(r.copy(books = (r.books + n).distinct(), dirty = r.remote.isNotEmpty()))
            }
        }.apply { layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@RecipeActivity, 8) } })
        dialog = PlentyAlertBuilder(this)
            .setTitle(R.string.rc_add_to_book)
            .setView(ScrollView(this).apply { addView(box) })
            .setPositiveButton(org.fossify.commons.R.string.ok) { _, _ ->
                val picked = books.filterIndexed { i, _ -> ticks[i].isChecked }
                store.save(r.copy(books = picked, dirty = r.remote.isNotEmpty()))
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    private fun photoMenu(anchor: View) {
        val r = recipe ?: return
        PlentyMenu.show(anchor, listOfNotNull(
            PlentyListItem(getString(R.string.rc_take_photo), icon = org.fossify.commons.R.drawable.ic_camera_vector) {
                // the camera app takes it; Android asks this app to have the camera permission first
                handlePermission(org.fossify.commons.helpers.PERMISSION_CAMERA) { granted ->
                    if (!granted) {
                        toast(R.string.rc_camera_needed)
                        return@handlePermission
                    }
                    try {
                        val f = File(cacheDir, "camera").apply { mkdirs() }.let { d -> File(d, "photo.jpg") }
                        cameraFile = f
                        takePhoto.launch(FileProvider.getUriForFile(this, "$packageName.provider", f))
                    } catch (_: Exception) {
                        toast(org.fossify.commons.R.string.no_app_found)
                    }
                }
            },
            PlentyListItem(getString(R.string.rc_pick_photo), icon = R.drawable.rc_ic_import) { pickPhoto.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) },
            if (r.photo.isNotEmpty()) PlentyListItem(getString(R.string.rc_remove_photo), icon = org.fossify.commons.R.drawable.ic_delete_vector, danger = true) {
                store.save(r.copy(photo = "", dirty = r.remote.isNotEmpty()))
            } else null,
        ))
    }

    private fun setPhoto(uri: Uri) {
        val r = recipe ?: return
        ensureBackgroundThread {
            val name = try {
                contentResolver.openInputStream(uri)?.use { it.readBytes() }?.let { store.savePhoto(it) }
            } catch (_: Exception) {
                null
            } ?: if (uri.scheme == "file") uri.path?.let { p -> store.savePhoto(File(p).readBytes()) } else null
            runOnUiThread {
                if (name == null) toast(R.string.rc_cant_read_photo)
                else {
                    store.save(r.copy(photo = name, dirty = r.remote.isNotEmpty()))
                    RecipesSync.maybeSync(this, force = true)
                }
            }
        }
    }

    companion object {
        const val EXTRA_ID = "recipe_id"
    }
}
