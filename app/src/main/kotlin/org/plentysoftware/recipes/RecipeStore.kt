package org.plentysoftware.recipes

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import androidx.exifinterface.media.ExifInterface
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.UUID

/**
 * Where everything lives, all inside the app: one JSON file per recipe (recipes/), their photos and scanned pages
 * (photos/), the books and the meal plan. Deleted recipes go to the recycle bin (bin/) for 30 days.
 */
class RecipeStore private constructor(private val context: Context) {
    private val root = File(context.filesDir, "Recipes").apply { mkdirs() }
    private val dir = File(root, "recipes").apply { mkdirs() }
    val photos = File(root, "photos").apply { mkdirs() }
    private val bin = File(root, "bin").apply { mkdirs() }
    private val booksFile = File(root, "books.json")
    private val planFile = File(root, "plan.json")
    private val lock = Any()

    @Volatile private var cache: List<Recipe>? = null

    companion object {
        const val BIN_DAYS = 30
        @Volatile private var one: RecipeStore? = null
        fun get(context: Context): RecipeStore = one ?: synchronized(this) { one ?: RecipeStore(context.applicationContext).also { one = it } }

        private val listeners = ArrayList<() -> Unit>()
        fun onChange(l: () -> Unit) = synchronized(listeners) { listeners.add(l) }
        fun removeListener(l: () -> Unit) = synchronized(listeners) { listeners.remove(l) }
        private fun changed() = synchronized(listeners) { listeners.toList() }.forEach { it() }
    }

    private fun write(file: File, text: String) {
        val tmp = File(file.parentFile, file.name + ".tmp")
        tmp.writeText(text)
        if (!tmp.renameTo(file)) {
            file.writeText(text)
            tmp.delete()
        }
    }

    private fun fileOf(id: String) = File(dir, safe(id) + ".json")
    private fun safe(id: String) = id.replace(Regex("[^A-Za-z0-9_.-]"), "_").take(80)

    fun all(): List<Recipe> = cache ?: synchronized(lock) {
        cache ?: (dir.listFiles { f -> f.name.endsWith(".json") }.orEmpty().mapNotNull { f ->
            try {
                Recipe.fromJson(JSONObject(f.readText()))
            } catch (_: Exception) {
                null
            }
        }.sortedByDescending { it.modified }).also { cache = it }
    }

    fun get(id: String): Recipe? = all().firstOrNull { it.id == id }

    /** Saves a recipe (new or changed). [touch]: mark it changed now. */
    fun save(r: Recipe, touch: Boolean = true) {
        synchronized(lock) {
            val out = if (touch) r.copy(modified = System.currentTimeMillis()) else r
            write(fileOf(r.id), out.toJson().toString(1))
            cache = null
        }
        changed()
    }

    fun saveAll(list: List<Recipe>) {
        synchronized(lock) {
            list.forEach { write(fileOf(it.id), it.toJson().toString(1)) }
            cache = null
        }
        changed()
    }

    /** To the recycle bin, with its photo. */
    fun trash(id: String) {
        synchronized(lock) {
            val f = fileOf(id)
            if (f.exists()) {
                val o = JSONObject(f.readText()).put("deleted", System.currentTimeMillis())
                write(File(bin, f.name), o.toString())
                f.delete()
            }
            cache = null
            unplan(id)
        }
        changed()
    }

    /**
     * A recipe that's gone: your own meals with it come off the plan (they go from the server at the next sync). Meals
     * that came from the server (your other phone's, the household's) aren't yours to take off: they stay, by name.
     */
    private fun unplan(recipeId: String) {
        val name = get(recipeId)?.name ?: binned().firstOrNull { it.first.id == recipeId }?.first?.name.orEmpty()
        savePlan(plan().mapNotNull { e ->
            when {
                e.recipeId != recipeId -> e
                e.remote.isEmpty() -> null
                else -> e.copy(recipeId = "", text = e.text.ifEmpty { name })
            }
        })
    }

    /** Gone for good (someone else's recipe that's no longer shared with you): no bin. */
    fun forget(id: String) {
        synchronized(lock) {
            get(id)?.let { r -> (listOf(r.photo) + r.pages).filter { it.isNotEmpty() && !it.startsWith(SchemaRecipe.REMOTE) }.forEach { File(photos, it).delete() } }
            fileOf(id).delete()
            cache = null
        }
        changed()
    }

    fun binned(): List<Pair<Recipe, Long>> = bin.listFiles { f -> f.name.endsWith(".json") }.orEmpty().mapNotNull { f ->
        try {
            val o = JSONObject(f.readText())
            Recipe.fromJson(o) to o.optLong("deleted")
        } catch (_: Exception) {
            null
        }
    }.sortedByDescending { it.second }

    fun restore(id: String) {
        synchronized(lock) {
            val f = File(bin, safe(id) + ".json")
            if (!f.exists()) return
            val o = JSONObject(f.readText())
            o.remove("deleted")
            // one that came from the server was deleted there too: it comes back as your own, and goes up again
            val back = Recipe.fromJson(o).let { r ->
                if (r.remote.isEmpty()) r else r.copy(remote = "", rev = 0, dirty = false, owner = "", viewOnly = false,
                    share = if (r.isMine) r.share else "private", place = if (r.isMine) r.place else Recipe.PLACE_ACCOUNT)
            }
            write(fileOf(id), back.toJson().toString(1))
            f.delete()
            cache = null
        }
        changed()
    }

    /** Empties the bin; with [olderThanDays], only what's been there that long. Photos nothing uses go too. */
    fun emptyBin(olderThanDays: Int = 0) {
        synchronized(lock) {
            val cut = System.currentTimeMillis() - olderThanDays * 86_400_000L
            bin.listFiles().orEmpty().forEach { f ->
                val at = try {
                    JSONObject(f.readText()).optLong("deleted")
                } catch (_: Exception) {
                    0L
                }
                if (olderThanDays == 0 || at < cut) f.delete()
            }
            dropUnusedPhotos()
        }
    }

