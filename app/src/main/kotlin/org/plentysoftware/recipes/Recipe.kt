package org.plentysoftware.recipes

import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/** How much work a recipe is. */
enum class Effort(val key: String) {
    EASY("easy"), MEDIUM("medium"), PROJECT("project");

    companion object {
        fun of(key: String?): Effort? = entries.firstOrNull { it.key == key }
    }
}

/**
 * One line of a recipe's ingredients, as written ("2 cups plain flour, sifted"), with the parts the app worked out
 * from it. [text] is always kept as the user wrote it; the parts are only used for scaling and searching. [heading]
 * lines are sub-headings ("For the gravy").
 */
data class Ingredient(val text: String, val heading: Boolean = false) {
    val parsed: IngredientParser.Parsed by lazy { IngredientParser.parse(text) }
}

/**
 * A recipe. Stored as JSON (see [toJson]); every field the user can't see is optional so files from older or newer
 * versions still open.
 */
data class Recipe(
    val id: String = UUID.randomUUID().toString(),
    val name: String = "",
    val description: String = "",
    val ingredients: List<Ingredient> = emptyList(),
    val steps: List<String> = emptyList(),
    val notes: String = "",
    /** Minutes, 0 when not known. */
    val prepMinutes: Int = 0,
    val cookMinutes: Int = 0,
    /** Total time when that's all the source gave (otherwise prep + cook). */
    val totalMinutes: Int = 0,
    val serves: Int = 0,
    /** "Makes 24 biscuits": when the yield isn't a number of people. */
    val yieldText: String = "",
    val effort: Effort? = null,
    val tags: List<String> = emptyList(),
    val books: List<String> = emptyList(),
    val sourceUrl: String = "",
    val sourceName: String = "",
    /** File name of the photo in the photos folder, or "". */
    val photo: String = "",
    /** File names of the scanned pages this recipe came from (kept to check against). */
    val pages: List<String> = emptyList(),
    val favourite: Boolean = false,
    val created: Long = System.currentTimeMillis(),
    val modified: Long = System.currentTimeMillis(),
    /** Plenty Connect: how it's shared (see org.plentysoftware.share.Sharing), and where it's kept. */
    val share: String = "private",
    val place: String = PLACE_ACCOUNT,
    /** Someone else's, shared with you: their name; "" when it's yours. */
    val owner: String = "",
    val viewOnly: Boolean = false,
    /** Lines the importer wasn't sure of (indexes into [ingredients]), to check in the editor. */
    val unsure: List<Int> = emptyList(),
    /** Plenty Connect: the server's id for a recipe that came from the server (someone's, or your other phone's). */
    val remote: String = "",
    val rev: Long = 0,
    /** Changed here since it came from the server: the change goes back up at the next sync. */
    val dirty: Boolean = false,
    /** Nutrition for one serve, as written ("320 kcal", "12 g"), by [Nutrition] key. Empty when not known. */
    val nutrition: Map<String, String> = emptyMap(),
) {
    val minutes: Int get() = when {
        totalMinutes > 0 -> totalMinutes
        else -> prepMinutes + cookMinutes
    }
    val isMine get() = owner.isEmpty()

    /** Effort when none was picked: a guess from the time and the number of ingredients and steps. */
    val effortOrGuess: Effort get() = effort ?: guessEffort(minutes, ingredients.count { !it.heading }, steps.size)

    /** Every word a search should find this recipe by. */
    val searchText: String by lazy {
        (listOf(name, description, notes, sourceName) + ingredients.map { it.text } + steps + tags + books).joinToString("\n").lowercase()
    }

    fun toJson(): JSONObject = JSONObject().apply {
        put("v", 1)
        put("id", id)
        put("name", name)
        if (description.isNotEmpty()) put("description", description)
        put("ingredients", JSONArray(ingredients.map { if (it.heading) "## " + it.text else it.text }))
        put("steps", JSONArray(steps))
        if (notes.isNotEmpty()) put("notes", notes)
        if (prepMinutes > 0) put("prepMinutes", prepMinutes)
        if (cookMinutes > 0) put("cookMinutes", cookMinutes)
        if (totalMinutes > 0) put("totalMinutes", totalMinutes)
        if (serves > 0) put("serves", serves)
        if (yieldText.isNotEmpty()) put("yield", yieldText)
        effort?.let { put("effort", it.key) }
        if (tags.isNotEmpty()) put("tags", JSONArray(tags))
        if (books.isNotEmpty()) put("books", JSONArray(books))
        if (sourceUrl.isNotEmpty()) put("sourceUrl", sourceUrl)
        if (sourceName.isNotEmpty()) put("sourceName", sourceName)
        if (photo.isNotEmpty()) put("photo", photo)
        if (pages.isNotEmpty()) put("pages", JSONArray(pages))
        if (favourite) put("favourite", true)
        put("created", created)
        put("modified", modified)
        put("share", share)
        put("place", place)
        if (owner.isNotEmpty()) put("owner", owner)
        if (viewOnly) put("viewOnly", true)
        if (unsure.isNotEmpty()) put("unsure", JSONArray(unsure))
        if (remote.isNotEmpty()) put("remote", remote)
        if (rev > 0) put("rev", rev)
        if (dirty) put("dirty", true)
        if (nutrition.isNotEmpty()) put("nutrition", JSONObject(nutrition.filterValues { it.isNotBlank() }))
    }

    companion object {
        const val PLACE_ACCOUNT = "account"
        const val PLACE_FAMILY = "family"
        const val PLACE_DEVICE = "device"

        fun guessEffort(minutes: Int, ingredients: Int, steps: Int): Effort = when {
            minutes in 1..30 && ingredients <= 10 && steps <= 6 -> Effort.EASY
            minutes > 120 || ingredients > 18 || steps > 12 -> Effort.PROJECT
            minutes == 0 && ingredients <= 8 && steps <= 5 -> Effort.EASY
            else -> Effort.MEDIUM
        }

        private fun strings(a: JSONArray?): List<String> = if (a == null) emptyList() else (0 until a.length()).mapNotNull { a.optString(it, null)?.takeIf { s -> s.isNotBlank() } }

        fun fromJson(o: JSONObject): Recipe = Recipe(
            id = o.optString("id").ifEmpty { UUID.randomUUID().toString() },
            name = o.optString("name"),
            description = o.optString("description"),
            ingredients = strings(o.optJSONArray("ingredients")).map { if (it.startsWith("## ")) Ingredient(it.removePrefix("## "), heading = true) else Ingredient(it) },
            steps = strings(o.optJSONArray("steps")),
            notes = o.optString("notes"),
            prepMinutes = o.optInt("prepMinutes"),
            cookMinutes = o.optInt("cookMinutes"),
            totalMinutes = o.optInt("totalMinutes"),
            serves = o.optInt("serves"),
            yieldText = o.optString("yield"),
            effort = Effort.of(o.optString("effort", "")),
            tags = strings(o.optJSONArray("tags")),
            books = strings(o.optJSONArray("books")),
            sourceUrl = o.optString("sourceUrl"),
            sourceName = o.optString("sourceName"),
            // only names this app makes (or a web page's photo still to fetch): never a path
            photo = o.optString("photo").takeIf { it.startsWith(SchemaRecipe.REMOTE) || RecipeStore.isSafeName(it) }.orEmpty(),
            pages = strings(o.optJSONArray("pages")).filter { RecipeStore.isSafeName(it) },
            favourite = o.optBoolean("favourite"),
            created = o.optLong("created", System.currentTimeMillis()),
            modified = o.optLong("modified", System.currentTimeMillis()),
            share = o.optString("share", "private"),
            place = o.optString("place", PLACE_ACCOUNT),
            owner = o.optString("owner"),
            viewOnly = o.optBoolean("viewOnly"),
            unsure = o.optJSONArray("unsure")?.let { a -> (0 until a.length()).map { a.optInt(it) } }.orEmpty(),
            remote = o.optString("remote"),
            rev = o.optLong("rev"),
            dirty = o.optBoolean("dirty"),
            nutrition = o.optJSONObject("nutrition")?.let { n -> n.keys().asSequence().filter { it in Nutrition.KEYS }.associateWith { n.optString(it).trim().take(40) }.filterValues { it.isNotEmpty() } }.orEmpty(),
        )
    }
}

