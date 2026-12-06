package org.plentysoftware.recipes

import android.content.Context
import java.util.Locale
import kotlin.math.roundToInt

/**
 * Showing amounts the way you like them (Settings > Recipes and meal plan > Convert amounts, to the units in
 * Settings > Format): as the recipe wrote them, metric (grams, millilitres, °C) or US (cups, ounces, °F). The recipe itself never changes; only what's shown.
 * Spoons (tsp, tbsp) and things counted ("2 eggs") stay as they are. Cups are Australian (250 mL) going to metric,
 * and US (about 237 mL) coming from millilitres to US.
 */
object Amounts {
    const val AS_WRITTEN = "as_written"
    const val METRIC = "metric"
    const val US = "us"

    /** As written, or (Convert amounts on) Settings > Format's units: metric, or US cups and ounces. */
    private fun mode(c: Context): String = when {
        !RecipesPrefs(c).convert -> AS_WRITTEN
        org.plentysoftware.theme.PlentyRegion.metric(c) -> METRIC
        else -> US
    }

    /** An ingredient line, shown in the units picked. */
    fun show(c: Context, line: String): String = when (mode(c)) {
        METRIC -> toMetric(line)
        US -> toUs(line)
        else -> line
    }

    /** A step: oven temperatures in Settings > Format's temperature (when Convert amounts is on). */
    fun step(c: Context, text: String): String = when {
        !RecipesPrefs(c).convert -> text
        org.plentysoftware.theme.PlentyRegion.fahrenheit(c) -> celsiusToFahrenheit(text)
        else -> Converter.fahrenheitToCelsius(text)
    }

    private fun unitOf(u: String) = u.lowercase(Locale.ROOT).let { if (it.length > 3 && it.endsWith("s") && it != "glass") it.dropLast(1) else it }

    /** Swaps the amount and unit at the start of [line] for [amount] [unit] (both ends of a range). */
    private fun swap(line: String, p: IngredientParser.Parsed, convert: (Double) -> Double, unit: String): String {
        val r = p.amountRange ?: return line
        val a = p.amount ?: return line
        val unitEnd = line.indexOf(p.unit, r.last + 1).let { if (it < 0) r.last + 1 else it + p.unit.length }
        val shown = IngredientParser.format(convert(a)) + (p.amountTo?.let { "–" + IngredientParser.format(convert(it)) } ?: "")
        return line.substring(0, r.first) + shown + " " + unit + line.substring(unitEnd)
    }

    private fun round(v: Double, step: Double) = (v / step).roundToInt() * step

    fun toMetric(line: String): String {
        val p = IngredientParser.parse(line)
        if (p.amount == null || p.unit.isEmpty()) return line
        return when (unitOf(p.unit)) {
            "cup", "c" -> Converter.cupsToGrams(line).takeIf { it != line } ?: swap(line, p, { round(it * 250, 5.0) }, "ml")
            "ounce", "oz" -> swap(line, p, { round(it * 28.35, 5.0) }, "g")
            "pound", "lb", "lbs" -> if (p.amount * 453.6 >= 995) swap(line, p, { round(it * 0.4536, 0.05) }, "kg") else swap(line, p, { round(it * 453.6, 10.0) }, "g")
            "fl oz" -> swap(line, p, { round(it * 29.57, 5.0) }, "ml")
            "pt" -> swap(line, p, { round(it * 473.0, 10.0) }, "ml")
            "qt" -> swap(line, p, { round(it * 946.0, 10.0) }, "ml")
            else -> line
        }
    }

    fun toUs(line: String): String {
        val p = IngredientParser.parse(line)
        if (p.amount == null || p.unit.isEmpty()) return line
        return when (unitOf(p.unit)) {
            "gram", "g" -> if (p.amount >= 450) swap(line, p, { round(it / 453.6, 0.25) }, "lb") else swap(line, p, { round(it / 28.35, 0.25).coerceAtLeast(0.25) }, "oz")
            "kilogram", "kg" -> swap(line, p, { round(it * 2.2046, 0.25) }, "lb")
            "millilitre", "milliliter", "ml" -> when {
                p.amount >= 60 -> swap(line, p, { round(it / 236.6, 0.25) }, if (p.amount > 300) "cups" else "cup")
                p.amount >= 15 -> swap(line, p, { round(it / 14.8, 0.5) }, "tbsp")
                else -> swap(line, p, { round(it / 4.93, 0.25) }, "tsp")
            }
            "litre", "liter", "l" -> swap(line, p, { round(it * 4.227, 0.25) }, "cups")
            else -> line
        }
    }

    /** "180°C" -> "350°F" (oven dials go in 25s). */
    fun celsiusToFahrenheit(text: String): String = Regex("(\\d{2,3})\\s*°?\\s*C\\b").replace(text) { m ->
        val c = m.groupValues[1].toInt()
        val f = c * 9.0 / 5.0 + 32
        val shown = if (f >= 200) (f / 25).roundToInt() * 25 else (f / 5).roundToInt() * 5
        "$shown°F"
    }
}

/** The names of the nutrition values, as shown and in the editor. */
object NutritionNames {
    fun name(c: Context, key: String) = c.getString(when (key) {
        Nutrition.ENERGY -> R.string.rc_n_energy
        "protein" -> R.string.rc_n_protein
        "fat" -> R.string.rc_n_fat
        "saturatedFat" -> R.string.rc_n_saturated
        "carbohydrate" -> R.string.rc_n_carbs
        "sugar" -> R.string.rc_n_sugar
        "fibre" -> R.string.rc_n_fibre
        else -> R.string.rc_n_sodium
    })
}
