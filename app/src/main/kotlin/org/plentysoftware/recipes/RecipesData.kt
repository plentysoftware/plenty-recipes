package org.plentysoftware.recipes

import android.content.Context
import android.util.Base64
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.zip.GZIPInputStream
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/** Plenty Recipes' own settings (the family's shared ones are in plenty-apps). */
class RecipesPrefs(context: Context) {
    private val p = context.getSharedPreferences("plenty_recipes", Context.MODE_PRIVATE)
    /** Meals on the plan shared with the household (when on Plenty Connect). */
    var familyPlan: Boolean
        get() = p.getBoolean("family_plan", true)
        set(v) = p.edit().putBoolean("family_plan", v).apply()
    /** Meals shown on the plan: breakfast, lunch, dinner and other ("Bake", "Snacks"). */
    var showBreakfast: Boolean
        get() = p.getBoolean("plan_breakfast", false)
        set(v) = p.edit().putBoolean("plan_breakfast", v).apply()
    var showLunch: Boolean
        get() = p.getBoolean("plan_lunch", true)
        set(v) = p.edit().putBoolean("plan_lunch", v).apply()
    /** Serves for a new recipe you write. */
    var defaultServes: Int
        get() = p.getInt("default_serves", 4)
        set(v) = p.edit().putInt("default_serves", v).apply()
    /** Before 0.20.0: amounts as written, or converted ("metric" or "us"). Now [convert], to Settings > Format's units. */
    private val units: String
        get() = p.getString("units", "as_written") ?: "as_written"

    /** Amounts and oven temperatures shown in the units picked in Settings > Format (the recipe itself isn't changed). */
    var convert: Boolean
        get() = if (p.contains("convert")) p.getBoolean("convert", false) else units == "metric" || units == "us"
        set(v) = p.edit().putBoolean("convert", v).apply()

    /**
     * Once, from 0.20.0: "Amounts" (as written / metric / US) becomes Convert amounts, to the units in Settings >
     * Format. Someone who picked the other kind of units from their region's gets them picked in Format too.
     */
    fun moveUnitsToFormat(c: Context) {
        if (p.contains("convert")) return
        val was = units
        val on = was == "metric" || was == "us"
        try {
            if (on && org.plentysoftware.theme.PlentyRegion.unitsChoice(c).isEmpty()) {
                val metricNow = org.plentysoftware.theme.PlentyRegion.metric(c)
                if (was == "us" && metricNow) {
                    org.plentysoftware.theme.PlentyRegion.setUnitsChoice(c, org.plentysoftware.theme.PlentyRegion.IMPERIAL)
                    if (org.plentysoftware.theme.PlentyRegion.temperatureChoice(c).isEmpty()) org.plentysoftware.theme.PlentyRegion.setTemperatureChoice(c, org.plentysoftware.theme.PlentyRegion.FAHRENHEIT)
                } else if (was == "metric" && !metricNow) {
                    org.plentysoftware.theme.PlentyRegion.setUnitsChoice(c, org.plentysoftware.theme.PlentyRegion.METRIC)
                    if (org.plentysoftware.theme.PlentyRegion.temperatureChoice(c).isEmpty()) org.plentysoftware.theme.PlentyRegion.setTemperatureChoice(c, org.plentysoftware.theme.PlentyRegion.CELSIUS)
                }
            }
        } catch (_: Exception) {
        }
        p.edit().putBoolean("convert", on).remove("units").apply()
    }
    /** Nutrition per serve shown on a recipe (when it has it). */
    var showNutrition: Boolean
        get() = p.getBoolean("show_nutrition", true)
        set(v) = p.edit().putBoolean("show_nutrition", v).apply()
    /** How the recipe list is sorted: "recent", "az", "quick" or "cooked" (not cooked lately first). */
    var sort: String
        get() = p.getString("sort", "recent") ?: "recent"
        set(v) = p.edit().putString("sort", v).apply()
}

/**
 * Move your data for Plenty Recipes: everything (recipes, photos, books and the meal plan) in one .zip. Bringing
 * one in adds its recipes next to yours. It also reads other apps' exports: Mealie, Nextcloud Cookbook, Paprika
 * (.paprikarecipes), Tandoor, and any schema.org recipe JSON.
 */
object RecipesData : PlentyDataSource {
    override val appName = "Plenty Recipes"
    override val kind = "recipes"