/** Nutrition for one serve: what's kept, in the order it's shown (the order on an Australian nutrition panel). */
object Nutrition {
    const val ENERGY = "calories"
    val KEYS = listOf(ENERGY, "protein", "fat", "saturatedFat", "carbohydrate", "sugar", "fibre", "sodium")
    /** The unit each one is usually written in, for the editor's hints and numbers typed alone. */
    val UNITS = mapOf(ENERGY to "kcal", "protein" to "g", "fat" to "g", "saturatedFat" to "g", "carbohydrate" to "g", "sugar" to "g", "fibre" to "g", "sodium" to "mg")
    /** schema.org's NutritionInformation names for each. */
    val SCHEMA = mapOf(ENERGY to "calories", "protein" to "proteinContent", "fat" to "fatContent", "saturatedFat" to "saturatedFatContent",
        "carbohydrate" to "carbohydrateContent", "sugar" to "sugarContent", "fibre" to "fiberContent", "sodium" to "sodiumContent")

    /** "12" -> "12 g" (a number on its own gets its usual unit); anything else stays as written. */
    fun tidy(key: String, raw: String): String {
        val t = raw.trim().replace(Regex("\\s+"), " ").take(40)
        if (t.isEmpty()) return ""
        return if (Regex("^\\d+(?:[.,]\\d+)?$").matches(t)) t + " " + UNITS[key].orEmpty() else t.replace(Regex("(?i)\\bcalories\\b"), "kcal")
    }
}

