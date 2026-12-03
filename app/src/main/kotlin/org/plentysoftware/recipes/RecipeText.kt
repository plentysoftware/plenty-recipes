package org.plentysoftware.recipes

import java.util.Locale

/** Times in words: "20 minutes", "1 hr 30 min", "1½ hours", "PT1H30M". */
object Durations {
    data class Found(val seconds: Int, val range: IntRange, val words: String)

    private val UNIT = "(hours?|hrs?|h|minutes?|mins?|m|seconds?|secs?|s)"
    private val NUM = "(\\d+(?:[.,]\\d+)?\\s*[½¼¾]?|[½¼¾])"
    private val ONE = Regex("$NUM\\s*(?:-|–|to)?\\s*(?:\\d+(?:[.,]\\d+)?)?\\s*$UNIT\\b", RegexOption.IGNORE_CASE)
    private val PAIR = Regex("$NUM\\s*(hours?|hrs?|h)\\b\\s*(?:and\\s+)?$NUM\\s*(minutes?|mins?|m)\\b", RegexOption.IGNORE_CASE)

    private fun unitSeconds(u: String): Int = when (u.lowercase(Locale.ROOT).first()) {
        'h' -> 3600
        'm' -> 60
        else -> 1
    }

    /**
     * Every time mentioned in a step, in order: "Simmer for 20-25 minutes" gives 20 minutes (the shorter end, so
     * nothing burns). A bare "m" or "s" only counts after a number with no space ("20m"), so "2 small onions" isn't one.
     */
    fun find(text: String): List<Found> {
        val out = ArrayList<Found>()
        val taken = BooleanArray(text.length)
        for (m in PAIR.findAll(text)) {
            val h = IngredientParser.number(m.groupValues[1]) ?: continue
            val min = IngredientParser.number(m.groupValues[3]) ?: continue
            out.add(Found((h * 3600 + min * 60).toInt(), m.range, m.value.trim()))
            for (i in m.range) taken[i] = true
        }
        for (m in ONE.findAll(text)) {
            if (m.range.any { taken[it] }) continue
            val unit = m.groupValues[2]
            if (unit.length == 1 && m.value.contains(' ')) continue
            val after = m.range.last + 1
            if (after < text.length && text[after].isLetter()) continue
            val n = IngredientParser.number(m.groupValues[1]) ?: continue
            val secs = (n * unitSeconds(unit)).toInt()
            if (secs <= 0 || secs > 48 * 3600) continue
            out.add(Found(secs, m.range, m.value.trim()))
        }
        return out.sortedBy { it.range.first }
    }

    /** ISO 8601 durations as recipe websites give them ("PT1H30M", "P0DT0H45M"): minutes, or 0. */
    fun isoMinutes(iso: String?): Int {
        if (iso.isNullOrBlank()) return 0
        val m = Regex("^P(?:(\\d+)D)?(?:T(?:(\\d+(?:\\.\\d+)?)H)?(?:(\\d+(?:\\.\\d+)?)M)?(?:(\\d+(?:\\.\\d+)?)S)?)?$", RegexOption.IGNORE_CASE).find(iso.trim())
            ?: return wordsMinutes(iso)
        val d = m.groupValues[1].toDoubleOrNull() ?: 0.0
        val h = m.groupValues[2].toDoubleOrNull() ?: 0.0
        val min = m.groupValues[3].toDoubleOrNull() ?: 0.0
        val s = m.groupValues[4].toDoubleOrNull() ?: 0.0
        return (d * 1440 + h * 60 + min + s / 60).toInt()
    }

    /** "1 hr 10 mins", "45 minutes": minutes, or 0. */
    fun wordsMinutes(text: String?): Int {
        if (text.isNullOrBlank()) return 0
        text.trim().toIntOrNull()?.let { return it }
        return find(text).sumOf { it.seconds } / 60
    }

    /** 25 -> "25 min", 70 -> "1 hr 10", 120 -> "2 hr". */
    fun short(minutes: Int): String = when {
        minutes <= 0 -> ""
        minutes < 60 -> "$minutes min"
        minutes % 60 == 0 -> "${minutes / 60} hr"
        else -> "${minutes / 60} hr ${minutes % 60}"
    }

    /** A timer's time left: "4:05", "1:02:09". */
    fun clock(ms: Long): String {
        val total = ((ms + 999) / 1000).coerceAtLeast(0)
        val h = total / 3600
        val m = (total / 60) % 60
        val s = total % 60
        return if (h > 0) String.format(Locale.ROOT, "%d:%02d:%02d", h, m, s) else String.format(Locale.ROOT, "%d:%02d", m, s)
    }
}

