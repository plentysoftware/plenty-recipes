package org.plentysoftware.recipes

import android.annotation.SuppressLint
import android.content.Intent
import android.content.res.ColorStateList
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import androidx.recyclerview.widget.RecyclerView
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.views.MyFloatingActionButton
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale

/**
 * Plenty Recipes' main screen, as designed: Recipes, Find, Plan and Books along the bottom. The top bar holds the
 * title, search (on Recipes), and settings, and on Recipes the All / Mine / Family / Favourites chips.
 */
class RecipesActivity : RecipesBaseActivity() {
    private val store by lazy { RecipeStore.get(this) }
    private val prefs by lazy { RecipesPrefs(this) }
    private lateinit var top: PlentyTopBar
    private lateinit var bottom: PlentyBottomBar
    private lateinit var list: RecyclerView
    private lateinit var fab: MyFloatingActionButton
    private val adapter = ViewsAdapter()
    private var tab = RECIPES
    private var recipes = listOf<Recipe>()

    // Recipes tab
    private var filter = ALL
    private var query = ""

    // Find tab
    private val withIngredients = ArrayList<String>()
    private var needAll = false
    private var maxMinutes = 0
    private val efforts = HashSet<Effort>()

    // Plan tab: the Monday (or first day) of the week shown
    private var weekStart = Calendar.getInstance()

