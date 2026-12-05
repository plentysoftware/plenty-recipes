package org.plentysoftware.recipes

import java.util.Locale
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Reads an ingredient line ("1½ cups (185 g) plain flour, sifted") into amount, unit, item and note, so recipes can
 * be scaled and searched by ingredient. Anything it can't read stays as words: the line itself is never changed.
 */
object IngredientParser {
    data class Parsed(
        /** The amount (the low end of a range like "2-3"), or null if there's no number. */
        val amount: Double?,
        /** The high end of a range, or null. */
        val amountTo: Double?,
        /** The unit as written ("cups"), or "". */
        val unit: String,
        /** The ingredient itself, lower case, without the amount, unit or note ("plain flour"). */
        val item: String,
        val note: String,
        /** Where the amount and unit are in the line (start, end), so they can be swapped when scaling. */
        val amountRange: IntRange?,
    )

    private val UNICODE_FRACTIONS = mapOf(
        '½' to 0.5, '⅓' to 1.0 / 3, '⅔' to 2.0 / 3, '¼' to 0.25, '¾' to 0.75, '⅕' to 0.2, '⅖' to 0.4, '⅗' to 0.6, '⅘' to 0.8,
        '⅙' to 1.0 / 6, '⅚' to 5.0 / 6, '⅛' to 0.125, '⅜' to 0.375, '⅝' to 0.625, '⅞' to 0.875,
    )

    /** Units, longest first so "tablespoons" wins over "tbs". */
    val UNITS: List<String> = listOf(
        "tablespoons", "tablespoon", "teaspoons", "teaspoon", "kilograms", "kilogram", "millilitres", "milliliters", "millilitre",
        "milliliter", "litres", "liters", "litre", "liter", "grams", "gram", "ounces", "ounce", "pounds", "pound", "cups", "cup",
        "pinches", "pinch", "dashes", "dash", "handfuls", "handful", "cloves", "clove", "slices", "slice", "pieces", "piece",
        "bunches", "bunch", "sprigs", "sprig", "stalks", "stalk", "sticks", "stick", "cans", "can", "tins", "tin", "packets",
        "packet", "jars", "jar", "heads", "head", "fillets", "fillet", "rashers", "rasher", "sheets", "sheet", "drops", "drop",
        "tbsp", "tbs", "tsp", "kg", "ml", "mL", "lb", "lbs", "oz", "g", "l", "L", "cm", "mm", "qt", "pt", "fl oz", "c",
    ).sortedByDescending { it.length }

    private val NUMBER = "(?:\\d+\\s+\\d+/\\d+|\\d+/\\d+|\\d+(?:[.,]\\d+)?(?:\\s*[½⅓⅔¼¾⅕⅖⅗⅘⅙⅚⅛⅜⅝⅞])?|[½⅓⅔¼¾⅕⅖⅗⅘⅙⅚⅛⅜⅝⅞])"
    private val LEAD = Regex("^\\s*($NUMBER)(?:\\s*(?:-|–|to)\\s*($NUMBER))?")

    fun number(raw: String): Double? {
        val s = raw.trim().replace(',', '.')
        if (s.isEmpty()) return null
        UNICODE_FRACTIONS[s.last()]?.let { frac ->
            val whole = s.dropLast(1).trim()
            return if (whole.isEmpty()) frac else whole.toDoubleOrNull()?.plus(frac)
        }
        val mixed = Regex("^(\\d+)\\s+(\\d+)/(\\d+)$").find(s)
        if (mixed != null) {
            val (w, n, d) = mixed.destructured
            return if (d.toInt() == 0) null else w.toDouble() + n.toDouble() / d.toDouble()
        }
        val frac = Regex("^(\\d+)/(\\d+)$").find(s)
        if (frac != null) {
            val (n, d) = frac.destructured
            return if (d.toInt() == 0) null else n.toDouble() / d.toDouble()
        }
        return s.toDoubleOrNull()
    }