/**
 * Turns recipe text (pasted, or read from a photo or PDF) into recipes: finds the name, the ingredients, the method
 * and the serves and times, and, for a scanned cookbook, where one recipe ends and the next begins.
 */
object RecipeText {
    private val ING_HEAD = Regex("^\\s*(ingredients?|you will need|you'll need|what you need)\\s*:?\\s*$", RegexOption.IGNORE_CASE)
    private val METHOD_HEAD = Regex("^\\s*(method|directions?|instructions?|preparation|steps?|how to make( it)?)\\s*:?\\s*$", RegexOption.IGNORE_CASE)
    private val NOTES_HEAD = Regex("^\\s*(notes?|tips?|cook'?s notes?|variations?)\\s*:?\\s*$", RegexOption.IGNORE_CASE)
    private val SERVES = Regex("\\b(?:serves|servings|serving|makes|yield|feeds|for)\\s*:?\\s*(\\d+)(?:\\s*(?:-|–|to)\\s*\\d+)?", RegexOption.IGNORE_CASE)
    private val PREP = Regex("\\bprep(?:aration)?(?:\\s*time)?\\s*:?\\s*([^|·,\\n]+)", RegexOption.IGNORE_CASE)
    private val COOK = Regex("\\bcook(?:ing)?(?:\\s*time)?\\s*:?\\s*([^|·,\\n]+)", RegexOption.IGNORE_CASE)
    private val TOTAL = Regex("\\b(?:total|ready in|time)\\s*(?:time)?\\s*:?\\s*([^|·,\\n]+)", RegexOption.IGNORE_CASE)
    private val STEP_NUMBER = Regex("^\\s*(?:step\\s*)?(\\d{1,2})[.):]\\s+", RegexOption.IGNORE_CASE)
    private val BULLET = Regex("^\\s*[-•*▪◦·]\\s+")

    /** Does this line read like an ingredient: starts with an amount, or a short line with a unit or food word? */
    fun looksLikeIngredient(line: String): Boolean {
        val t = line.trim()
        if (t.isEmpty() || t.length > 90) return false
        if (STEP_NUMBER.containsMatchIn(t) && t.length > 50) return false
        val p = IngredientParser.parse(t)
        if (p.amount != null) return true
        if (BULLET.containsMatchIn(t) && t.length < 60) return true
        val lower = t.lowercase(Locale.ROOT)
        return t.length < 40 && !t.endsWith(".") && (lower.contains(" to taste") || lower.startsWith("salt") || lower.startsWith("pepper") || lower.endsWith(", to serve") || lower.startsWith("oil"))
    }

    /** Does this line start a method step: numbered, or a sentence starting with a cooking verb? */
    private fun looksLikeStep(line: String): Boolean {
        val t = line.trim()
        if (STEP_NUMBER.containsMatchIn(t)) return true
        if (t.length > 70 && t.contains(' ')) return true
        val first = t.substringBefore(' ').lowercase(Locale.ROOT).trim(',', '.')
        return first in VERBS && t.length > 25
    }

    private val VERBS = setOf(
        "preheat", "heat", "place", "put", "add", "stir", "mix", "combine", "whisk", "beat", "cook", "bake", "roast", "fry", "boil",
        "simmer", "bring", "pour", "serve", "season", "cut", "chop", "slice", "dice", "melt", "remove", "transfer", "spread",
        "sprinkle", "cover", "leave", "rest", "drain", "toss", "grease", "line", "roll", "fold", "knead", "blend", "process",
        "meanwhile", "return", "reduce", "turn", "grill", "brown", "cream", "sift", "spoon", "top", "divide", "arrange", "set",
        "allow", "lightly", "gently", "using", "in", "when", "once", "to", "using", "scatter", "garnish", "marinate", "toast",
    )

    private fun clean(line: String): String = line.replace(Regex("\\s+"), " ").trim()

    /** Joins lines a page broke in the middle of a sentence (scans and PDFs wrap every line). */
    private fun joinWrapped(lines: List<String>, isIngredients: Boolean): List<String> {
        val out = ArrayList<String>()
        for (raw in lines) {
            val l = clean(raw)
            if (l.isEmpty()) {
                if (out.isNotEmpty() && out.last().isNotEmpty()) out.add("")
                continue
            }
            val prev = out.lastOrNull()
            val startsNew = if (isIngredients) looksLikeIngredient(l) && (IngredientParser.parse(l).amount != null || BULLET.containsMatchIn(l))
            else STEP_NUMBER.containsMatchIn(l) || BULLET.containsMatchIn(l)
            val continues = prev != null && prev.isNotEmpty() && !startsNew && (
                (!isIngredients && !prev.trimEnd().endsWith(".") && !prev.trimEnd().endsWith(":")) ||
                    (isIngredients && (l.first().isLowerCase() || prev.endsWith(",") || prev.endsWith(" and") || prev.endsWith(" or")))
                )
            if (continues) out[out.size - 1] = prev!!.removeSuffix("-") + (if (prev.endsWith("-")) "" else " ") + l
            else out.add(l)
        }
        return out.filter { it.isNotEmpty() }
    }

