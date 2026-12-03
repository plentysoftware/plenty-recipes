package org.plentysoftware.recipes

import android.app.Activity
import android.app.DatePickerDialog
import android.content.Context
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.extensions.getProperTextColor
import java.util.Calendar
import java.util.Locale

/** The small questions: which meal, which recipe, which day, what name. */
object PlanDialogs {
    fun askName(a: Activity, title: String, start: String, done: (String) -> Unit) {
        val field = EditText(a).apply {
            hint = a.getString(R.string.rc_name)
            isSingleLine = true
            setTextColor(a.getProperTextColor())
            setText(start)
            setSelection(start.length)
        }
        val box = FrameLayout(a).apply {
            val p = PlentyUi.dp(a, 20)
            setPadding(p, PlentyUi.dp(a, 8), p, 0)
            addView(field)
        }
        androidx.appcompat.app.AlertDialog.Builder(a)
            .setTitle(title)
            .setView(box)
            .setPositiveButton(org.fossify.commons.R.string.ok) { _, _ -> field.text.toString().trim().takeIf { it.isNotEmpty() }?.let(done) }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(a)
    }

    fun pickDay(a: Activity, current: String, done: (String) -> Unit) {
        val c = Calendar.getInstance()
        try {
            RecipesActivity.DAY.parse(current)?.let { c.time = it }
        } catch (_: Exception) {
        }
        DatePickerDialog(a, { _, y, m, d ->
            val x = Calendar.getInstance()
            x.set(y, m, d, 12, 0)
            done(RecipesActivity.DAY.format(x.time))
        }, c.get(Calendar.YEAR), c.get(Calendar.MONTH), c.get(Calendar.DAY_OF_MONTH)).show()
    }

    /** Which meal, then which recipe (or just words, like "Leftovers" or "Takeaway"). */
    fun addMeal(a: Activity, day: String, recipes: List<Recipe>, recipeFirst: Recipe? = null, done: () -> Unit) {
        val slots = PlanEntry.SLOTS
        val names = slots.map { slotName(a, it) }.toTypedArray()
        androidx.appcompat.app.AlertDialog.Builder(a)
            .setTitle(R.string.rc_which_meal)
            .setItems(names) { _, i ->
                val slot = slots[i]
                if (recipeFirst != null) {
                    RecipeStore.get(a).addToPlan(PlanEntry(day = day, slot = slot, recipeId = recipeFirst.id))
                    done()
                } else pickRecipe(a, recipes) { r, text ->
                    RecipeStore.get(a).addToPlan(PlanEntry(day = day, slot = slot, recipeId = r?.id.orEmpty(), text = text))
                    done()
                }
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(a)
    }

    fun slotName(c: Context, slot: String) = c.getString(when (slot) {
        PlanEntry.BREAKFAST -> R.string.rc_breakfast
        PlanEntry.LUNCH -> R.string.rc_lunch
        PlanEntry.OTHER -> R.string.rc_other_meal
        else -> R.string.rc_dinner
    })

    /** A searchable list of recipes, with "Just write it" for meals that aren't recipes. */
    fun pickRecipe(a: Activity, recipes: List<Recipe>, done: (Recipe?, String) -> Unit) {
        val box = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            val p = PlentyUi.dp(a, 16)
            setPadding(p, PlentyUi.dp(a, 4), p, 0)
        }
        val search = EditText(a).apply {
            hint = a.getString(R.string.rc_search_or_write)
            isSingleLine = true
            setTextColor(a.getProperTextColor())
        }
        box.addView(search)
        val listBox = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        val scroll = ScrollView(a).apply { addView(listBox) }
        box.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, PlentyUi.dp(a, 360)))
        var dialog: androidx.appcompat.app.AlertDialog? = null
        fun fill() {
            listBox.removeAllViews()
            val q = search.text.toString().trim().lowercase(Locale.ROOT)
            if (q.isNotEmpty()) listBox.addView(PlentyUi.text(a, a.getString(R.string.rc_just_write, search.text.toString().trim()), 1f, bold = true).apply {
                minHeight = PlentyUi.dp(a, 48)
                gravity = android.view.Gravity.CENTER_VERTICAL
                Bits.clickable(this) {
                    dialog?.dismiss()
                    done(null, search.text.toString().trim())
                }
            })
            recipes.filter { q.isEmpty() || it.searchText.contains(q) }.sortedBy { it.name.lowercase() }.take(80).forEach { r ->
                listBox.addView(PlentyUi.text(a, r.name, 1f).apply {
                    minHeight = PlentyUi.dp(a, 48)
                    gravity = android.view.Gravity.CENTER_VERTICAL
                    Bits.clickable(this) {
                        dialog?.dismiss()
                        done(r, "")
                    }
                })
            }
        }
        search.addTextChangedListener(object : android.text.TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = fill()
            override fun afterTextChanged(s: android.text.Editable?) {}
        })
        fill()
        dialog = androidx.appcompat.app.AlertDialog.Builder(a)
            .setTitle(R.string.rc_which_recipe)
            .setView(box)
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(a)
    }
}

/** The week's shopping list: every ingredient, the same ones added up where the units match. */
object ShoppingList {
    fun lines(list: List<Recipe>): List<String> {
        data class Key(val item: String, val unit: String)
        val sums = LinkedHashMap<Key, Double>()
        val loose = LinkedHashSet<String>()
        for (r in list) for (i in r.ingredients) {
            if (i.heading) continue
            val p = i.parsed
            if (p.amount != null && p.item.isNotEmpty()) {
                val u = p.unit.lowercase(Locale.ROOT)
                // "cup" and "cups" are the same unit
                val k = Key(p.item, if (u.length > 3 && u.endsWith("s") && u.dropLast(1) in IngredientParser.UNITS) u.dropLast(1) else u)
                sums[k] = (sums[k] ?: 0.0) + p.amount
            } else loose.add(i.text.trim())
        }
        return sums.map { (k, v) ->
            val unit = if (v > 1 && (k.unit + "s") in IngredientParser.UNITS) k.unit + "s" else k.unit
            listOf(IngredientParser.format(v), unit, k.item).filter { it.isNotEmpty() }.joinToString(" ")
        }.sorted() + loose.sorted()
    }

    fun text(c: Context, list: List<Recipe>): String =
        c.getString(R.string.rc_week_list_title) + "\n\n" + lines(list).joinToString("\n") { "- [ ] $it" } +
            "\n\n" + c.getString(R.string.rc_for_meals, list.joinToString(", ") { it.name })
}
