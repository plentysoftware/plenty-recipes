package org.plentysoftware.recipes

import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener

/**
 * Recipes in the schema.org "Recipe" format: what almost every recipe website puts in its pages for search engines
 * (in a <script type="application/ld+json">), and what Nextcloud Cookbook and Mealie save. The same idea Mealie and
 * Nextcloud Cookbook use to import from a link.
 */
object SchemaRecipe {
    /** Every schema.org Recipe in a web page, best (most complete) first. */
    fun fromHtml(html: String, pageUrl: String = ""): List<Recipe> {
        val out = ArrayList<Recipe>()
        val scripts = Regex("<script[^>]*type\\s*=\\s*[\"']application/ld\\+json[\"'][^>]*>(.*?)</script>", setOf(RegexOption.DOT_MATCHES_ALL, RegexOption.IGNORE_CASE))
        for (m in scripts.findAll(html)) {
            val raw = m.groupValues[1].trim().removePrefix("<!--").removeSuffix("-->").trim()
            val value = try {
                JSONTokener(raw).nextValue()
            } catch (_: Exception) {
                continue
            }
            collect(value, out, pageUrl)
        }
        if (out.isEmpty()) microdata(html)?.let { out.add(it.copy(sourceUrl = pageUrl)) }
        return out.sortedByDescending { it.ingredients.size + it.steps.size }
    }

    /** The picture a page offers (its og:image), when its recipe has none. */
    fun ogImage(html: String): String? =
        Regex("<meta[^>]+property\\s*=\\s*[\"']og:image[\"'][^>]+content\\s*=\\s*[\"']([^\"']+)", RegexOption.IGNORE_CASE).find(html)?.groupValues?.get(1)
            ?: Regex("<meta[^>]+content\\s*=\\s*[\"']([^\"']+)[\"'][^>]+property\\s*=\\s*[\"']og:image", RegexOption.IGNORE_CASE).find(html)?.groupValues?.get(1)

    private fun isRecipe(o: JSONObject): Boolean {
        val t = o.opt("@type")
        return when (t) {
            is String -> t.equals("Recipe", true)
            is JSONArray -> (0 until t.length()).any { t.optString(it).equals("Recipe", true) }
            else -> false
        }
    }

    private fun collect(value: Any?, out: MutableList<Recipe>, pageUrl: String, depth: Int = 0) {
        if (depth > 6) return
        when (value) {
            is JSONArray -> for (i in 0 until value.length()) collect(value.opt(i), out, pageUrl, depth + 1)
            is JSONObject -> {
                if (isRecipe(value)) {
                    fromJson(value, pageUrl)?.let { out.add(it) }
                    return
                }
                value.optJSONArray("@graph")?.let { collect(it, out, pageUrl, depth + 1) }
                value.optJSONObject("mainEntity")?.let { collect(it, out, pageUrl, depth + 1) }
                value.optJSONObject("mainEntityOfPage")?.let { collect(it, out, pageUrl, depth + 1) }
            }
        }
    }

    /** Text with HTML tags and entities taken out. */
    fun plain(s: String?): String {
        if (s.isNullOrBlank()) return ""
        return android.text.Html.fromHtml(s.replace("<br>", "\n").replace("<br/>", "\n").replace("<br />", "\n"), android.text.Html.FROM_HTML_MODE_LEGACY)
            .toString().replace('\u00A0', ' ').replace(Regex("[ \\t]+"), " ").trim()
    }

    private fun strings(v: Any?): List<String> = when (v) {
        null -> emptyList()
        is String -> listOf(v)
        is JSONArray -> (0 until v.length()).flatMap { strings(v.opt(it)) }
        is JSONObject -> listOfNotNull(v.optString("text", "").ifEmpty { v.optString("name", "") }.ifEmpty { null })
        else -> listOf(v.toString())
    }

    /** recipeInstructions: a string, a list of strings, HowToSteps, or HowToSections holding steps. */
    private fun steps(v: Any?): List<String> = when (v) {
        null -> emptyList()
        is String -> plain(v).split(Regex("\n+")).map { it.trim().replace(Regex("^\\d+[.)]\\s+"), "") }.filter { it.isNotEmpty() }
        is JSONArray -> (0 until v.length()).flatMap { steps(v.opt(it)) }
        is JSONObject -> when {
            v.optString("@type").equals("HowToSection", true) -> {
                val name = plain(v.optString("name"))
                val inner = steps(v.opt("itemListElement"))
                if (name.isNotEmpty() && inner.isNotEmpty()) listOf("$name:") + inner else inner
            }
            else -> listOfNotNull(plain(v.optString("text", v.optString("name", ""))).ifEmpty { null })
        }
        else -> emptyList()
    }

    private fun image(v: Any?): String? = when (v) {
        is String -> v
        is JSONArray -> (0 until v.length()).firstNotNullOfOrNull { image(v.opt(it)) }
        is JSONObject -> v.optString("url", "").ifEmpty { v.optString("contentUrl", "") }.ifEmpty { null }
        else -> null
    }

    private fun yieldOf(v: Any?): Pair<Int, String> {
        val all = strings(v)
        val n = all.firstNotNullOfOrNull { Regex("\\d+").find(it)?.value?.toIntOrNull() } ?: 0
        val words = all.firstOrNull { it.any(Char::isLetter) }.orEmpty()
        val isPeople = words.isEmpty() || Regex("serv|people|person|portion", RegexOption.IGNORE_CASE).containsMatchIn(words)
        return n to if (isPeople) "" else words
    }

    /** Image address for [fromJson]'s recipes: kept in [Recipe.photo] with this mark until it's downloaded. */
    const val REMOTE = "remote:"