    /** One recipe from text. [nameHint] is used when the text has no clear title. */
    fun parse(text: String, nameHint: String? = null): Recipe? {
        val lines = text.replace("\r", "").lines()
        if (lines.all { it.isBlank() }) return null
        var name = ""
        val header = ArrayList<String>()
        val ingLines = ArrayList<String>()
        val stepLines = ArrayList<String>()
        val noteLines = ArrayList<String>()
        var section = 0 // 0 header, 1 ingredients, 2 method, 3 notes
        var sawHeadings = false
        for (raw in lines) {
            val l = raw.trimEnd()
            when {
                l.trim().startsWith("# ") && name.isEmpty() -> { name = l.trim().removePrefix("# ").trim(); continue }
                ING_HEAD.matches(l.trim().removePrefix("## ")) -> { section = 1; sawHeadings = true; continue }
                METHOD_HEAD.matches(l.trim().removePrefix("## ")) -> { section = 2; sawHeadings = true; continue }
                NOTES_HEAD.matches(l.trim().removePrefix("## ")) -> { section = 3; continue }
            }
            when (section) {
                0 -> header.add(l)
                1 -> ingLines.add(l)
                2 -> stepLines.add(l)
                else -> noteLines.add(l)
            }
        }
        if (!sawHeadings) {
            // no headings: ingredients are the run of ingredient-looking lines, the method is what follows
            header.clear()
            ingLines.clear()
            stepLines.clear()
            var phase = 0
            for (raw in lines) {
                val l = raw.trimEnd()
                if (l.trim().startsWith("# ") && name.isEmpty()) { name = l.trim().removePrefix("# ").trim(); continue }
                if (l.isBlank()) {
                    when (phase) { 0 -> header.add(l); 1 -> ingLines.add(l); else -> stepLines.add(l) }
                    continue
                }
                if (phase == 0 && looksLikeIngredient(l)) phase = 1
                if (phase == 1 && !looksLikeIngredient(l) && looksLikeStep(l)) phase = 2
                when (phase) { 0 -> header.add(l); 1 -> ingLines.add(l); else -> stepLines.add(l) }
            }
        }
        val headerText = header.joinToString("\n")
        if (name.isEmpty()) name = header.map { clean(it) }.firstOrNull { it.isNotEmpty() && !SERVES.containsMatchIn(it) && it.length < 80 && !PREP.containsMatchIn(it) }
            ?: nameHint ?: ""
        val description = header.map { clean(it) }
            .filter { it.isNotEmpty() && it != name && !SERVES.containsMatchIn(it) && !PREP.containsMatchIn(it) && !COOK.containsMatchIn(it) }
            .joinToString(" ")
        val ingredients = ArrayList<Ingredient>()
        val unsure = ArrayList<Int>()
        for (l in joinWrapped(ingLines, true)) {
            val t = BULLET.replace(l, "")
            if (t.endsWith(":") && t.length < 40 && IngredientParser.parse(t).amount == null) ingredients.add(Ingredient(t.removeSuffix(":"), heading = true))
            else {
                if (suspicious(t)) unsure.add(ingredients.size)
                ingredients.add(Ingredient(t))
            }
        }
        val steps = joinWrapped(stepLines, false).map { STEP_NUMBER.replace(BULLET.replace(it, ""), "").trim() }.filter { it.isNotEmpty() }
        if (ingredients.isEmpty() && steps.isEmpty()) return null
        val all = headerText + "\n" + noteLines.joinToString("\n")
        val serves = SERVES.find(all)?.groupValues?.get(1)?.toIntOrNull() ?: 0
        val prep = PREP.find(all)?.groupValues?.get(1)?.let { Durations.wordsMinutes(it) } ?: 0
        val cook = COOK.find(all)?.groupValues?.get(1)?.let { Durations.wordsMinutes(it) } ?: 0
        val total = if (prep == 0 && cook == 0) TOTAL.find(all)?.groupValues?.get(1)?.let { Durations.wordsMinutes(it) } ?: 0 else 0
        return Recipe(
            name = name.ifEmpty { "Untitled recipe" },
            description = description.take(500),
            ingredients = ingredients,
            steps = steps,
            notes = joinWrapped(noteLines, false).joinToString("\n"),
            prepMinutes = prep,
            cookMinutes = cook,
            totalMinutes = total,
            serves = serves,
            unsure = unsure,
        )
    }