    private fun dropUnusedPhotos() {
        val used = HashSet<String>()
        (all() + binned().map { it.first }).forEach { r -> used.add(r.photo); used.addAll(r.pages) }
        // a scan not finished yet (it can wait days now it's kept) keeps its pages
        used.addAll(ScanSession.photosInUse(context))
        photos.listFiles().orEmpty().forEach { f -> if (f.name !in used && System.currentTimeMillis() - f.lastModified() > 86_400_000L) f.delete() }
    }

    // ---------------------------------------------------------------- photos

    fun photoFile(name: String): File? = if (name.isEmpty() || name.startsWith(SchemaRecipe.REMOTE)) null else File(photos, name).takeIf { it.exists() }

    /** Saves a picture (from the camera, the gallery or a website) as a JPEG no bigger than [maxSide]: its file name. */
    fun savePhoto(bytes: ByteArray, maxSide: Int = 1600): String? {
        val bmp = decode(bytes, maxSide) ?: return null
        return savePhoto(bmp)
    }

    fun savePhoto(bmp: Bitmap, quality: Int = 85): String {
        val name = UUID.randomUUID().toString().take(12) + ".jpg"
        File(photos, name).outputStream().use { bmp.compress(Bitmap.CompressFormat.JPEG, quality, it) }
        return name
    }

    /** Small versions for lists, made once and kept in the cache. */
    fun thumb(name: String, size: Int): Bitmap? {
        val f = photoFile(name) ?: return null
        val cache = File(context.cacheDir, "thumbs").apply { mkdirs() }
        val t = File(cache, "${size}_$name")
        if (t.exists()) BitmapFactory.decodeFile(t.path)?.let { return it }
        val b = decode(f.readBytes(), size) ?: return null
        try {
            t.outputStream().use { b.compress(Bitmap.CompressFormat.JPEG, 80, it) }
        } catch (_: Exception) {
        }
        return b
    }

    // ---------------------------------------------------------------- books

    fun books(): List<Book> {
        val saved = try {
            if (!booksFile.exists()) emptyList() else JSONArray(booksFile.readText()).let { a ->
                (0 until a.length()).map { a.getJSONObject(it) }.map { Book(it.optString("name"), it.optString("kind", Book.KIND_MINE), it.optInt("pages")) }
            }
        } catch (_: Exception) {
            emptyList()
        }
        // books a recipe names that aren't saved yet (shared with you, or from an import)
        val named = all().flatMap { it.books }.distinct().filter { n -> saved.none { it.name == n } }.map { Book(it) }
        return (saved + named).filter { it.name.isNotBlank() }
    }

    fun saveBooks(list: List<Book>) {
        synchronized(lock) {
            write(booksFile, JSONArray(list.distinctBy { it.name }.map { JSONObject().put("name", it.name).put("kind", it.kind).put("pages", it.pages) }).toString(1))
        }
        changed()
    }

    fun addBook(b: Book) {
        if (books().any { it.name.equals(b.name, true) }) return
        saveBooks(books() + b)
    }

    fun renameBook(from: String, to: String) {
        saveBooks(books().map { if (it.name == from) it.copy(name = to) else it })
        saveAll(all().filter { from in it.books }.map { r -> r.copy(books = r.books.map { if (it == from) to else it }) })
    }

    /** The book goes; its recipes stay (in no book, or their other books). */
    fun deleteBook(name: String) {
        saveBooks(books().filter { it.name != name })
        saveAll(all().filter { name in it.books }.map { r -> r.copy(books = r.books - name) })
    }

    // ---------------------------------------------------------------- the meal plan

    fun plan(): List<PlanEntry> = try {
        if (!planFile.exists()) emptyList() else JSONArray(planFile.readText()).let { a -> (0 until a.length()).map { PlanEntry.fromJson(a.getJSONObject(it)) } }
    } catch (_: Exception) {
        emptyList()
    }

    fun savePlan(list: List<PlanEntry>) {
        synchronized(lock) { write(planFile, JSONArray(list.map { it.toJson() }).toString(1)) }
        changed()
    }

    fun addToPlan(e: PlanEntry) = savePlan(plan() + e)

    // ---------------------------------------------------------------- pictures

    private fun decode(bytes: ByteArray, maxSide: Int): Bitmap? = try {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
        var sample = 1
        while (bounds.outWidth / (sample * 2) >= maxSide || bounds.outHeight / (sample * 2) >= maxSide) sample *= 2
        val b = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, BitmapFactory.Options().apply { inSampleSize = sample }) ?: null
        b?.let { rotate(it, bytes) }?.let { fit(it, maxSide) }
    } catch (_: Exception) {
        null
    }

    private fun rotate(b: Bitmap, bytes: ByteArray): Bitmap {
        val deg = try {
            ExifInterface(bytes.inputStream()).rotationDegrees
        } catch (_: Exception) {
            0
        }
        if (deg == 0) return b
        return Bitmap.createBitmap(b, 0, 0, b.width, b.height, Matrix().apply { postRotate(deg.toFloat()) }, true)
    }

    private fun fit(b: Bitmap, maxSide: Int): Bitmap {
        val side = maxOf(b.width, b.height)
        if (side <= maxSide) return b
        val f = maxSide.toFloat() / side
        return Bitmap.createScaledBitmap(b, (b.width * f).toInt().coerceAtLeast(1), (b.height * f).toInt().coerceAtLeast(1), true)
    }

    fun decodeForReading(bytes: ByteArray): Bitmap? = decode(bytes, 2400)
}
