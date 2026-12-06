package org.plentysoftware.recipes

import android.content.Context
import android.graphics.BitmapFactory
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import org.plentysoftware.sync.FileRef
import org.plentysoftware.sync.PlentySyncSource
import java.io.File

/**
 * Sync with your other phone, and Sync through a folder (Settings > Plenty Connect > Other ways to sync): your
 * recipes (with their photos), books, meal plan and Plenty Recipes' own shopping list, kept in step between your own
 * phones without a server.
 *
 * Two collections, the same names as Plenty Connect's: "recipes" holds recipes and books ("kind": "book"), and
 * "mealplan" holds the meals on the plan ("kind": "meal", naming their recipe in "recipe") and the shopping list
 * ("kind": "shop"). A record has the same id on both phones, so one that reached both phones another way (Move to a
 * new phone) is still one.
 *
 * Kept in step: your own recipes and meals, books, and the shopping list. Not: recipes kept on this phone only,
 * other people's (they come from your Plenty Connect server), and recipes or meals Plenty Connect already keeps in
 * step on this phone (both phones get those from the server). Photos travel as files, by their SHA-256.
 */
object RecipesPhoneSync : PlentySyncSource {
    const val BOOK = "book"
    const val MEAL = "meal"
    const val SHOP = "shop"
    /** A book's id: its name, behind this (a book is known by its name everywhere in the app). */
    const val BOOK_ID = "book."
    /** A photo that's on its way from the other phone is named after its hash until it arrives. */
    private const val FROM_HASH = "h_"
    /** The biggest photo taken from another phone (the app keeps photos at 1600 or 2400 pixels: far smaller). */
    private const val MAX_PHOTO = 25L * 1024 * 1024
    private val DAY = Regex("^\\d{4}-\\d{2}-\\d{2}$")

    override val collections = listOf(RecipesSync.RECIPES, RecipesSync.PLAN)

    /** Set while another phone's changes are written here: they don't start another round of their own. */
    @Volatile
    var applying = false
        private set

    /** Whether Plenty Connect keeps this kind in step on this phone already. */
    private fun connectKeeps(c: Context, kind: String) = try {
        Connect.client(c).isJoined && Connect.sends(c, kind)
    } catch (_: Exception) {
        false
    }

    // ------------------------------------------------------------------ reading

    override fun records(context: Context, collection: String): Map<String, JsonObject> {
        val store = RecipeStore.get(context)
        val out = LinkedHashMap<String, JsonObject>()
        when (collection) {
            RecipesSync.RECIPES -> {
                val hashes = PhotoHashes(context, store)
                store.all().forEach { r -> out[r.id] = recipeData(r, hashes.of(r.photo)) }
                hashes.save()
                store.books().forEach { b -> out[BOOK_ID + b.name] = bookData(b) }
            }
            RecipesSync.PLAN -> {
                store.plan().forEach { e -> out[e.id] = mealData(e) }
                LocalShop.items(context).forEach { i -> out[i.id] = shopData(i) }
            }
        }
        return out
    }

    override fun include(context: Context, collection: String, localId: String, data: JsonObject): Boolean = when (kindOf(data)) {
        BOOK, SHOP -> true
        MEAL -> RecipeStore.get(context).plan().firstOrNull { it.id == localId }?.let { e -> mealSyncs(e, connectKeeps(context, RecipesSync.PLAN)) } ?: false
        else -> RecipeStore.get(context).get(localId)?.let { r -> recipeSyncs(r, connectKeeps(context, RecipesSync.RECIPES)) } ?: false
    }

    /** A recipe of yours, not kept on this phone only, that Plenty Connect isn't already keeping in step. */
    fun recipeSyncs(r: Recipe, connectKeeps: Boolean) = r.isMine && r.place != Recipe.PLACE_DEVICE && !connectKeeps

    /** A meal you put on the plan (here or on your other phone), when Plenty Connect isn't already keeping the plan. */
    fun mealSyncs(e: PlanEntry, connectKeeps: Boolean) = (e.from.isEmpty() || e.from == "me") && !connectKeeps