    /** A line a text reader may have got wrong: odd characters, or an amount that looks misread. */
    fun suspicious(line: String): Boolean {
        val odd = line.count { !it.isLetterOrDigit() && it !in " ,.()/-–½⅓⅔¼¾⅛'%&:°" }
        if (odd >= 2) return true
        if (Regex("\\d[lIO]|[lIO]\\d").containsMatchIn(line)) return true
        return Regex("^\\d{3,}\\s*(?:cups?|tbsp|tsp|teaspoons?|tablespoons?)\\b", RegexOption.IGNORE_CASE).containsMatchIn(line.trim())
    }

    /**
     * Several recipes in one text (a scanned book, page after page): a new recipe starts at a title line followed
     * soon after by an ingredients heading or a run of ingredients. Each recipe remembers which pages it was on.
     */
    fun split(pages: List<String>): List<Pair<Recipe, List<Int>>> {
        data class Line(val text: String, val page: Int)
        val lines = pages.flatMapIndexed { i, p -> p.replace("\r", "").lines().map { Line(it, i) } }
        val starts = ArrayList<Int>()
        for (i in lines.indices) {
            val t = lines[i].text.trim()
            if (t.isEmpty() || t.length > 60 || looksLikeIngredient(t) || t.endsWith(".") || ING_HEAD.matches(t) || METHOD_HEAD.matches(t)) continue
            if (!t.first().isUpperCase() && !t.first().isDigit()) continue
            // a title: an ingredients heading (or 3 ingredient lines) within the next 8 lines, before any method
            val ahead = lines.subList(i + 1, minOf(lines.size, i + 9)).map { it.text.trim() }
            val headAt = ahead.indexOfFirst { ING_HEAD.matches(it) }
            val methodAt = ahead.indexOfFirst { METHOD_HEAD.matches(it) }
            val ingRun = ahead.count { looksLikeIngredient(it) }
            val isStart = (headAt >= 0 && (methodAt < 0 || headAt < methodAt)) || (headAt < 0 && ingRun >= 3 && looksLikeIngredient(ahead.firstOrNull { it.isNotEmpty() && !SERVES.containsMatchIn(it) && !PREP.containsMatchIn(it) && it.length > 2 } ?: ""))
            if (isStart && (starts.isEmpty() || i - starts.last() > 6)) starts.add(i)
        }
        if (starts.isEmpty()) {
            val one = parse(pages.joinToString("\n")) ?: return emptyList()
            return listOf(one to pages.indices.toList())
        }
        val out = ArrayList<Pair<Recipe, List<Int>>>()
        for ((n, s) in starts.withIndex()) {
            val end = if (n + 1 < starts.size) starts[n + 1] else lines.size
            val part = lines.subList(s, end)
            val r = parse("# " + part.first().text.trim() + "\n" + part.drop(1).joinToString("\n") { it.text }) ?: continue
            if (r.ingredients.isEmpty() && r.steps.size < 2) continue
            out.add(r to part.map { it.page }.distinct())
        }
        return out
    }

    /** A recipe as plain text, the way the Plain text editor and Send once show it (and [parse] reads back). */
    fun toText(r: Recipe): String = buildString {
        append("# ").append(r.name).append("\n")
        val facts = listOfNotNull(
            r.serves.takeIf { it > 0 }?.let { "Serves $it" },
            r.yieldText.takeIf { it.isNotEmpty() },
            r.prepMinutes.takeIf { it > 0 }?.let { "Prep ${Durations.short(it)}" },
            r.cookMinutes.takeIf { it > 0 }?.let { "Cook ${Durations.short(it)}" },
            r.totalMinutes.takeIf { it > 0 && r.prepMinutes == 0 && r.cookMinutes == 0 }?.let { "Total ${Durations.short(it)}" },
        )
        if (facts.isNotEmpty()) append(facts.joinToString(" · ")).append("\n")
        if (r.description.isNotEmpty()) append("\n").append(r.description).append("\n")
        append("\n## Ingredients\n")
        r.ingredients.forEach { append(if (it.heading) "${it.text}:" else it.text).append("\n") }
        append("\n## Method\n")
        r.steps.forEachIndexed { i, s -> append(i + 1).append(". ").append(s).append("\n") }
        if (r.notes.isNotEmpty()) append("\n## Notes\n").append(r.notes).append("\n")
        if (r.sourceUrl.isNotEmpty()) append("\nFrom ").append(r.sourceUrl).append("\n")
    }
}