    private val changed = { runOnUiThread { if (!isDestroyed) load() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        weekStart = startOfWeek(this, Calendar.getInstance())
        // first open: welcome, privacy, bring in a backup, join the household server
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
        val root = FrameLayout(this)
        val column = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        column.addView(top)
        // a phone: one column; a tablet or a phone turned sideways: recipes, days and books as tiles side by side
        val columns = Wide.columns(this)
        list = RecyclerView(this).apply {
            layoutManager = androidx.recyclerview.widget.GridLayoutManager(this@RecipesActivity, columns).apply {
                spanSizeLookup = object : androidx.recyclerview.widget.GridLayoutManager.SpanSizeLookup() {
                    override fun getSpanSize(position: Int) = if (this@RecipesActivity.adapter.isTile(position)) 1 else columns
                }
            }
            clipToPadding = false
            val p = Bits.dp(context, if (columns > 1) 8 else 12)
            // room for the + button over the end of the list; the bottom bar's height is added below
            setPadding(p, Bits.dp(context, 8), p, Bits.dp(context, 72))
            adapter = this@RecipesActivity.adapter
        }
        column.addView(list, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        bottom = PlentyBottomBar(this)
        column.addView(bottom)
        root.addView(column)
        fab = MyFloatingActionButton(this).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_plus_vector)
            contentDescription = getString(R.string.rc_add_recipe)
            setOnClickListener { plus() }
        }
        root.addView(fab, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.END))
        setContentView(root)
        top.enableSearch(getString(R.string.rc_search)) {
            query = it
            if (it.isNotEmpty() && tab != RECIPES) switchTo(RECIPES) else draw()
        }
        setTabs()
        bottom.onSelect = { switchTo(it) }
        bottom.onReselect = { list.smoothScrollToPosition(0) }
        PlentyUi.placeFab(fab, bottom)
        PlentyUi.padForBottomBar(list, bottom)
        RecipeStore.onChange(changed)
        if (savedInstanceState == null) handle(intent)
        else {
            // turned sideways (or brought back): the same tab and week, and a shared link isn't opened a second time
            filter = savedInstanceState.getString(STATE_FILTER) ?: filter
            savedInstanceState.getLong(STATE_WEEK, 0L).takeIf { it > 0 }?.let { weekStart = Calendar.getInstance().apply { timeInMillis = it } }
            savedInstanceState.getString(STATE_TAB)?.takeIf { it in setOf(RECIPES, FIND, PLAN, BOOKS) || (it == SHOP && shopTab == true) }?.let { switchTo(it) }
        }
    }

    /** Recipes, Find, Plan and Books, and Shop when the shopping list is kept here (Settings > Shopping list). */
    private var shopTab: Boolean? = null

    private fun setTabs() {
        val shop = ShopPrefs(this).showsTab()
        if (shop == shopTab) return
        shopTab = shop
        bottom.setTabs(listOfNotNull(
            PlentyBottomBar.Tab(RECIPES, R.drawable.rc_ic_recipes, getString(R.string.rc_tab_recipes)),
            PlentyBottomBar.Tab(FIND, org.fossify.commons.R.drawable.ic_search_vector, getString(R.string.rc_tab_find)),
            PlentyBottomBar.Tab(PLAN, R.drawable.rc_ic_plan, getString(R.string.rc_tab_plan)),
            PlentyBottomBar.Tab(BOOKS, R.drawable.rc_ic_books, getString(R.string.rc_tab_books)),
            if (shop) PlentyBottomBar.Tab(SHOP, R.drawable.rc_ic_basket, getString(R.string.rc_tab_shop)) else null,
        ), if (tab == SHOP && !shop) RECIPES else tab)
        if (tab == SHOP && !shop) tab = RECIPES
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(STATE_TAB, tab)
        outState.putLong(STATE_WEEK, weekStart.timeInMillis)
        outState.putString(STATE_FILTER, filter)
    }

    override fun onDestroy() {
        RecipeStore.removeListener(changed)
        super.onDestroy()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handle(intent)
    }

    /** A link or text shared to Plenty Recipes from another app: straight to Add. */
    private fun handle(i: Intent?) {
        if (i?.action == Intent.ACTION_SEND && i.type?.startsWith("text/") == true) {
            startActivity(Intent(this, AddActivity::class.java).putExtra(Intent.EXTRA_TEXT, i.getStringExtra(Intent.EXTRA_TEXT)).putExtra(Intent.EXTRA_SUBJECT, i.getStringExtra(Intent.EXTRA_SUBJECT)))
            i.action = null
        }
        // only this app's own tabs (another app can start this screen)
        i?.getStringExtra(EXTRA_TAB)?.takeIf { it in setOf(RECIPES, FIND, PLAN, BOOKS) || (it == SHOP && shopTab == true) }?.let { switchTo(it) }
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        bottom.colour()
        window.decorView.setBackgroundColor(getProperBackgroundColor())
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        fab.backgroundTintList = ColorStateList.valueOf(PlentyTheme.buttonColor(this))
        fab.imageTintList = ColorStateList.valueOf(PlentyTheme.onColor(PlentyTheme.buttonColor(this)))
        // the Shop tab comes and goes with the shopping list's settings
        setTabs()
        shopLoaded = false
        load()
        RecipesSync.maybeSync(this) { runOnUiThread { if (!isDestroyed) load() } }
    }

    override fun onBackPressedCompat(): Boolean = when {
        top.isSearching -> {
            top.clearSearch()
            true
        }
        tab == RECIPES && filter != ALL -> {
            filter = ALL
            draw()
            true
        }
        tab != RECIPES -> {
            switchTo(RECIPES)
            true
        }
        else -> false
    }

    private fun switchTo(t: String) {
        tab = t
        if (bottom.selected != t) bottom.select(t)
        draw()
        list.scrollToPosition(0)
    }

    private fun load() {
        ensureBackgroundThread {
            val all = try {
                store.all()
            } catch (_: Exception) {
                emptyList()
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                recipes = all
                draw()
            }
        }
    }

    // ------------------------------------------------------------------------------------------------ drawing

    private fun draw() {
        top.clearActions()
        top.setTitle(getString(when (tab) {
            FIND -> R.string.rc_tab_find
            PLAN -> R.string.rc_tab_plan
            BOOKS -> R.string.rc_tab_books
            SHOP -> R.string.rc_shop_title
            else -> R.string.rc_tab_recipes
        }))
        if (tab == RECIPES) top.addAction(org.fossify.commons.R.drawable.ic_sort_vector, getString(R.string.rc_sort)) { sortMenu(it) }
        if (tab == PLAN) top.addAction(R.drawable.rc_ic_pdf, getString(R.string.rc_pdf_week)) { RecipePdf.week(this, weekStart.clone() as Calendar) }
        top.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.rc_settings)) {
            startActivity(Intent(this, RecipesSettingsActivity::class.java))
        }
        if (tab == RECIPES && !top.isSearching) {
            val chips = listOf(ALL to getString(R.string.rc_all), MINE to getString(R.string.rc_mine), FAMILY to getString(R.string.rc_family), FAVOURITES to getString(R.string.rc_favourites)) +
                (if (filter.startsWith(BOOK)) listOf(filter to filter.removePrefix(BOOK)) else emptyList())
            top.setChips(chips, filter) {
                filter = it
                draw()
            }
        } else {
            top.slot.removeAllViews()
        }
        top.colour()
        // no + on Find, nor over the empty Recipes screen, whose own Add a recipe button it would cover (large text)
        fab.visibility = if (tab == FIND || tab == SHOP || (tab == RECIPES && recipes.isEmpty())) View.GONE else View.VISIBLE
        fab.contentDescription = getString(if (tab == PLAN) R.string.rc_add_meal else R.string.rc_add_recipe)
        adapter.submit(when (tab) {
            FIND -> findViews()
            PLAN -> planViews()
            BOOKS -> bookViews()
            SHOP -> shopViews()
            else -> recipeViews()
        })
    }

    private fun sorted(list: List<Recipe>): List<Recipe> = when (prefs.sort) {
        "az" -> list.sortedBy { it.name.lowercase() }
        "quick" -> list.sortedWith(compareBy<Recipe> { if (it.minutes == 0) Int.MAX_VALUE else it.minutes }.thenBy { it.name.lowercase() })
        // the ones not made for longest first (never made at the very top), to remember old favourites
        "cooked" -> CookingHistory.summary(this).let { h -> list.sortedWith(compareBy<Recipe> { h[it.id]?.first ?: 0L }.thenBy { it.name.lowercase() }) }
        else -> list.sortedByDescending { it.created }
    }

    private fun recipeViews(): List<View> {
        val out = ArrayList<View>()
        val q = query.trim().lowercase()
        val shown = sorted(recipes.filter {
            when {
                filter == MINE -> it.isMine && it.place != Recipe.PLACE_FAMILY
                filter == FAMILY -> !it.isMine || it.place == Recipe.PLACE_FAMILY || org.plentysoftware.share.Sharing.isShared(it.share)
                filter == FAVOURITES -> it.favourite
                filter.startsWith(BOOK) -> filter.removePrefix(BOOK) in it.books
                else -> true
            }
        }.filter { q.isEmpty() || q.split(' ').filter { w -> w.isNotBlank() }.all { w -> it.searchText.contains(w) } })
        if (q.isEmpty() && filter == ALL) {
            // a scan kept for later (or still reading in the background): one tap back into it
            ScanSession.load(this)
            if (!ScanSession.isEmpty) out.add(Bits.card(this) {
                background = PlentyUi.rounded(context, PlentyTheme.mix(PlentyUi.cardColor(context), PlentyTheme.buttonColor(context), 0.14f), 18)
                addView(PlentyUi.iconButton(context, R.drawable.rc_ic_books, getString(R.string.rc_scan_waiting), getProperTextColor()) {}.apply { isClickable = false; importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO })
                val words = if (ScanSession.reading) ScanSession.progress.ifEmpty { getString(R.string.rc_reading) } else ScanActivity.sizeWords(context)
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    addView(PlentyUi.text(context, getString(R.string.rc_scan_waiting), 0.95f, bold = true))
                    addView(PlentyUi.text(context, words, 0.8f).apply { alpha = 0.75f })
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                addView(PlentyUi.text(context, getString(R.string.rc_scan_carry_on), 0.9f, bold = true, color = PlentyTheme.readableAccent(PlentyTheme.buttonColor(context), PlentyUi.cardColor(context), PlentyTheme.highContrast(context))))
                contentDescription = getString(R.string.rc_scan_waiting) + ", " + words + ". " + getString(R.string.rc_scan_carry_on)
                Bits.clickable(this) { startActivity(Intent(this@RecipesActivity, ScanActivity::class.java).putExtra(ScanActivity.EXTRA_RESUME, true)) }
            })
            tonight()?.let { (entry, r) ->
                out.add(Bits.label(this, getString(R.string.rc_tonight)))
                out.add(Bits.recipeCard(this, r, slotName(entry.slot) + " · " + getString(R.string.rc_today)) { open(r) })
            }
            out.add(Bits.label(this, getString(R.string.rc_quick_picks)))
            out.add(Bits.flow(this, listOf(
                Bits.chip(this, getString(R.string.rc_under_30), false) { maxMinutes = 30; switchTo(FIND) },
                Bits.chip(this, getString(R.string.rc_effort_easy), false) { efforts.clear(); efforts.add(Effort.EASY); switchTo(FIND) },
                Bits.chip(this, getString(R.string.rc_favourites), false) { filter = FAVOURITES; draw() },
                Bits.chip(this, getString(R.string.rc_cook_with), false) { switchTo(FIND) },
            )))
            out.add(Bits.card(this) {
                background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 18, stroke = PlentyTheme.mix(getProperTextColor(), PlentyUi.cardColor(context), 0.6f))
                addView(PlentyUi.iconButton(context, R.drawable.rc_ic_pantry, getString(R.string.rc_pantry_title), getProperTextColor()) {}.apply { isClickable = false; importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO })
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    addView(PlentyUi.text(context, getString(R.string.rc_pantry_title), 0.95f, bold = true))
                    addView(PlentyUi.text(context, getString(R.string.rc_pantry_later), 0.8f).apply { alpha = 0.75f })
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                contentDescription = getString(R.string.rc_pantry_title) + ". " + getString(R.string.rc_pantry_later)
            })
        }
        if (recipes.isEmpty()) {
            out.add(emptyCard())
            return out
        }
        out.add(Bits.label(this, if (q.isNotEmpty()) getString(R.string.rc_found_n, shown.size) else resources.getQuantityString(R.plurals.rc_recipes_n, shown.size, shown.size)))
        shown.forEach { r -> out.add(Wide.tile(Bits.recipeCard(this, r) { open(r) })) }
        if (shown.isEmpty()) out.add(PlentyUi.text(this, getString(R.string.rc_nothing_found), 1f).apply {
            alpha = 0.7f
            gravity = Gravity.CENTER
            setPadding(0, Bits.dp(context, 32), 0, 0)
        })
        return out
    }

    private fun emptyCard(): View = Bits.card(this, vertical = true) {
        addView(PlentyUi.text(context, getString(R.string.rc_empty_title), 1.1f, bold = true))
        addView(PlentyUi.text(context, getString(R.string.rc_empty_body), 0.9f).apply { setPadding(0, Bits.dp(context, 6), 0, Bits.dp(context, 12)) })
        addView(Bits.button(context, getString(R.string.rc_add_recipe), true, org.fossify.commons.R.drawable.ic_plus_vector) { plus() })
    }

    private fun tonight(): Pair<PlanEntry, Recipe>? {
        val today = DAY.format(Date())
        val entries = store.plan().filter { it.day == today && it.recipeId.isNotEmpty() }
        val e = entries.firstOrNull { it.slot == PlanEntry.DINNER } ?: entries.lastOrNull() ?: return null
        val r = recipes.firstOrNull { it.id == e.recipeId } ?: return null
        return e to r
    }

    private fun sortMenu(anchor: View) {
        val now = prefs.sort
        PlentyMenu.show(anchor, listOf("recent" to R.string.rc_sort_recent, "az" to R.string.rc_sort_az, "quick" to R.string.rc_sort_quick, "cooked" to R.string.rc_sort_cooked).map { (key, words) ->
            PlentyListItem(getString(words), picked = now == key) {
                prefs.sort = key
                draw()
            }
        })
    }

    // ------------------------------------------------------------------------------------------------ Find

    private fun findViews(): List<View> {
        val out = ArrayList<View>()
        out.add(Bits.label(this, getString(R.string.rc_cook_with)))
        val field = Bits.field(this, getString(R.string.rc_add_ingredient)).apply {
            imeOptions = EditorInfo.IME_ACTION_DONE
            setOnEditorActionListener { v, _, _ ->
                v.text.toString().split(',').map { it.trim().lowercase() }.filter { it.isNotEmpty() }.forEach { if (it !in withIngredients) withIngredients.add(it) }
                v.text = ""
                draw()
                true
            }
        }
        out.add(Bits.card(this, vertical = true) {
            if (withIngredients.isNotEmpty()) addView(Bits.flow(context, withIngredients.map { ing ->
                Bits.chip(context, "$ing  ✕", true) {
                    withIngredients.remove(ing)
                    draw()
                }.apply { contentDescription = getString(R.string.rc_remove_x, ing) }
            }))
            addView(field, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            if (withIngredients.size > 1) addView(Bits.flow(context, listOf(
                Bits.chip(context, getString(R.string.rc_has_any), !needAll) { needAll = false; draw() },
                Bits.chip(context, getString(R.string.rc_has_all), needAll) { needAll = true; draw() },
            )).apply { setPadding(0, Bits.dp(context, 8), 0, 0) })
        })
        out.add(Bits.label(this, getString(R.string.rc_time_i_have)))
        out.add(Bits.flow(this, listOf(15, 30, 45, 60, 0).map { m ->
            Bits.chip(this, if (m == 0) getString(R.string.rc_any_time) else Durations.short(m), maxMinutes == m) { maxMinutes = m; draw() }
        }))
        out.add(Bits.label(this, getString(R.string.rc_effort)))
        out.add(Bits.flow(this, Effort.entries.map { e ->
            Bits.chip(this, Bits.effortName(this, e), e in efforts) {
                if (e in efforts) efforts.remove(e) else efforts.add(e)
                draw()
            }
        }))
        val results = recipes.mapNotNull { r ->
            if (maxMinutes > 0 && (r.minutes == 0 || r.minutes > maxMinutes)) return@mapNotNull null
            if (efforts.isNotEmpty() && r.effortOrGuess !in efforts) return@mapNotNull null
            if (withIngredients.isEmpty()) return@mapNotNull r to emptyList<String>()
            val hits = withIngredients.filter { w -> uses(r, w) }
            if (hits.isEmpty() || (needAll && hits.size < withIngredients.size)) null else r to hits
        }.sortedWith(compareByDescending<Pair<Recipe, List<String>>> { it.second.size }.thenBy { if (it.first.minutes == 0) 9999 else it.first.minutes })
        val nothingPicked = withIngredients.isEmpty() && maxMinutes == 0 && efforts.isEmpty()
        // a hint reads as a sentence; the count is the list's heading
        if (nothingPicked) out.add(PlentyUi.text(this, getString(R.string.rc_pick_something), 0.95f).apply { alpha = 0.75f; setPadding(Bits.dp(context, 6), Bits.dp(context, 16), Bits.dp(context, 6), Bits.dp(context, 6)) })
        else out.add(Bits.label(this, resources.getQuantityString(R.plurals.rc_recipes_n, results.size, results.size)))
        if (!nothingPicked) {
            results.forEach { (r, hits) ->
                val extra = if (hits.isEmpty()) null else getString(R.string.rc_uses_x, words(hits))
                out.add(Wide.tile(Bits.recipeCard(this, r, extra) { open(r) }))
            }
            if (results.isEmpty()) out.add(PlentyUi.text(this, getString(R.string.rc_find_nothing), 0.95f).apply { alpha = 0.7f; setPadding(Bits.dp(context, 6), Bits.dp(context, 12), 0, 0) })
        }
        return out
    }

    /** Does the recipe use this ingredient ("tomato" finds "cherry tomatoes", "tomato paste" and "tinned tomatoes")? */
    private fun uses(r: Recipe, word: String): Boolean {
        val w = word.lowercase().trim().removeSuffix("es").removeSuffix("s")
        if (w.isEmpty()) return false
        if (r.ingredients.any { !it.heading && it.parsed.item.contains(w) }) return true
        return r.name.lowercase().contains(w)
    }

    private fun words(list: List<String>): String = when (list.size) {
        1 -> list[0]
        2 -> getString(R.string.rc_x_and_y, list[0], list[1])
        else -> list.dropLast(1).joinToString(", ") + " " + getString(R.string.rc_and) + " " + list.last()
    }

    // ------------------------------------------------------------------------------------------------ Plan

    private fun planViews(): List<View> {
        val out = ArrayList<View>()
        val plan = store.plan()
        val end = (weekStart.clone() as Calendar).apply { add(Calendar.DAY_OF_YEAR, 6) }
        val title = SimpleDateFormat("d MMM", Locale.getDefault()).format(weekStart.time) + " – " + SimpleDateFormat("d MMM", Locale.getDefault()).format(end.time)
        out.add(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4))
            addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_chevron_left_vector, getString(R.string.rc_previous_week), getProperTextColor()) {
                weekStart.add(Calendar.DAY_OF_YEAR, -7)
                draw()
            })
            addView(PlentyUi.text(context, title, 1.1f, bold = true).apply { gravity = Gravity.CENTER }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_chevron_right_vector, getString(R.string.rc_next_week), getProperTextColor()) {
                weekStart.add(Calendar.DAY_OF_YEAR, 7)
                draw()
            })
        })
        val today = DAY.format(Date())
        val day = weekStart.clone() as Calendar
        val weekDays = ArrayList<String>()
        repeat(7) {
            val key = DAY.format(day.time)
            weekDays.add(key)
            val entries = plan.filter { it.day == key }.sortedBy { PlanEntry.SLOTS.indexOf(it.slot) }
            out.add(Wide.tile(dayCard(key, day.clone() as Calendar, entries, key == today)))
            day.add(Calendar.DAY_OF_YEAR, 1)
        }
        val weekRecipes = plan.filter { it.day in weekDays && it.recipeId.isNotEmpty() }.mapNotNull { e -> recipes.firstOrNull { it.id == e.recipeId } }
        val count = weekRecipes.sumOf { r -> r.ingredients.count { !it.heading } }
        if (count > 0) out.add(Bits.card(this) {
            background = PlentyUi.rounded(context, PlentyTheme.mix(PlentyUi.cardColor(context), PlentyTheme.buttonColor(context), 0.14f), 18)
            addView(LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                addView(PlentyUi.text(context, resources.getQuantityString(R.plurals.rc_week_ingredients, count, count), 1f, bold = true))
                addView(PlentyUi.text(context, getString(R.string.rc_week_list_info), 0.8f).apply { alpha = 0.8f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(Bits.button(context, getString(R.string.rc_list), true) { weekMenu(it, weekRecipes) })
        })
        return out
    }

    private fun dayCard(key: String, cal: Calendar, entries: List<PlanEntry>, isToday: Boolean): View = Bits.card(this) {
        if (isToday) background = PlentyUi.rounded(context, PlentyUi.cardColor(context), 18, stroke = PlentyTheme.buttonColor(context)).apply { setStroke(Bits.dp(context, 2), PlentyTheme.buttonColor(context)) }
        gravity = Gravity.TOP
        addView(LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            addView(PlentyUi.text(context, SimpleDateFormat("EEE", Locale.getDefault()).format(cal.time).uppercase(), 0.7f, bold = true).apply { alpha = 0.75f })
            addView(PlentyUi.text(context, cal.get(Calendar.DAY_OF_MONTH).toString(), 1.2f, bold = true))
        }, LinearLayout.LayoutParams(Bits.dp(context, 48), ViewGroup.LayoutParams.WRAP_CONTENT))
        val meals = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        for (e in entries) {
            val r = recipes.firstOrNull { it.id == e.recipeId }
            val name = r?.name ?: e.text.ifEmpty { getString(R.string.rc_untitled) }
            val row = LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                minimumHeight = Bits.dp(context, 48)
                addView(PlentyUi.text(context, slotName(e.slot), 0.75f, color = PlentyTheme.readableAccent(PlentyTheme.accentColor(context), PlentyUi.cardColor(context), PlentyTheme.highContrast(context)), bold = true), LinearLayout.LayoutParams(Bits.dp(context, 64), ViewGroup.LayoutParams.WRAP_CONTENT))
                addView(PlentyUi.text(context, name + if (e.from.isNotEmpty() && e.from != "me") " · " + e.from else "", 0.95f), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                contentDescription = slotName(e.slot) + ", " + name
                Bits.clickable(this) { if (r != null) open(r) else mealMenu(e, it) }
                setOnLongClickListener {
                    mealMenu(e, it)
                    true
                }
            }
            meals.addView(row)
        }
        val add = PlentyUi.text(context, "+ " + getString(R.string.rc_add_meal), 0.9f, color = PlentyTheme.readableAccent(PlentyTheme.buttonColor(context), PlentyUi.cardColor(context), PlentyTheme.highContrast(context)), bold = true).apply {
            minHeight = Bits.dp(context, 48)
            gravity = Gravity.CENTER_VERTICAL
            contentDescription = getString(R.string.rc_add_meal_on, SimpleDateFormat("EEEE d MMMM", Locale.getDefault()).format(cal.time))
            Bits.clickable(this) { addMeal(key) }
        }
        meals.addView(add)
        addView(meals, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
    }

    private fun slotName(slot: String) = getString(when (slot) {
        PlanEntry.BREAKFAST -> R.string.rc_breakfast
        PlanEntry.LUNCH -> R.string.rc_lunch
        PlanEntry.OTHER -> R.string.rc_other_meal
        else -> R.string.rc_dinner
    })

    private fun mealMenu(e: PlanEntry, anchor: View) {
        val r = recipes.firstOrNull { it.id == e.recipeId }
        PlentyMenu.show(anchor, listOfNotNull(
            if (r != null) PlentyListItem(getString(R.string.rc_open)) { open(r) } else null,
            PlentyListItem(getString(R.string.rc_move_day)) {
                PlanDialogs.pickDay(this, e.day) { day ->
                    // one that came from the server (your other phone's, or the household's) goes back changed
                    store.savePlan(store.plan().map { p -> if (p.id == e.id) p.copy(day = day, dirty = p.remote.isNotEmpty()) else p })
                    RecipesSync.maybeSync(this, force = true)
                }
            },
            PlentyListItem(getString(R.string.rc_remove_from_plan), danger = true) {
                store.savePlan(store.plan().filter { p -> p.id != e.id })
                if (e.remote.isNotEmpty()) RecipesSync.deleteRemote(this, RecipesSync.PLAN, e.remote)
                else RecipesSync.maybeSync(this, force = true)
            },
        ))
    }

    private fun addMeal(day: String) = PlanDialogs.addMeal(this, day, recipes) { RecipesSync.maybeSync(this, force = true) }

    /** The week's ingredients: onto the shopping list (names ready to change), as text to send, or a printable week. */
    private fun weekMenu(anchor: View, list: List<Recipe>) {
        PlentyMenu.show(anchor, listOf(
            PlentyListItem(getString(R.string.rc_shop_add_title), icon = R.drawable.rc_ic_basket) { ShopSheet.show(this, Shop.names(list.flatMap { r -> r.ingredients }), getString(R.string.rc_shop_week_title)) },
            PlentyListItem(getString(R.string.rc_week_send_text), icon = org.fossify.commons.R.drawable.ic_share_vector) { shoppingList(list) },
            PlentyListItem(getString(R.string.rc_pdf_week), icon = R.drawable.rc_ic_pdf) { RecipePdf.week(this, weekStart.clone() as Calendar) },
        ))
    }

    private fun shoppingList(list: List<Recipe>) {
        val text = ShoppingList.text(this, list)
        val chooser = Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text).putExtra(Intent.EXTRA_SUBJECT, getString(R.string.rc_week_list_title)), getString(R.string.rc_week_list_title))
        try {
            startActivity(chooser)
        } catch (_: Exception) {
            toast(org.fossify.commons.R.string.no_app_found)
        }
    }

    // ------------------------------------------------------------------------------------------------ Shop

    /** The Shop tab's list: this app's own, or Home Assistant's (read fresh each time the tab opens). */
    private var shopItems = listOf<ShopItem>()
    private var shopLoaded = false
    private var shopProblem: String? = null
    private var shopLoading = false

    private fun shopFromHa() = ShopPrefs(this).let { it.mode == ShopPrefs.HA && it.tabShows == ShopPrefs.MIRROR }

    private fun loadShop() {
        if (!shopFromHa()) {
            shopItems = LocalShop.items(this)
            shopLoaded = true
            shopProblem = null
            return
        }
        if (shopLoading) return
        shopLoading = true
        ensureBackgroundThread {
            val r = try {
                val (via, lists) = Shop.haLists(this) ?: throw java.io.IOException(getString(R.string.rc_shop_no_ha))
                val (entity, _) = Shop.pickList(this, lists) ?: throw java.io.IOException(getString(R.string.rc_shop_no_lists))
                Result.success(if (via == Shop.Via.SERVER) ServerHomeAssistant.items(this, entity) else HomeAssistant.items(this, entity))
            } catch (e: Exception) {
                Result.failure(e)
            }
            runOnUiThread {
                shopLoading = false
                if (isDestroyed) return@runOnUiThread
                shopLoaded = true
                shopItems = r.getOrDefault(emptyList())
                shopProblem = r.exceptionOrNull()?.message
                if (tab == SHOP) draw()
            }
        }
    }

    private fun shopChanged(change: () -> Unit) {
        ensureBackgroundThread {
            val problem = try {
                change()
                null
            } catch (e: Exception) {
                e.message ?: getString(R.string.rc_shop_no_ha)
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                if (problem != null) toast(problem)
                shopLoaded = false
                draw()
            }
        }
    }

    /** Which Home Assistant list, and how to reach it (for ticking things off on the Shop tab). */
    private fun haTarget(): Pair<Shop.Via, String> {
        val (via, lists) = Shop.haLists(this) ?: throw java.io.IOException(getString(R.string.rc_shop_no_ha))
        return via to (Shop.pickList(this, lists)?.first ?: throw java.io.IOException(getString(R.string.rc_shop_no_lists)))
    }

    private fun shopViews(): List<View> {
        val out = ArrayList<View>()
        val fromHa = shopFromHa()
        if (!shopLoaded) {
            loadShop()
            if (!shopLoaded) {
                out.add(PlentyUi.text(this, getString(R.string.rc_shop_loading), 0.95f).apply { alpha = 0.7f; gravity = Gravity.CENTER; setPadding(0, Bits.dp(context, 32), 0, 0) })
                return out
            }
        }
        out.add(PlentyUi.text(this, getString(if (fromHa) R.string.rc_shop_tab_ha else R.string.rc_shop_tab_here, ShopPrefs(this).haListName.ifEmpty { getString(R.string.rc_shop_ha_shopping) }), 0.85f).apply {
            alpha = 0.8f
            setPadding(Bits.dp(context, 6), Bits.dp(context, 8), Bits.dp(context, 6), Bits.dp(context, 8))
        })
        // add something by hand
        val field = Bits.field(this, getString(R.string.rc_shop_add_hint)).apply { imeOptions = EditorInfo.IME_ACTION_DONE }
        fun addTyped() {
            val n = field.text.toString().trim()
            if (n.isEmpty()) return
            field.setText("")
            if (fromHa) shopChanged {
                val (via, entity) = haTarget()
                if (via == Shop.Via.SERVER) ServerHomeAssistant.add(this, entity, ShopPrefs(this).haListName.ifEmpty { getString(R.string.rc_shop_ha_shopping) }, listOf(n))
                else HomeAssistant.add(this, entity, listOf(n))
            } else shopChanged { LocalShop.add(this, listOf(n)) }
        }
        field.setOnEditorActionListener { _, _, _ -> addTyped(); true }
        out.add(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            addView(field, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(Bits.button(context, getString(R.string.rc_shop_add), true, org.fossify.commons.R.drawable.ic_plus_vector) { addTyped() })
        })
        shopProblem?.let { p -> out.add(Bits.card(this) { addView(PlentyUi.text(context, p, 0.9f)) }) }
        val (toBuy, got) = shopItems.partition { !it.done }
        if (shopItems.isEmpty() && shopProblem == null) out.add(PlentyUi.text(this, getString(R.string.rc_shop_empty), 0.95f).apply { alpha = 0.7f; gravity = Gravity.CENTER; setPadding(Bits.dp(context, 12), Bits.dp(context, 32), Bits.dp(context, 12), 0) })
        fun row(item: ShopItem): View = Bits.card(this) {
            addView(android.widget.CheckBox(context).apply {
                isChecked = item.done
                text = item.name
                textSize = 16f
                setTextColor(getProperTextColor())
                alpha = if (item.done) 0.55f else 1f
                buttonTintList = ColorStateList.valueOf(PlentyTheme.buttonColor(context))
                minHeight = Bits.dp(context, 48)
                setOnCheckedChangeListener { _, on ->
                    if (fromHa) shopChanged {
                        val (via, entity) = haTarget()
                        if (via == Shop.Via.SERVER) ServerHomeAssistant.setDone(this@RecipesActivity, entity, listOf(item), on) else HomeAssistant.setDone(this@RecipesActivity, entity, item, on)
                    } else shopChanged { LocalShop.save(this@RecipesActivity, LocalShop.items(this@RecipesActivity).map { if (it.id == item.id) it.copy(done = on) else it }) }
                }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            if (!fromHa) addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_cross_vector, getString(R.string.rc_remove_x, item.name), getProperTextColor()) {
                shopChanged { LocalShop.save(this@RecipesActivity, LocalShop.items(this@RecipesActivity).filter { it.id != item.id }) }
            })
        }
        if (toBuy.isNotEmpty()) out.add(Bits.label(this, resources.getQuantityString(R.plurals.rc_shop_to_buy, toBuy.size, toBuy.size)))
        toBuy.forEach { out.add(Wide.tile(row(it))) }
        if (got.isNotEmpty()) {
            out.add(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                addView(Bits.label(this@RecipesActivity, resources.getQuantityString(R.plurals.rc_shop_got, got.size, got.size)), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                addView(Bits.chip(context, getString(R.string.rc_shop_clear_ticked), false) {
                    if (fromHa) shopChanged {
                        val (via, entity) = haTarget()
                        if (via == Shop.Via.SERVER) ServerHomeAssistant.clearDone(this@RecipesActivity, entity) else HomeAssistant.clearDone(this@RecipesActivity, entity)
                    } else shopChanged { LocalShop.save(this@RecipesActivity, LocalShop.items(this@RecipesActivity).filter { !it.done }) }
                })
            })
            got.forEach { out.add(Wide.tile(row(it))) }
        }
        if (!fromHa && shopItems.isNotEmpty()) out.add(Bits.button(this, getString(R.string.rc_shop_send_text), false, org.fossify.commons.R.drawable.ic_share_vector) {
            val text = getString(R.string.rc_shop_title) + "\n\n" + toBuy.joinToString("\n") { "- [ ] " + it.name }
            try {
                startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text), getString(R.string.rc_shop_title)))
            } catch (_: Exception) {
                toast(org.fossify.commons.R.string.no_app_found)
            }
        }.apply { layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@RecipesActivity, 16) } })
        out.add(PlentyUi.text(this, getString(if (fromHa) R.string.rc_shop_tab_ha_note else R.string.rc_shop_tab_here_note), 0.8f).apply { alpha = 0.7f; setPadding(Bits.dp(context, 6), Bits.dp(context, 16), Bits.dp(context, 6), 0) })
        return out
    }

    // ------------------------------------------------------------------------------------------------ Books

    private fun bookViews(): List<View> {
        val out = ArrayList<View>()
        out.add(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, Bits.dp(context, 4), 0, Bits.dp(context, 4))
            addView(Bits.button(context, getString(R.string.rc_new_book), true, org.fossify.commons.R.drawable.ic_plus_vector) { newBook() }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(Bits.button(context, getString(R.string.rc_import_pdf_book), false) {
                startActivity(Intent(this@RecipesActivity, ScanActivity::class.java).putExtra(ScanActivity.EXTRA_PDF, true))
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        })
        val books = store.books()
        if (books.isEmpty()) out.add(PlentyUi.text(this, getString(R.string.rc_no_books), 0.95f).apply { alpha = 0.75f; setPadding(Bits.dp(context, 6), Bits.dp(context, 16), Bits.dp(context, 6), 0) })
        for (b in books) {
            val inIt = recipes.count { b.name in it.books }
            out.add(Wide.tile(Bits.card(this) {
                addView(View(context).apply { background = PlentyUi.rounded(context, Bits.tint(context, b.name), 6) }, LinearLayout.LayoutParams(Bits.dp(context, 44), Bits.dp(context, 58)))
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(Bits.dp(context, 14), 0, 0, 0)
                    addView(PlentyUi.text(context, b.name, 1.05f, bold = true))
                    val kind = getString(when (b.kind) {
                        Book.KIND_SCANNED -> R.string.rc_book_scanned
                        Book.KIND_PDF -> R.string.rc_book_pdf
                        else -> R.string.rc_book_mine
                    })
                    addView(PlentyUi.text(context, kind + " · " + resources.getQuantityString(R.plurals.rc_recipes_n, inIt, inIt), 0.82f).apply { alpha = 0.75f })
                    BookShares.label(context, b)?.let { who ->
                        addView(PlentyUi.text(context, getString(R.string.rc_book_shared_x, who), 0.8f, color = PlentyTheme.readableAccent(PlentyTheme.buttonColor(context), PlentyUi.cardColor(context), PlentyTheme.highContrast(context)), bold = true))
                    }
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                // the book's menu where it can be seen (a long press does the same)
                addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_three_dots_vector, getString(R.string.rc_book_options_x, b.name), getProperTextColor()) { bookMenu(b, it) })
                contentDescription = b.name + ", " + resources.getQuantityString(R.plurals.rc_recipes_n, inIt, inIt) + (BookShares.label(context, b)?.let { ", " + getString(R.string.rc_book_shared_x, it) } ?: "")
                Bits.clickable(this) {
                    filter = BOOK + b.name
                    switchTo(RECIPES)
                }
                setOnLongClickListener {
                    bookMenu(b, it)
                    true
                }
            }))
        }
        out.add(Bits.card(this, vertical = true) {
            addView(PlentyUi.text(context, getString(R.string.rc_books_how), 0.95f, bold = true))
            addView(PlentyUi.text(context, getString(R.string.rc_books_how_body), 0.85f).apply { setPadding(0, Bits.dp(context, 6), 0, 0) })
        })
        return out
    }

    private fun newBook() = PlanDialogs.askName(this, getString(R.string.rc_new_book), "") { name ->
        store.addBook(Book(name))
        draw()
    }

    private fun bookMenu(b: Book, anchor: View) {
        val inIt = recipes.filter { r -> b.name in r.books }
        PlentyMenu.show(anchor, listOf(
            PlentyListItem(getString(R.string.rc_open)) {
                filter = BOOK + b.name
                switchTo(RECIPES)
            },
            PlentyListItem(getString(R.string.rc_share_book), icon = org.fossify.commons.R.drawable.ic_share_vector) { shareBook(b) },
            // once, to someone nearby (QR code over Wi-Fi) or through another app: every recipe in it as text
            PlentyListItem(getString(R.string.rc_send_book_once), enabled = inIt.isNotEmpty()) {
                org.plentysoftware.share.SendOnce(this, b.name, inIt.joinToString("\n\n") { RecipeText.toText(it) })
            },
            PlentyListItem(getString(R.string.rc_book_pdf_card), icon = R.drawable.rc_ic_pdf) { RecipePdf.book(this, b.name, inIt) },
            PlentyListItem(getString(R.string.rc_rename), icon = org.fossify.commons.R.drawable.ic_edit_vector) {
                PlanDialogs.askName(this, getString(R.string.rc_rename), b.name) { n -> ensureBackgroundThread { store.renameBook(b.name, n) } }
            },
            PlentyListItem(getString(R.string.rc_delete_book), icon = org.fossify.commons.R.drawable.ic_delete_vector, danger = true) {
                PlentyDialogs.show(this, getString(R.string.rc_delete_book), getString(R.string.rc_delete_book_body, b.name), getString(R.string.rc_delete_book), {
                    ensureBackgroundThread { store.deleteBook(b.name) }
                }, getString(org.fossify.commons.R.string.cancel))
            },
        ))
    }

    /** Shares a book: every recipe of yours in it goes with it, now and when added later. */
    private fun shareBook(b: Book) {
        if (!org.plentysoftware.connect.Connect.client(this).isJoined) {
            toast(R.string.rc_book_share_needs_connect)
            return
        }
        val now = if (org.plentysoftware.share.Sharing.isShared(b.share)) org.plentysoftware.share.ShareSheet.Place.FAMILY else org.plentysoftware.share.ShareSheet.Place.ACCOUNT
        org.plentysoftware.share.ShareSheet.show(this, getString(R.string.rc_share_book_x, b.name), b.share, now, allowDevice = false) { sh, _ ->
            ensureBackgroundThread {
                val moved = store.shareBook(b.name, sh)
                RecipesSync.maybeSync(this, force = true)
                runOnUiThread {
                    toast(when {
                        !org.plentysoftware.share.Sharing.isShared(sh) -> getString(R.string.rc_book_unshared)
                        moved > 0 -> resources.getQuantityString(R.plurals.rc_book_shared_moved, moved, moved)
                        else -> getString(R.string.rc_book_shared_done)
                    })
                }
            }
        }
    }

    // ------------------------------------------------------------------------------------------------ actions

    private fun plus() {
        when (tab) {
            PLAN -> addMeal(DAY.format(Date()))
            else -> startActivity(Intent(this, AddActivity::class.java).apply { if (filter.startsWith(BOOK)) putExtra(AddActivity.EXTRA_BOOK, filter.removePrefix(BOOK)) })
        }
    }

    private fun open(r: Recipe) = startActivity(Intent(this, RecipeActivity::class.java).putExtra(RecipeActivity.EXTRA_ID, r.id))

    private inner class ViewsAdapter : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
        private var views = listOf<View>()

        @SuppressLint("NotifyDataSetChanged")
        fun submit(list: List<View>) {
            views = list
            notifyDataSetChanged()
        }

        fun isTile(position: Int) = views.getOrNull(position)?.let { Wide.isTile(it) } == true

        override fun getItemCount() = views.size
        override fun getItemViewType(position: Int) = position
        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): RecyclerView.ViewHolder {
            val holder = FrameLayout(parent.context).apply { layoutParams = RecyclerView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT) }
            return object : RecyclerView.ViewHolder(holder) {}
        }

        override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
            val box = holder.itemView as FrameLayout
            box.removeAllViews()
            val v = views[position]
            (v.parent as? ViewGroup)?.removeView(v)
            // tiles side by side get a gap between them (one column: none, as before)
            val gap = if (Wide.isTile(v) && Wide.columns(box.context) > 1) Bits.dp(box.context, 4) else 0
            box.setPadding(gap, 0, gap, 0)
            box.addView(v)
        }
    }

    companion object {
        const val EXTRA_TAB = "plenty_tab"
        const val RECIPES = "recipes"
        const val FIND = "find"
        const val PLAN = "plan"
        const val BOOKS = "books"
        const val SHOP = "shop"
        private const val ALL = "\u0000all"
        private const val MINE = "\u0000mine"
        private const val FAMILY = "\u0000family"
        private const val FAVOURITES = "\u0000fav"
        private const val STATE_TAB = "tab"
        private const val STATE_WEEK = "week"
        private const val STATE_FILTER = "filter"
        private const val BOOK = "\u0000book:"
        val DAY = SimpleDateFormat("yyyy-MM-dd", Locale.US)

        /** The first day of [c]'s week: the first day of the week set in Settings > Format (or the region's). */
        fun startOfWeek(context: android.content.Context, c: Calendar): Calendar {
            val x = c.clone() as Calendar
            x.set(Calendar.HOUR_OF_DAY, 12)
            val first = org.plentysoftware.theme.PlentyRegion.firstDayOfWeek(context)
            while (x.get(Calendar.DAY_OF_WEEK) != first) x.add(Calendar.DAY_OF_YEAR, -1)
            return x
        }
    }
}