    // the same id on every phone
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject) = localId

    // ------------------------------------------------------------------ writing

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? {
        val store = RecipeStore.get(context)
        applying = true
        try {
            return when (collection) {
                RecipesSync.RECIPES -> if (kindOf(data) == BOOK) writeBook(store, data) else writeRecipe(context, store, localId, data)
                RecipesSync.PLAN -> when (kindOf(data)) {
                    SHOP -> writeShop(context, localId, data)
                    MEAL -> writeMeal(store, localId, data)
                    else -> null
                }
                else -> null
            }
        } finally {
            applying = false
        }
    }

    /** Deleted on the other phone: a recipe to the recycle bin, the same as a delete here; the rest just go. */
    override fun delete(context: Context, collection: String, localId: String) {
        val store = RecipeStore.get(context)
        applying = true
        try {
            when (collection) {
                RecipesSync.RECIPES -> if (localId.startsWith(BOOK_ID)) store.deleteBook(localId.removePrefix(BOOK_ID)) else if (store.get(localId) != null) store.trash(localId)
                RecipesSync.PLAN -> {
                    if (LocalShop.items(context).any { it.id == localId }) LocalShop.save(context, LocalShop.items(context).filter { it.id != localId })
                    else store.plan().takeIf { p -> p.any { it.id == localId } }?.let { p -> store.savePlan(p.filter { it.id != localId }) }
                }
            }
        } finally {
            applying = false
        }
    }

    override fun synced(context: Context, changed: Int) {
        if (changed <= 0) return
        try {
            TodayWidget.update(context)
        } catch (_: Exception) {
        }
    }

    // ------------------------------------------------------------------ photos

    override fun files(context: Context, collection: String, data: JsonObject): List<FileRef> {
        val hash = str(data, "photoHash")?.takeIf { FileRef.HASH.matches(it) } ?: return emptyList()
        return listOf(FileRef(hash, (data["photoSize"] as? JsonPrimitive)?.longOrNull ?: -1, "image/jpeg"))
    }

    override fun openFile(context: Context, collection: String, ref: FileRef): java.io.InputStream? {
        val store = RecipeStore.get(context)
        val name = PhotoHashes(context, store).nameOf(ref.hash) ?: return null
        return store.photoFile(name)?.inputStream()
    }

    /** A photo came whole from the other phone (its hash checked): kept under the name its recipes already give it. */
    override fun saveFile(context: Context, collection: String, ref: FileRef, file: File): Boolean {
        if (!FileRef.HASH.matches(ref.hash) || file.length() <= 0 || file.length() > MAX_PHOTO) return false
        // only pictures: anything else is left out
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.path, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return false
        val store = RecipeStore.get(context)
        val dest = File(store.photos, FROM_HASH + ref.hash + ".jpg")
        val tmp = File(store.photos, dest.name + ".part")
        return try {
            file.inputStream().use { input -> tmp.outputStream().use { input.copyTo(it) } }
            if (!tmp.renameTo(dest)) {
                tmp.delete()
                return false
            }
            store.touched()
            true
        } catch (_: Exception) {
            tmp.delete()
            false
        }
    }

    /**
     * Each photo's SHA-256 (base64url), worked out once and kept (photos never change: a new photo is a new file).
     * A photo that came from another phone has its hash in its name.
     */
    private class PhotoHashes(context: Context, private val store: RecipeStore) {
        private val file = File(context.filesDir, "recipes_photo_sha.json")
        private val known: MutableMap<String, String> = try {
            JSONObject(file.readText()).let { o -> o.keys().asSequence().associateWith { o.getString(it) }.toMutableMap() }
        } catch (_: Exception) {
            HashMap()
        }
        private var changed = false

        fun of(name: String): Pair<String, Long>? {
            val f = store.photoFile(name) ?: return pending(name)?.let { it to -1L }
            val hash = pending(name) ?: known[name] ?: try {
                FileRef.hashOf(f).also { known[name] = it; changed = true }
            } catch (_: Exception) {
                return null
            }
            return hash to f.length()
        }

        fun nameOf(hash: String): String? = (FROM_HASH + hash + ".jpg").takeIf { store.photoFile(it) != null }
            ?: known.entries.firstOrNull { it.value == hash && store.photoFile(it.key) != null }?.key

        private fun pending(name: String) = if (name.startsWith(FROM_HASH) && name.endsWith(".jpg")) name.removePrefix(FROM_HASH).removeSuffix(".jpg").takeIf { FileRef.HASH.matches(it) } else null

        fun save() {
            if (!changed) return
            // photos that are gone are forgotten
            val keep = known.filterKeys { store.photoFile(it) != null }
            try {
                val tmp = File(file.parentFile, file.name + ".tmp")
                tmp.writeText(JSONObject(keep).toString())
                tmp.renameTo(file)
            } catch (_: Exception) {
            }
        }
    }

    // ------------------------------------------------------------------ the records (kept apart, so they can be tested)

    /** A recipe as it goes to the other phone: everything but how it's kept on this phone, its photo by hash. */
    fun recipeData(r: Recipe, photo: Pair<String, Long>?): JsonObject {
        val o = r.toJson()
        for (k in listOf("owner", "viewOnly", "remote", "rev", "dirty", "pages", "photo")) o.remove(k)
        return buildJsonObject {
            o.keys().asSequence().sorted().forEach { k -> put(k, toKx(o.get(k))) }
            if (photo != null) {
                put("photoHash", photo.first)
                if (photo.second > 0) put("photoSize", photo.second)
            }
        }
    }

    fun bookData(b: Book) = buildJsonObject {
        put("kind", BOOK)
        put("name", b.name)
        put("bookKind", b.kind)
        put("pages", b.pages)
        put("share", b.share)
    }

    fun mealData(e: PlanEntry) = buildJsonObject {
        put("kind", MEAL)
        put("id", e.id)
        put("day", e.day)
        put("slot", e.slot)
        if (e.recipeId.isNotEmpty()) put("recipe", e.recipeId)
        put("text", e.text)
        if (e.serves > 0) put("serves", e.serves)
    }

    fun shopData(i: ShopItem) = buildJsonObject {
        put("kind", SHOP)
        put("id", i.id)
        put("name", i.name)
        put("done", i.done)
        put("added", i.added)
    }

    /** A recipe from the other phone: kept here with this phone's own details (its server copy, its scanned pages). */
    fun recipeFrom(localId: String?, data: JsonObject, here: Recipe?, photoName: (String) -> String): Recipe? {
        val theirs = Recipe.fromJson(JSONObject(data.toString()))
        if (theirs.name.isBlank() && theirs.ingredients.isEmpty()) return null
        val id = localId ?: str(data, "id")?.takeIf { okId(it) } ?: java.util.UUID.randomUUID().toString()
        val hash = str(data, "photoHash")?.takeIf { FileRef.HASH.matches(it) }
        return theirs.copy(
            id = id,
            photo = if (hash == null) "" else photoName(hash),
            pages = here?.pages ?: emptyList(),
            owner = "", viewOnly = false,
            remote = here?.remote.orEmpty(), rev = here?.rev ?: 0,
            // one that's also on your server (Plenty Connect was off for recipes) goes back up changed
            dirty = here?.remote?.isNotEmpty() == true,
            place = if (theirs.place == Recipe.PLACE_FAMILY) Recipe.PLACE_FAMILY else Recipe.PLACE_ACCOUNT,
            share = theirs.share.ifEmpty { "private" },
        )
    }

    private fun writeRecipe(context: Context, store: RecipeStore, localId: String?, data: JsonObject): String? {
        val here = localId?.let { id -> store.get(id) ?: store.binned().firstOrNull { it.first.id == id }?.first }
        // a recipe that isn't yours here (someone else's, shared with you) isn't changed from another phone
        if (here != null && !here.isMine) return null
        val hashes = PhotoHashes(context, store)
        val r = recipeFrom(localId, data, here) { hash ->
            // the photo it already has, one here with the same hash, or the name it'll have when it arrives
            here?.photo?.takeIf { hashes.of(it)?.first == hash } ?: hashes.nameOf(hash) ?: (FROM_HASH + hash + ".jpg")
        } ?: return null
        hashes.save()
        store.fromPhone(r)
        return r.id
    }

    private fun writeBook(store: RecipeStore, data: JsonObject): String? {
        val name = str(data, "name")?.trim()?.takeIf { it.isNotEmpty() && it.length <= 200 } ?: return null
        val kind = str(data, "bookKind")?.takeIf { it in setOf(Book.KIND_MINE, Book.KIND_SCANNED, Book.KIND_PDF) } ?: Book.KIND_MINE
        val b = Book(name, kind, (data["pages"] as? JsonPrimitive)?.intOrNull?.coerceIn(0, 100_000) ?: 0, str(data, "share")?.ifEmpty { null } ?: "private")
        val now = store.books()
        if (now.firstOrNull { it.name == name } != b) store.saveBooks(now.filter { it.name != name } + b)
        return BOOK_ID + name
    }

    private fun writeMeal(store: RecipeStore, localId: String?, data: JsonObject): String? {
        val day = str(data, "day")?.takeIf { DAY.matches(it) } ?: return null
        val slot = str(data, "slot")?.takeIf { it in PlanEntry.SLOTS } ?: PlanEntry.DINNER
        // its recipe here (the same id on both phones), or just its words
        val recipe = str(data, "recipe")?.takeIf { store.get(it) != null }.orEmpty()
        val text = str(data, "text").orEmpty().take(500)
        val serves = (data["serves"] as? JsonPrimitive)?.intOrNull?.coerceIn(0, 1000) ?: 0
        val plan = store.plan()
        val here = localId?.let { id -> plan.firstOrNull { it.id == id } }
        val e = if (here != null) {
            // one that came from your server goes back up changed
            here.copy(day = day, slot = slot, recipeId = recipe, text = text, serves = serves, dirty = here.remote.isNotEmpty())
        } else {
            val id = str(data, "id")?.takeIf { okId(it) && plan.none { p -> p.id == it } } ?: java.util.UUID.randomUUID().toString()
            PlanEntry(id = id, day = day, slot = slot, recipeId = recipe, text = text, serves = serves)
        }
        if (here == e) return e.id
        store.savePlan(plan.filter { it.id != e.id } + e)
        return e.id
    }

    private fun writeShop(context: Context, localId: String?, data: JsonObject): String? {
        val name = str(data, "name")?.trim()?.take(200)?.takeIf { it.isNotEmpty() } ?: return null
        val now = LocalShop.items(context)
        val here = localId?.let { id -> now.firstOrNull { it.id == id } }
        val id = here?.id ?: str(data, "id")?.takeIf { okId(it) && now.none { i -> i.id == it } } ?: java.util.UUID.randomUUID().toString()
        val item = ShopItem(id = id, name = name, done = (data["done"] as? JsonPrimitive)?.booleanOrNull == true,
            added = (data["added"] as? JsonPrimitive)?.longOrNull ?: System.currentTimeMillis())
        if (here == item) return id
        LocalShop.save(context, if (here != null) now.map { if (it.id == id) item else it } else now + item)
        return id
    }

    private fun okId(id: String) = id.length in 1..80 && Regex("^[A-Za-z0-9_.-]+$").matches(id) && !id.startsWith(BOOK_ID)
    private fun kindOf(d: JsonObject) = str(d, "kind")
    private fun str(d: JsonObject, k: String) = (d[k] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull

    private fun toKx(v: Any?): kotlinx.serialization.json.JsonElement = when (v) {
        is org.json.JSONArray -> kotlinx.serialization.json.JsonArray((0 until v.length()).map { toKx(v.get(it)) })
        is JSONObject -> JsonObject(v.keys().asSequence().sorted().associateWith { toKx(v.get(it)) })
        is Boolean -> JsonPrimitive(v)
        is Number -> JsonPrimitive(v)
        null, JSONObject.NULL -> kotlinx.serialization.json.JsonNull
        else -> JsonPrimitive(v.toString())
    }
}