    fun parse(line: String): Parsed {
        val text = line.trim().removePrefix("-").removePrefix("•").removePrefix("*").trim()
        val lead = LEAD.find(text)
        var amount: Double? = null
        var to: Double? = null
        var rest = text
        var range: IntRange? = null
        val offset = line.indexOf(text).coerceAtLeast(0)
        if (lead != null) {
            amount = number(lead.groupValues[1])
            to = lead.groupValues[2].takeIf { it.isNotEmpty() }?.let { number(it) }
            rest = text.substring(lead.range.last + 1)
            range = (offset + lead.range.first)..(offset + lead.range.last)
        }
        var unit = ""
        val trimmed = rest.trimStart()
        if (amount != null) {
            for (u in UNITS) {
                if (trimmed.startsWith(u) && (trimmed.length == u.length || !trimmed[u.length].isLetter())) {
                    unit = u
                    rest = trimmed.substring(u.length).trimStart('.', ' ')
                    break
                }
            }
        }
        // "(185 g)" after the unit is a second measure, not part of the item
        rest = rest.replace(Regex("^\\s*\\([^)]*\\)\\s*"), "").trim()
        rest = rest.removePrefix("of ").trim()
        var note = ""
        val comma = rest.indexOf(',')
        if (comma > 0) {
            note = rest.substring(comma + 1).trim()
            rest = rest.substring(0, comma).trim()
        }
        val paren = Regex("\\(([^)]*)\\)").find(rest)
        if (paren != null) {
            note = listOf(paren.groupValues[1].trim(), note).filter { it.isNotEmpty() }.joinToString(", ")
            rest = rest.removeRange(paren.range).trim()
        }
        return Parsed(amount, to, unit, rest.lowercase(Locale.ROOT).trim(), note, range)
    }

    /** Units of size, not amount ("a 20 cm tin"): never scaled. */
    private val SIZES = setOf("cm", "mm")

    /** An amount with a unit anywhere in a line ("Butter, 125 g", "(185 g)", "salt, ½ tsp"). */
    private val MEASURE: Regex by lazy {
        val units = UNITS.filter { it !in SIZES }.joinToString("|") { Regex.escape(it) }
        Regex("(?<![\\p{L}\\d.,/])($NUMBER)(?:\\s*(?:-|–|to)\\s*($NUMBER))?(?=\\s*(?:$units)(?![\\p{L}]))")
    }

    /**
     * The line with its amounts multiplied ("2 cups (500 ml) milk" × 1.5 = "3 cups (750 ml) milk"): the amount at the
     * start, and every other amount with a unit, wherever it is ("Butter, 125 g"). Sizes ("a 20 cm tin") and lines
     * without a number stay as they are.
     */
    fun scale(line: String, factor: Double): String {
        if (abs(factor - 1.0) < 1e-6) return line
        val p = parse(line)
        val spots = ArrayList<Triple<IntRange, Double, Double?>>()
        val lead = p.amountRange
        if (lead != null && p.amount != null && p.unit !in SIZES) spots.add(Triple(lead, p.amount, p.amountTo))
        for (m in MEASURE.findAll(line)) {
            if (lead != null && m.range.first <= lead.last) continue
            val a = number(m.groupValues[1]) ?: continue
            spots.add(Triple(m.range, a, m.groupValues[2].takeIf { it.isNotEmpty() }?.let { number(it) }))
        }
        var out = line
        for ((r, a, to) in spots.sortedByDescending { it.first.first }) {
            out = out.replaceRange(r, format(a * factor) + (to?.let { "–" + format(it * factor) } ?: ""))
        }
        return out
    }

    /** 1.5 -> "1½", 0.333 -> "⅓", 250.0 -> "250", 2.25 -> "2¼", 1.7 -> "1.7". */
    fun format(v: Double): String {
        if (v <= 0) return "0"
        val whole = v.toLong()
        val frac = v - whole
        val nice = listOf(0.0 to "", 0.125 to "⅛", 0.25 to "¼", 1.0 / 3 to "⅓", 0.5 to "½", 2.0 / 3 to "⅔", 0.75 to "¾", 1.0 to "")
        for ((f, s) in nice) {
            if (abs(frac - f) < 0.02) {
                val w = if (f == 1.0) whole + 1 else whole
                return when {
                    s.isEmpty() -> w.toString()
                    w == 0L -> s
                    else -> "$w$s"
                }
            }
        }
        if (v >= 10) return v.roundToInt().toString()
        return String.format(Locale.ROOT, "%.1f", v).trimEnd('0').trimEnd('.')
    }

    /** "plain flour" -> ["plain flour", "flour"]: the item and its last word, to match a search for "flour". */
    fun keyWords(item: String): List<String> {
        val words = item.split(Regex("[^\\p{L}]+")).filter { it.length > 2 }
        return (listOf(item) + words).distinct()
    }
}