/**
 * A shelf of recipes: a scanned cookbook, an imported PDF, or one the user made. [share]: who it's shared with on
 * Plenty Connect (as org.plentysoftware.share.Sharing writes it). Every recipe of yours in a shared book is shared
 * that way too, on top of how the recipe itself is shared, including recipes added to the book later.
 */
data class Book(val name: String, val kind: String = KIND_MINE, val pages: Int = 0, val share: String = "private") {
    fun toJson(): JSONObject = JSONObject().put("name", name).put("kind", kind).put("pages", pages).apply { if (share != "private") put("share", share) }

    companion object {
        fun fromJson(o: JSONObject) = Book(o.optString("name"), o.optString("kind", KIND_MINE), o.optInt("pages"), o.optString("share", "private").ifEmpty { "private" })

        const val KIND_MINE = "mine"
        const val KIND_SCANNED = "scanned"
        const val KIND_PDF = "pdf"
    }
}

/** One meal on the plan: a day (yyyy-MM-dd), which meal, and a recipe or just words ("Leftovers"). */
data class PlanEntry(
    val id: String = UUID.randomUUID().toString(),
    val day: String,
    val slot: String,
    val recipeId: String = "",
    val text: String = "",
    val serves: Int = 0,
    /** Plenty Connect: who put it on the plan ("" for you on this phone, "me" for your other phone, or a name). */
    val from: String = "",
    /** The server's id, for entries that came from it. */
    val remote: String = "",
    /** For entries that came from the server: its version, and whether it was changed here (moved to another day). */
    val rev: Long = 0,
    val dirty: Boolean = false,
    /**
     * Yours from another phone, kept as this phone's when you left the server: the record it was. Joining again finds
     * that record and this becomes its copy again, instead of going up as a second one.
     */
    val was: String = "",
) {
    fun toJson(): JSONObject = JSONObject().put("id", id).put("day", day).put("slot", slot).put("recipe", recipeId).put("text", text).put("serves", serves)
        .put("from", from).put("remote", remote).apply {
            if (rev > 0) put("rev", rev)
            if (dirty) put("dirty", true)
            if (was.isNotEmpty()) put("was", was)
        }

    companion object {
        const val BREAKFAST = "breakfast"
        const val LUNCH = "lunch"
        const val DINNER = "dinner"
        const val OTHER = "other"
        val SLOTS = listOf(BREAKFAST, LUNCH, DINNER, OTHER)

        fun fromJson(o: JSONObject) = PlanEntry(
            o.optString("id").ifEmpty { UUID.randomUUID().toString() }, o.optString("day"), o.optString("slot", DINNER),
            o.optString("recipe"), o.optString("text"), o.optInt("serves"), o.optString("from"), o.optString("remote"),
            o.optLong("rev"), o.optBoolean("dirty"), o.optString("was"),
        )
    }
}