    override fun export(context: Context): PlentyExport {
        val store = RecipeStore.get(context)
        val out = ByteArrayOutputStream()
        ZipOutputStream(out).use { zip ->
            fun put(name: String, bytes: ByteArray) {
                zip.putNextEntry(ZipEntry(name))
                zip.write(bytes)
                zip.closeEntry()
            }
            val recipes = store.all().filter { it.isMine }
            put("plenty-recipes.json", JSONObject()
                .put("app", "Plenty Recipes").put("version", 1)
                .put("recipes", JSONArray(recipes.map { it.toJson() }))
                .put("books", JSONArray(store.books().map { it.toJson() }))
                .put("plan", JSONArray(store.plan().filter { it.from.isEmpty() }.map { it.toJson() }))
                // only your own recipes' cooking history goes (what you cooked of someone else's stays here)
                .put("history", JSONArray(CookingHistory.all(context).filter { h -> recipes.any { it.id == h.recipeId } }.map { it.toJson() }))
                .toString(1).toByteArray())
            val names = recipes.flatMap { listOf(it.photo) + it.pages }.filter { it.isNotEmpty() }.distinct()
            val files = names.mapNotNull { n -> store.photoFile(n)?.let { n to it } }.toMap()
            // photos up to [PHOTO_BUDGET] go (a big book with every page scanned could fill the phone's memory); the
            // recipes themselves always do
            for (n in photosThatFit(files.map { (n, f) -> n to f.length() })) files[n]?.let { put("photos/$n", it.readBytes()) }
            // each recipe in schema.org form too, so other recipe apps can read the file
            for (r in recipes) put("schema/" + r.id + ".json", SchemaRecipe.toJson(r).toString(1).toByteArray())
        }
        return PlentyExport("plenty-recipes-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip", "application/zip", out.toByteArray())
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        val got = Importers.read(context, bytes, name)
        if (got.recipes.isEmpty()) throw IllegalArgumentException(context.getString(R.string.rc_import_nothing))
        val store = RecipeStore.get(context)
        // a fresh id for each (so importing the same file twice keeps both, like the other Plenty apps)
        val ids = HashMap<String, String>()
        val added = got.recipes.map { r ->
            val fresh = java.util.UUID.randomUUID().toString()
            ids[r.id] = fresh
            r.copy(id = fresh, remote = "", rev = 0, dirty = false, owner = "", viewOnly = false, share = "private", place = Recipe.PLACE_ACCOUNT)
        }
        store.saveAll(added)
        // a book's sharing names people on one server: brought in, it's just yours (share it again if you like)
        got.books.forEach { store.addBook(it.copy(share = "private")) }
        if (got.history.isNotEmpty()) CookingHistory.merge(context, got.history.mapNotNull { h -> ids[h.recipeId]?.let { h.copy(id = java.util.UUID.randomUUID().toString(), recipeId = it) } })
        // meals keep their recipe; one whose recipe wasn't in the file keeps its words, or is left out when it has none
        val meals = got.plan.mapNotNull { e ->
            val rid = ids[e.recipeId].orEmpty()
            if (rid.isEmpty() && e.text.isBlank()) null
            else e.copy(id = java.util.UUID.randomUUID().toString(), recipeId = rid, from = "", remote = "", rev = 0, dirty = false)
        }
        if (meals.isNotEmpty()) store.savePlan(store.plan() + meals)
        RecipesSync.maybeSync(context, force = true)
        return context.resources.getQuantityString(R.plurals.rc_imported, added.size, added.size)
    }

    /** What starts a Send once code with recipes and their photos (0.20.1); older phones send plain text. */
    const val SEND_PREFIX = "PLENTYRECIPES1:"

    /**
     * Send once: [recipes] with their photos and page scans, as Plenty Recipes' own file in a line of text. Small
     * enough, it goes in the QR code; bigger, the other phone fetches it over Wi-Fi, encrypted (see SendOnce). Only
     * the recipes go (not the plan, history or who they're shared with). Call off the main thread.
     */
    fun sendText(context: Context, recipes: List<Recipe>): String {
        val store = RecipeStore.get(context)
        val out = ByteArrayOutputStream()
        ZipOutputStream(out).use { zip ->
            fun put(name: String, bytes: ByteArray) {
                zip.putNextEntry(ZipEntry(name))
                zip.write(bytes)
                zip.closeEntry()
            }
            put("plenty-recipes.json", JSONObject()
                .put("app", "Plenty Recipes").put("version", 1)
                .put("recipes", JSONArray(recipes.map { it.toJson() }))
                .toString().toByteArray())
            val names = recipes.flatMap { listOf(it.photo) + it.pages }.filter { it.isNotEmpty() }.distinct()
            val files = names.mapNotNull { n -> store.photoFile(n)?.let { n to it } }.toMap()
            // photos up to [PHOTO_BUDGET] go (a big book with every page scanned could fill the phone's memory); the
            // recipes themselves always do
            for (n in photosThatFit(files.map { (n, f) -> n to f.length() })) files[n]?.let { put("photos/$n", it.readBytes()) }
        }
        return SEND_PREFIX + Base64.encodeToString(out.toByteArray(), Base64.NO_WRAP)
    }