    fun fromJson(o: JSONObject, pageUrl: String = ""): Recipe? {
        val name = plain(o.optString("name"))
        val ingredients = strings(o.opt("recipeIngredient") ?: o.opt("ingredients")).map { plain(it) }.filter { it.isNotEmpty() }
        val steps = steps(o.opt("recipeInstructions"))
        if (name.isEmpty() && ingredients.isEmpty() && steps.isEmpty()) return null
        val (serves, yieldText) = yieldOf(o.opt("recipeYield"))
        val tags = (strings(o.opt("recipeCategory")) + strings(o.opt("recipeCuisine")) + strings(o.opt("keywords")).flatMap { it.split(',') })
            .map { plain(it).trim() }.filter { it.isNotEmpty() && it.length < 30 }.distinctBy { it.lowercase() }.take(12)
        val author = when (val a = o.opt("author")) {
            is JSONObject -> a.optString("name")
            is JSONArray -> a.optJSONObject(0)?.optString("name").orEmpty()
            is String -> a
            else -> ""
        }
        val site = pageUrl.substringAfter("://").substringBefore('/').removePrefix("www.")
        val img = image(o.opt("image"))
        return Recipe(
            name = name.ifEmpty { "Untitled recipe" },
            description = plain(o.optString("description")).take(600),
            ingredients = ingredients.map { line ->
                if (line.endsWith(":") && IngredientParser.parse(line).amount == null) Ingredient(line.removeSuffix(":"), heading = true) else Ingredient(line)
            },
            steps = steps.filter { !it.endsWith(":") || it.length > 40 },
            prepMinutes = Durations.isoMinutes(o.optString("prepTime")),
            cookMinutes = Durations.isoMinutes(o.optString("cookTime")),
            totalMinutes = Durations.isoMinutes(o.optString("totalTime")).takeIf { o.optString("prepTime").isEmpty() && o.optString("cookTime").isEmpty() } ?: 0,
            serves = serves,
            yieldText = yieldText,
            tags = tags,
            sourceUrl = pageUrl.ifEmpty { o.optString("url") },
            sourceName = listOf(site, plain(author)).filter { it.isNotEmpty() }.joinToString(" · "),
            photo = img?.let { REMOTE + resolve(pageUrl, it) }.orEmpty(),
            nutrition = nutrition(o.opt("nutrition")),
        )
    }

    /** schema.org NutritionInformation (per serve, as most sites give it): what's there, tidied ("320 calories" -> "320 kcal"). */
    fun nutrition(v: Any?): Map<String, String> {
        val n = when (v) {
            is JSONObject -> v
            is JSONArray -> v.optJSONObject(0)
            else -> null
        } ?: return emptyMap()
        return Nutrition.SCHEMA.mapNotNull { (key, field) ->
            // short values ("410 calories", "22 g"): any markup is just dropped
            val raw = n.optString(field).replace(Regex("<[^>]*>"), " ").replace("&nbsp;", " ").trim().takeIf { it.isNotBlank() && it != "null" } ?: return@mapNotNull null
            key to Nutrition.tidy(key, raw)
        }.filter { it.second.isNotEmpty() }.toMap()
    }

    fun resolve(base: String, href: String): String = try {
        if (base.isEmpty()) href else java.net.URI(base).resolve(href.trim()).toString()
    } catch (_: Exception) {
        href
    }

    /** Older pages mark recipes up in the HTML itself (itemprop="recipeIngredient"). */
    private fun microdata(html: String): Recipe? {
        fun prop(name: String) = Regex("itemprop\\s*=\\s*[\"']$name[\"'][^>]*>(.*?)</", setOf(RegexOption.DOT_MATCHES_ALL, RegexOption.IGNORE_CASE))
            .findAll(html).map { plain(it.groupValues[1]) }.filter { it.isNotEmpty() }.toList()
        val ings = prop("recipeIngredient").ifEmpty { prop("ingredients") }
        if (ings.isEmpty()) return null
        val steps = prop("recipeInstructions").flatMap { it.split('\n') }.map { it.trim() }.filter { it.isNotEmpty() }
        val name = prop("name").firstOrNull()
            ?: Regex("<title>(.*?)</title>", setOf(RegexOption.DOT_MATCHES_ALL, RegexOption.IGNORE_CASE)).find(html)?.groupValues?.get(1)?.let { plain(it) }
            ?: ""
        return Recipe(name = name.ifEmpty { "Untitled recipe" }, ingredients = ings.map { Ingredient(it) }, steps = steps)
    }

    /** A recipe in schema.org form, for exports other apps (Nextcloud Cookbook, Mealie) read. */
    fun toJson(r: Recipe): JSONObject = JSONObject().apply {
        put("@context", "https://schema.org")
        put("@type", "Recipe")
        put("name", r.name)
        if (r.description.isNotEmpty()) put("description", r.description)
        put("recipeIngredient", JSONArray(r.ingredients.map { if (it.heading) it.text + ":" else it.text }))
        put("recipeInstructions", JSONArray(r.steps.map { JSONObject().put("@type", "HowToStep").put("text", it) }))
        if (r.prepMinutes > 0) put("prepTime", "PT${r.prepMinutes}M")
        if (r.cookMinutes > 0) put("cookTime", "PT${r.cookMinutes}M")
        if (r.minutes > 0) put("totalTime", "PT${r.minutes}M")
        if (r.serves > 0) put("recipeYield", r.serves.toString())
        if (r.tags.isNotEmpty()) put("keywords", r.tags.joinToString(","))
        if (r.sourceUrl.isNotEmpty()) put("url", r.sourceUrl)
        if (r.nutrition.isNotEmpty()) put("nutrition", JSONObject().apply {
            put("@type", "NutritionInformation")
            r.nutrition.forEach { (k, v) -> Nutrition.SCHEMA[k]?.let { put(it, v) } }
        })
    }
}
