package org.plentysoftware.recipes

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.text.format.DateUtils
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.UUID

/** One time something was cooked: the recipe (and its name then, in case it's deleted later) and when. */
data class Cooked(val id: String = UUID.randomUUID().toString(), val recipeId: String, val name: String, val at: Long = System.currentTimeMillis(), val serves: Int = 0) {
    fun toJson(): JSONObject = JSONObject().put("id", id).put("recipe", recipeId).put("name", name).put("at", at).apply { if (serves > 0) put("serves", serves) }

    companion object {
        fun fromJson(o: JSONObject) = Cooked(o.optString("id").ifEmpty { UUID.randomUUID().toString() }, o.optString("recipe"), o.optString("name"), o.optLong("at"), o.optInt("serves"))
    }
}

/**
 * Cooking history: "We cooked this" adds today, and each recipe shows when it was last made. Kept with your recipes
 * (in Move your data and backups), on this phone.
 */
object CookingHistory {
    private val lock = Any()
    private fun file(c: Context) = File(File(c.filesDir, "Recipes").apply { mkdirs() }, "history.json")

    fun all(c: Context): List<Cooked> = synchronized(lock) {
        try {
            val a = JSONArray(file(c).readText())
            (0 until a.length()).map { Cooked.fromJson(a.getJSONObject(it)) }.sortedByDescending { it.at }
        } catch (_: Exception) {
            emptyList()
        }
    }

    private fun save(c: Context, list: List<Cooked>) = synchronized(lock) {
        val f = file(c)
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeText(JSONArray(list.sortedByDescending { it.at }.map { it.toJson() }).toString(1))
        if (!tmp.renameTo(f)) {
            f.writeText(tmp.readText())
            tmp.delete()
        }
    }

    /** "We cooked this": today (once a day per recipe: a second tap the same day doesn't count twice). */
    fun add(c: Context, r: Recipe, serves: Int = 0): Boolean = synchronized(lock) {
        val now = all(c)
        val today = DAY.format(Date())
        if (now.any { it.recipeId == r.id && DAY.format(Date(it.at)) == today }) return false
        save(c, now + Cooked(recipeId = r.id, name = r.name, serves = serves))
        widgetsChanged(c)
        true
    }

    fun remove(c: Context, id: String) = synchronized(lock) { save(c, all(c).filter { it.id != id }) }

    fun clear(c: Context) = synchronized(lock) { save(c, emptyList()) }

    /** Brought in from a backup: the ones not here already. */
    fun merge(c: Context, list: List<Cooked>) = synchronized(lock) {
        val now = all(c)
        save(c, now + list.filter { x -> now.none { it.id == x.id || (it.recipeId == x.recipeId && DAY.format(Date(it.at)) == DAY.format(Date(x.at))) } })
    }

    /** When each recipe was last cooked, and how many times. */
    fun summary(c: Context): Map<String, Pair<Long, Int>> = all(c).groupBy { it.recipeId }.mapValues { (_, l) -> l.maxOf { it.at } to l.size }

    /** "Last cooked 3 days ago · 5 times", or null when it's never been cooked. */
    fun words(c: Context, recipeId: String, summary: Map<String, Pair<Long, Int>> = summary(c)): String? {
        val (at, n) = summary[recipeId] ?: return null
        val ago = if (DAY.format(Date(at)) == DAY.format(Date())) c.getString(R.string.rc_today).lowercase(Locale.getDefault())
            else DateUtils.getRelativeTimeSpanString(at, System.currentTimeMillis(), DateUtils.DAY_IN_MILLIS).toString().lowercase(Locale.getDefault())
        return c.getString(R.string.rc_last_cooked_x, ago) + if (n > 1) " · " + c.resources.getQuantityString(R.plurals.rc_cooked_times, n, n) else ""
    }

    private fun widgetsChanged(c: Context) = try {
        TodayWidget.update(c)
    } catch (_: Exception) {
    }

    private val DAY = SimpleDateFormat("yyyy-MM-dd", Locale.US)
}

/** Settings > Cooking history: everything cooked, newest first, by month. Tap one to open its recipe. */
class HistoryActivity : RecipesBaseActivity() {
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(R.string.rs_history))
        top.addAction(org.fossify.commons.R.drawable.ic_delete_vector, getString(R.string.rc_history_clear)) { clear() }
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val p = Bits.dp(context, 12)
            setPadding(p, Bits.dp(context, 8), p, Bits.dp(context, 24))
        }
        val scroll = ScrollView(this).apply { addView(Wide.centred(col, 720)) }
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        PlentyUi.padForBottomBar(scroll)
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        window.decorView.setBackgroundColor(getProperBackgroundColor())
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        draw()
    }

    private fun draw() {
        col.removeAllViews()
        val list = CookingHistory.all(this)
        col.addView(PlentyUi.text(this, getString(R.string.rc_history_info), 0.88f).apply { alpha = 0.8f; setPadding(Bits.dp(context, 6), Bits.dp(context, 8), Bits.dp(context, 6), Bits.dp(context, 4)) })
        if (list.isEmpty()) {
            col.addView(PlentyUi.text(this, getString(R.string.rc_history_empty), 1f).apply { gravity = Gravity.CENTER; alpha = 0.7f; setPadding(0, Bits.dp(context, 40), 0, 0) })
            return
        }
        val store = RecipeStore.get(this)
        val month = SimpleDateFormat("MMMM yyyy", Locale.getDefault())
        val day = SimpleDateFormat("EEE d MMM", Locale.getDefault())
        list.groupBy { month.format(Date(it.at)) }.forEach { (m, items) ->
            col.addView(Bits.label(this, m))
            for (h in items) {
                val r = store.get(h.recipeId)
                col.addView(Bits.card(this) {
                    addView(Bits.photo(this@HistoryActivity, r ?: Recipe(name = h.name), 44, 12))
                    addView(LinearLayout(context).apply {
                        orientation = LinearLayout.VERTICAL
                        setPadding(Bits.dp(context, 12), 0, 0, 0)
                        addView(PlentyUi.text(context, r?.name ?: h.name, 1f, bold = true))
                        addView(PlentyUi.text(context, day.format(Date(h.at)) + if (r == null) " · " + getString(R.string.rc_history_gone) else "", 0.82f).apply { alpha = 0.75f })
                    }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                    addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_cross_vector, getString(R.string.rc_history_remove_x, h.name), context.getProperTextColor()) {
                        CookingHistory.remove(this@HistoryActivity, h.id)
                        draw()
                    })
                    contentDescription = (r?.name ?: h.name) + ", " + day.format(Date(h.at))
                    if (r != null) Bits.clickable(this) { startActivity(Intent(this@HistoryActivity, RecipeActivity::class.java).putExtra(RecipeActivity.EXTRA_ID, r.id)) }
                })
            }
        }
    }

    private fun clear() {
        if (CookingHistory.all(this).isEmpty()) return
        org.plentysoftware.ui.PlentyAlertBuilder(this)
            .setTitle(R.string.rc_history_clear)
            .setMessage(R.string.rc_history_clear_body)
            .setPositiveButton(R.string.rc_history_clear) { _, _ ->
                CookingHistory.clear(this)
                toast(R.string.rc_history_cleared)
                draw()
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }
}