    /** The most photos (in bytes, before they're packed) one Send once carries. */
    const val PHOTO_BUDGET = 40L * 1024 * 1024

    /** The photos ([sizes]: name and size in bytes, in the recipes' order) that fit in [budget], in order. */
    internal fun photosThatFit(sizes: List<Pair<String, Long>>, budget: Long = PHOTO_BUDGET): List<String> {
        var total = 0L
        val out = ArrayList<String>()
        for ((n, size) in sizes) {
            if (size <= 0 || total + size > budget) continue
            total += size
            out += n
        }
        return out
    }

    /**
     * Recipes that arrived from another phone's Send once: with their photos ([SEND_PREFIX], 0.20.1 and newer), or a
     * recipe as plain text ("# Name" first, as [RecipeText.toText] writes) from an older phone or another app.
     */
    override fun importText(context: Context, text: String): String? {
        val t = text.trim()
        if (t.startsWith(SEND_PREFIX)) {
            val bytes = try {
                Base64.decode(t.removePrefix(SEND_PREFIX), Base64.NO_WRAP)
            } catch (_: Exception) {
                return null
            }
            if (bytes.size > org.plentysoftware.share.PlentyFiles.MAX_BYTES) return null
            val got = try { Importers.read(context, bytes, "recipes.zip") } catch (_: Exception) { return null }
            if (got.recipes.isEmpty()) return null
            // yours now: a fresh id each, private, on your account (share it again if you like)
            val added = got.recipes.map { r ->
                r.copy(id = java.util.UUID.randomUUID().toString(), remote = "", rev = 0, dirty = false, owner = "", viewOnly = false,
                    share = "private", place = Recipe.PLACE_ACCOUNT)
            }
            RecipeStore.get(context).saveAll(added)
            RecipesSync.maybeSync(context, force = true)
            return if (added.size == 1) context.getString(R.string.rc_imported_one, added[0].name)
            else context.resources.getQuantityString(R.plurals.rc_imported, added.size, added.size)
        }
        val r = RecipeText.parse(text) ?: return null
        RecipeStore.get(context).save(r)
        return context.getString(R.string.rc_imported_one, r.name)
    }
}

/** Reads recipe files from Plenty Recipes and other recipe apps. */
object Importers {
    class Got(val recipes: List<Recipe>, val books: List<Book> = emptyList(), val plan: List<PlanEntry> = emptyList(), val history: List<Cooked> = emptyList())

    /** The most a file can unpack to, all of it together (a zip or gzip bomb stops here instead of filling the phone). */
    private const val MAX = 256L * 1024 * 1024

    /** How much has been unpacked so far in one import (the inner zips of a Tandoor export count too). */
    private class Budget(var left: Long = MAX)

    /** Too big to bring in: stops the whole import (a single bad recipe inside is only skipped). */
    class TooBig(message: String) : IllegalArgumentException(message)

    private fun readCapped(input: java.io.InputStream, budget: Budget): ByteArray {
        val out = ByteArrayOutputStream()
        val buf = ByteArray(64 * 1024)
        while (true) {
            val n = input.read(buf)
            if (n < 0) break
            budget.left -= n
            if (budget.left < 0) throw TooBig("That file is too big to bring in.")
            out.write(buf, 0, n)
        }
        return out.toByteArray()
    }

    private fun isZip(b: ByteArray) = b.size > 4 && b[0] == 0x50.toByte() && b[1] == 0x4B.toByte()
    private fun isGzip(b: ByteArray) = b.size > 2 && b[0] == 0x1f.toByte() && b[1] == 0x8b.toByte()

    private fun unzip(bytes: ByteArray, budget: Budget): Map<String, ByteArray> {
        val files = LinkedHashMap<String, ByteArray>()
        ZipInputStream(ByteArrayInputStream(bytes)).use { zip ->
            while (true) {
                val e = zip.nextEntry ?: break
                val path = e.name.replace('\\', '/').trimStart('/')
                if (e.isDirectory || path.split('/').any { it == ".." }) continue
                if (files.size >= 50_000) throw TooBig("That file has too many things in it to bring in.")
                files[path] = readCapped(zip, budget)
            }
        }
        return files
    }

    private fun gunzip(b: ByteArray, budget: Budget) = GZIPInputStream(ByteArrayInputStream(b)).use { readCapped(it, budget) }

    fun read(context: Context, bytes: ByteArray, name: String?): Got = read(context, bytes, name, Budget())

    private fun read(context: Context, bytes: ByteArray, name: String?, budget: Budget): Got {
        val store = RecipeStore.get(context)
        if (isGzip(bytes)) return read(context, gunzip(bytes, budget), name?.removeSuffix(".gz"), budget)
        if (!isZip(bytes)) {
            val text = String(bytes, Charsets.UTF_8).trim()
            if (text.startsWith("{") || text.startsWith("[")) return Got(jsonRecipes(text))
            if (text.contains("<html", true) || text.contains("application/ld+json")) return Got(SchemaRecipe.fromHtml(text))
            return Got(listOfNotNull(RecipeText.parse(text, name?.substringBeforeLast('.'))))
        }
        val files = unzip(bytes, budget)
        // Plenty Recipes' own
        files["plenty-recipes.json"]?.let { own -> return ownExport(store, String(own), files) }
        // Paprika: .paprikarecipe entries, each gzipped JSON
        if (files.keys.any { it.endsWith(".paprikarecipe", true) }) {
            return Got(files.filterKeys { it.endsWith(".paprikarecipe", true) }.values.mapNotNull { paprika(store, it, budget) })
        }
        // Tandoor: a zip of zips, each with recipe.json (and image.*)
        if (files.keys.any { it.endsWith(".zip", true) }) {
            return Got(files.filterKeys { it.endsWith(".zip", true) }.values.flatMap { inner ->
                try {
                    val f = unzip(inner, budget)
                    val json = f.entries.firstOrNull { it.key.endsWith("recipe.json", true) }?.value ?: return@flatMap emptyList()
                    listOfNotNull(tandoor(store, JSONObject(String(json)), f.entries.firstOrNull { it.key.substringAfterLast('/').startsWith("image") }?.value))
                } catch (e: TooBig) {
                    throw e
                } catch (_: Exception) {
                    emptyList()
                }
            })
        }
        // Nextcloud Cookbook: a folder per recipe, recipe.json (schema.org) and full.jpg; Mealie: recipes/<slug>/<slug>.json
        val out = ArrayList<Recipe>()
        for ((path, b) in files) {
            if (!path.endsWith(".json", true)) continue
            val folder = path.substringBeforeLast('/', "")
            val text = String(b, Charsets.UTF_8)
            val found = try {
                jsonRecipes(text)
            } catch (_: Exception) {
                emptyList()
            }
            for (r in found) {
                val pic = files.entries.firstOrNull { (p, _) ->
                    p.substringBeforeLast('/', "") .let { it == folder || it == "$folder/images" } &&
                        p.substringAfterLast('/').let { n -> n.startsWith("full", true) || n.startsWith("original", true) || n.startsWith("min-original", true) || n.endsWith(".jpg", true) || n.endsWith(".webp", true) || n.endsWith(".png", true) }
                }?.value
                out.add(r.copy(photo = pic?.let { store.savePhoto(it) } ?: r.photo.takeIf { !it.startsWith(SchemaRecipe.REMOTE) }.orEmpty()))
            }
        }
        return Got(out)
    }

    private fun ownExport(store: RecipeStore, text: String, files: Map<String, ByteArray>): Got {
        val o = JSONObject(text)
        val photos = HashMap<String, String>()
        fun photo(n: String): String {
            if (n.isEmpty()) return ""
            photos[n]?.let { return it }
            val b = files["photos/$n"] ?: return ""
            return (store.savePhoto(b, 2400) ?: "").also { photos[n] = it }
        }
        val recipes = o.optJSONArray("recipes")?.let { a -> (0 until a.length()).map { Recipe.fromJson(a.getJSONObject(it)) } }.orEmpty()
            .map { r -> r.copy(photo = photo(r.photo), pages = r.pages.map { photo(it) }.filter { it.isNotEmpty() }) }
        val books = o.optJSONArray("books")?.let { a -> (0 until a.length()).map { Book.fromJson(a.getJSONObject(it)) } }.orEmpty()
        val plan = o.optJSONArray("plan")?.let { a -> (0 until a.length()).map { PlanEntry.fromJson(a.getJSONObject(it)) } }.orEmpty()
        val history = o.optJSONArray("history")?.let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let { h -> Cooked.fromJson(h) } } }.orEmpty()
        return Got(recipes, books, plan, history)
    }

    /** schema.org JSON (one recipe, a list, or a @graph), or Mealie's own JSON. */
    fun jsonRecipes(text: String): List<Recipe> {
        val v = org.json.JSONTokener(text).nextValue()
        val objs = when (v) {
            is JSONArray -> (0 until v.length()).mapNotNull { v.optJSONObject(it) }
            is JSONObject -> listOf(v)
            else -> emptyList()
        }
        return objs.flatMap { o ->
            when {
                o.has("recipeIngredient") || o.optString("@type").equals("Recipe", true) || o.has("@graph") ->
                    listOfNotNull(SchemaRecipe.fromJson(o)).ifEmpty { SchemaRecipe.fromHtml("<script type=\"application/ld+json\">$text</script>") }
                o.has("recipe_ingredient") || o.has("recipeInstructions") -> listOfNotNull(mealie(o))
                o.has("recipes") -> o.optJSONArray("recipes")?.let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let { r -> mealie(r) ?: SchemaRecipe.fromJson(r) } } }.orEmpty()
                else -> emptyList()
            }
        }
    }

    /** Mealie's recipe JSON (snake_case, ingredients with "note"/"display"). */
    private fun mealie(o: JSONObject): Recipe? {
        val name = o.optString("name")
        val ings = o.optJSONArray("recipe_ingredient") ?: o.optJSONArray("recipeIngredient") ?: JSONArray()
        val lines = (0 until ings.length()).flatMap { i ->
            when (val x = ings.opt(i)) {
                is String -> listOf(Ingredient(x))
                is JSONObject -> {
                    val title = x.optString("title")
                    val text = x.optString("display").ifEmpty {
                        listOf(x.optString("quantity").takeIf { it != "0" && it != "0.0" && it != "null" }.orEmpty(),
                            x.optJSONObject("unit")?.optString("name").orEmpty(), x.optJSONObject("food")?.optString("name").orEmpty(), x.optString("note"))
                            .filter { it.isNotBlank() }.joinToString(" ")
                    }.ifEmpty { x.optString("original_text") }
                    // a title on an ingredient starts a section ("For the sauce") above it
                    listOfNotNull(title.takeIf { it.isNotBlank() }?.let { Ingredient(it, heading = true) }, text.trim().takeIf { it.isNotEmpty() }?.let { Ingredient(it) })
                }
                else -> emptyList()
            }
        }
        val ins = o.optJSONArray("recipe_instructions") ?: o.optJSONArray("recipeInstructions") ?: JSONArray()
        val steps = (0 until ins.length()).mapNotNull { i ->
            when (val x = ins.opt(i)) {
                is String -> x
                is JSONObject -> x.optString("text").ifEmpty { null }
                else -> null
            }
        }
        if (name.isEmpty() && lines.isEmpty()) return null
        val tags = (o.optJSONArray("tags") ?: JSONArray()).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.optString("name") ?: a.optString(it) } } +
            (o.optJSONArray("recipe_category") ?: JSONArray()).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.optString("name") } }
        return Recipe(
            name = name.ifEmpty { "Untitled recipe" },
            description = o.optString("description"),
            ingredients = lines,
            steps = steps,
            prepMinutes = Durations.wordsMinutes(o.optString("prep_time", o.optString("prepTime"))).takeIf { it > 0 } ?: Durations.isoMinutes(o.optString("prepTime")),
            cookMinutes = Durations.wordsMinutes(o.optString("perform_time", o.optString("cook_time"))),
            totalMinutes = Durations.wordsMinutes(o.optString("total_time")),
            serves = Regex("\\d+").find(o.optString("recipe_yield", o.optString("recipeYield")))?.value?.toIntOrNull() ?: o.optDouble("recipe_servings", 0.0).toInt(),
            tags = tags.filter { it.isNotBlank() }.distinct(),
            sourceUrl = o.optString("org_url", o.optString("orgURL")),
            notes = (o.optJSONArray("notes") ?: JSONArray()).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let { n -> listOf(n.optString("title"), n.optString("text")).filter { s -> s.isNotBlank() }.joinToString(": ") } }.joinToString("\n") },
        )
    }

    /** One Paprika recipe: gzipped JSON with the photo inside it. */
    private fun paprika(store: RecipeStore, gz: ByteArray, budget: Budget): Recipe? = try {
        val o = JSONObject(String(gunzip(gz, budget), Charsets.UTF_8))
        val photo = o.optString("photo_data").takeIf { it.isNotEmpty() }?.let { store.savePhoto(Base64.decode(it, Base64.DEFAULT)) }
        val ingredients = o.optString("ingredients").lines().map { it.trim() }.filter { it.isNotEmpty() }
            .map { if (it.endsWith(":") && IngredientParser.parse(it).amount == null) Ingredient(it.removeSuffix(":"), heading = true) else Ingredient(it) }
        Recipe(
            name = o.optString("name").ifEmpty { "Untitled recipe" },
            description = o.optString("description"),
            ingredients = ingredients,
            steps = o.optString("directions").split(Regex("\n\\s*\n|\n")).map { it.trim().replace(Regex("^\\d+[.)]\\s+"), "") }.filter { it.isNotEmpty() },
            notes = o.optString("notes"),
            prepMinutes = Durations.wordsMinutes(o.optString("prep_time")),
            cookMinutes = Durations.wordsMinutes(o.optString("cook_time")),
            totalMinutes = Durations.wordsMinutes(o.optString("total_time")),
            serves = Regex("\\d+").find(o.optString("servings"))?.value?.toIntOrNull() ?: 0,
            tags = (o.optJSONArray("categories") ?: JSONArray()).let { a -> (0 until a.length()).map { a.optString(it) } }.filter { it.isNotBlank() },
            sourceUrl = o.optString("source_url"),
            sourceName = o.optString("source"),
            photo = photo.orEmpty(),
            favourite = o.optBoolean("on_favorites"),
        )
    } catch (e: TooBig) {
        throw e
    } catch (_: Exception) {
        null
    }

    /** One Tandoor recipe (recipe.json): steps hold their ingredients. */
    private fun tandoor(store: RecipeStore, o: JSONObject, image: ByteArray?): Recipe? {
        val steps = o.optJSONArray("steps") ?: JSONArray()
        val ings = ArrayList<Ingredient>()
        val text = ArrayList<String>()
        for (i in 0 until steps.length()) {
            val s = steps.optJSONObject(i) ?: continue
            val heading = s.optString("name")
            val si = s.optJSONArray("ingredients") ?: JSONArray()
            if (heading.isNotBlank() && si.length() > 0 && steps.length() > 1) ings.add(Ingredient(heading, heading = true))
            for (j in 0 until si.length()) {
                val x = si.optJSONObject(j) ?: continue
                if (x.optBoolean("is_header")) {
                    ings.add(Ingredient(x.optJSONObject("food")?.optString("name").orEmpty().ifEmpty { x.optString("note") }, heading = true))
                    continue
                }
                val amount = x.optDouble("amount", 0.0)
                val line = listOf(
                    if (amount > 0 && !x.optBoolean("no_amount")) IngredientParser.format(amount) else "",
                    x.optJSONObject("unit")?.optString("name").orEmpty(),
                    x.optJSONObject("food")?.optString("name").orEmpty(),
                    x.optString("note").let { if (it.isNotBlank()) ", $it" else "" },
                ).filter { it.isNotBlank() }.joinToString(" ").replace(" ,", ",")
                if (line.isNotBlank()) ings.add(Ingredient(line))
            }
            s.optString("instruction").split(Regex("\n\\s*\n")).map { it.trim() }.filter { it.isNotEmpty() }.forEach { text.add(it) }
        }
        val name = o.optString("name")
        if (name.isEmpty() && ings.isEmpty()) return null
        return Recipe(
            name = name.ifEmpty { "Untitled recipe" },
            description = o.optString("description"),
            ingredients = ings,
            steps = text,
            prepMinutes = o.optInt("working_time"),
            cookMinutes = o.optInt("waiting_time"),
            serves = o.optInt("servings"),
            tags = (o.optJSONArray("keywords") ?: JSONArray()).let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.optString("name") } },
            sourceUrl = o.optString("source_url"),
            photo = image?.let { store.savePhoto(it) }.orEmpty(),
        )
    }
}
