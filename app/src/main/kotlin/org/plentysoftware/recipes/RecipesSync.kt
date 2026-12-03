package org.plentysoftware.recipes

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectProtocol
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectPush
import org.plentysoftware.share.Sharing
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONObject
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Recipes, books and the meal plan, and Plenty Connect.
 *
 * Your recipes go up (only what changed), each shared the way you picked: private to you, the household, or some
 * people, each able to edit or only view. Recipes kept on this phone only never go up. Photos go up as files.
 *
 * What's shared with you comes down as ordinary recipes, marked with whose they are; your recipes from your other
 * phones come down too. Change one you can edit and the change goes back; the last change wins. The meal plan goes
 * up too: private, or the household's when Family meal plan is on, so everyone sees what's for dinner.
 */
object RecipesSync {
    const val RECIPES = "recipes"
    const val PLAN = "mealplan"
    private const val EVERY = 10 * 60 * 1000L
    private const val PULL = "recipes-v1"
    private val running = AtomicBoolean(false)

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY) || !running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                val store = RecipeStore.get(app)
                if (Connect.sends(app, RECIPES)) {
                    pull(app, store)
                    pushEdits(app, store)
                    pushOwn(app, store)
                    pushDeletes(app)
                }
                if (Connect.sends(app, PLAN)) {
                    pushPlan(app, store)
                    if (!Connect.sends(app, RECIPES)) pushDeletes(app)
                }
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }
    }

    /** After leaving a server: what came from it goes, what's yours stays. */
    fun forget(context: Context) {
        val store = RecipeStore.get(context)
        store.all().filter { it.remote.isNotEmpty() && !it.isMine }.forEach { store.forget(it.id) }
        store.saveAll(store.all().filter { it.remote.isNotEmpty() }.map { it.copy(remote = "", rev = 0, dirty = false) })
        photoHashes(context).delete()
        ConnectPull(context, Connect.client(context), PULL).reset()
    }

    // -------------------------------------------------------------------------------------------- photos

    private fun photoHashes(context: Context) = File(context.filesDir, "recipes_photo_hashes.json")

    private fun loadHashes(context: Context): MutableMap<String, String> = try {
        val o = JSONObject(photoHashes(context).readText())
        o.keys().asSequence().associateWith { o.getString(it) }.toMutableMap()
    } catch (_: Exception) {
        HashMap()
    }

    private fun saveHashes(context: Context, m: Map<String, String>) {
        val f = photoHashes(context)
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeText(JSONObject(m).toString())
        tmp.renameTo(f)
    }

    /** The photo's file on the server (sent once), or null. */
    private fun upload(context: Context, store: RecipeStore, name: String, hashes: MutableMap<String, String>): String? {
        if (name.isEmpty()) return null
        hashes[name]?.let { return it }
        val f = store.photoFile(name) ?: return null
        val answer = Connect.client(context).upload("/api/v1/files", f.readBytes(), "image/jpeg").jsonObject
        val hash = answer["hash"]?.jsonPrimitive?.contentOrNull ?: return null
        hashes[name] = hash
        return hash
    }

    private fun download(context: Context, store: RecipeStore, hash: String, hashes: MutableMap<String, String>): String? {
        hashes.entries.firstOrNull { it.value == hash && store.photoFile(it.key) != null }?.let { return it.key }
        return try {
            val bytes = Connect.client(context).download("/api/v1/files/$hash")
            store.savePhoto(bytes)?.also { hashes[it] = hash }
        } catch (_: Exception) {
            null
        }
    }

    // -------------------------------------------------------------------------------------------- up

    /** What the server keeps of a recipe: everything but how it's kept on this phone. */
    private fun data(context: Context, store: RecipeStore, r: Recipe, hashes: MutableMap<String, String>): JsonObject {
        val o = r.toJson()
        for (k in listOf("share", "place", "owner", "viewOnly", "remote", "rev", "dirty", "pages", "photo", "favourite", "unsure")) o.remove(k)
        val photo = try {
            upload(context, store, r.photo, hashes)
        } catch (_: Exception) {
            null
        }
        return buildJsonObject {
            o.keys().forEach { k -> put(k, toKx(o.get(k))) }
            if (photo != null) put("photoFile", photo)
        }
    }

    private fun toKx(v: Any?): kotlinx.serialization.json.JsonElement = when (v) {
        is org.json.JSONArray -> JsonArray((0 until v.length()).map { toKx(v.get(it)) })
        is JSONObject -> JsonObject(v.keys().asSequence().associateWith { toKx(v.get(it)) })
        is Boolean -> JsonPrimitive(v)
        is Number -> JsonPrimitive(v)
        null, JSONObject.NULL -> kotlinx.serialization.json.JsonNull
        else -> JsonPrimitive(v.toString())
    }

    private fun shareOf(r: Recipe): String = when (r.place) {
        Recipe.PLACE_FAMILY -> if (Sharing.isShared(r.share)) r.share else "household"
        else -> r.share.ifEmpty { Sharing.PRIVATE }
    }

    private fun pushOwn(context: Context, store: RecipeStore) {
        val hashes = loadHashes(context)
        val mine = store.all().filter { it.remote.isEmpty() && it.place != Recipe.PLACE_DEVICE }
        val records = LinkedHashMap<String, JsonObject>()
        val shares = HashMap<String, String>()
        for (r in mine) {
            records[r.id] = data(context, store, r, hashes)
            shares[r.id] = shareOf(r)
        }
        ConnectPush(context, Connect.client(context)).push(RECIPES, records) { shares[it] ?: Sharing.PRIVATE }
        saveHashes(context, hashes)
    }

    /** Changes you made to recipes that came from the server (yours from another phone, or ones you can edit). */
    private fun pushEdits(context: Context, store: RecipeStore) {
        val client = Connect.client(context)
        val hashes = loadHashes(context)
        for (r in store.all().filter { it.remote.isNotEmpty() && it.dirty && !it.viewOnly }) {
            val change = buildJsonObject {
                put("c", RECIPES)
                put("id", r.remote)
                put("base", r.rev)
                put("deleted", false)
                put("data", data(context, store, r, hashes))
            }
            val answer = client.call("POST", "/api/v1/sync", buildJsonObject {
                put("lastWins", true)
                put("changes", buildJsonArray { add(change) })
            }).jsonObject
            val result = (answer["results"] as? JsonArray)?.firstOrNull()?.jsonObject
            val rev = result?.get("rev")?.jsonPrimitive?.longOrNull
            if (result?.get("ok")?.jsonPrimitive?.booleanOrNull == true && rev != null) store.save(r.copy(rev = rev, dirty = false), touch = false)
        }
        saveHashes(context, hashes)
    }

    private fun pushPlan(context: Context, store: RecipeStore) {
        val shared = RecipesPrefs(context).familyPlan
        val records = LinkedHashMap<String, JsonObject>()
        val recipes = store.all().associateBy { it.id }
        for (e in store.plan().filter { it.from.isEmpty() }) {
            val r = recipes[e.recipeId]
            records[e.id] = buildJsonObject {
                put("day", e.day)
                put("slot", e.slot)
                put("text", e.text.ifEmpty { r?.name.orEmpty() })
                if (r != null) put("recipe", r.remote.ifEmpty { (Connect.client(context).deviceId ?: "").take(12) + "." + r.id })
                if (e.serves > 0) put("serves", e.serves)
                // how the server's web page lists it
                put("name", e.day + " · " + PlanDialogs.slotName(context, e.slot) + ": " + e.text.ifEmpty { r?.name.orEmpty() })
            }
        }
        ConnectPush(context, Connect.client(context)).push(PLAN, records, if (shared) "household" else Sharing.PRIVATE)
    }

    // -------------------------------------------------------------------------------------------- down

    private fun localId(serverId: String) = "s" + ConnectProtocol.b64u(ConnectProtocol.sha256(serverId.toByteArray())).take(22)

    private fun pull(context: Context, store: RecipeStore) {
        val client = Connect.client(context)
        val me = client.personId
        val myPrefix = (client.deviceId ?: return).take(12) + "."
        val names = client.people.toMap()
        val hashes = loadHashes(context)
        ConnectPull(context, client, PULL).pull(listOf(RECIPES, PLAN)) { changes ->
            for (ch in changes) {
                if (ch.id.startsWith(myPrefix)) continue // this phone's own
                when (ch.collection) {
                    RECIPES -> recipeDown(context, store, ch, me, names, hashes)
                    PLAN -> planDown(store, ch, me, names, myPrefix)
                }
            }
        }
        saveHashes(context, hashes)
    }

    private fun recipeDown(context: Context, store: RecipeStore, ch: ConnectPull.Change, me: String?, names: Map<String, String>, hashes: MutableMap<String, String>) {
        val id = localId(ch.id)
        val known = store.get(id)
        if (ch.deleted || ch.data == null) {
            if (known != null) store.forget(id)
            return
        }
        // changed here and not sent yet: yours goes up next, and wins
        if (known != null && known.dirty) return
        val data = ch.data!!
        val o = JSONObject(data.toString())
        val photo = data["photoFile"]?.jsonPrimitive?.contentOrNull?.let { download(context, store, it, hashes) } ?: known?.photo.orEmpty()
        val theirs = Recipe.fromJson(o)
        val owner = when {
            ch.owner == me -> ""
            ch.owner == "household" -> context.getString(R.string.rc_household)
            else -> names[ch.owner] ?: context.getString(R.string.rc_someone)
        }
        store.save(
            theirs.copy(
                id = id, photo = photo, remote = ch.id, rev = ch.rev, dirty = false,
                owner = owner, share = ch.share, place = if (ch.share.startsWith("household")) Recipe.PLACE_FAMILY else Recipe.PLACE_ACCOUNT,
                viewOnly = ch.owner != me && !Sharing.canEdit(ch.share, ch.owner, me),
                favourite = known?.favourite ?: false,
                books = (theirs.books + (known?.books ?: emptyList())).distinct(),
            ),
            touch = false,
        )
    }

    private fun planDown(store: RecipeStore, ch: ConnectPull.Change, me: String?, names: Map<String, String>, myPrefix: String) {
        val plan = store.plan()
        val known = plan.firstOrNull { it.remote == ch.id }
        if (ch.deleted || ch.data == null) {
            if (known != null) store.savePlan(plan.filter { it.remote != ch.id })
            return
        }
        val d = ch.data!!
        val recipeRef = d["recipe"]?.jsonPrimitive?.contentOrNull.orEmpty()
        val recipeId = when {
            recipeRef.isEmpty() -> ""
            recipeRef.startsWith(myPrefix) -> recipeRef.removePrefix(myPrefix)
            else -> localId(recipeRef)
        }
        val entry = PlanEntry(
            id = known?.id ?: localId(ch.id),
            day = d["day"]?.jsonPrimitive?.contentOrNull.orEmpty(),
            slot = d["slot"]?.jsonPrimitive?.contentOrNull ?: PlanEntry.DINNER,
            recipeId = recipeId.takeIf { store.get(it) != null }.orEmpty(),
            text = d["text"]?.jsonPrimitive?.contentOrNull.orEmpty(),
            serves = d["serves"]?.jsonPrimitive?.contentOrNull?.toIntOrNull() ?: 0,
            from = if (ch.owner == me) "me" else names[ch.owner] ?: "household",
            remote = ch.id,
        )
        if (entry.day.isEmpty()) return
        store.savePlan(plan.filter { it.remote != ch.id } + entry)
    }

    // -------------------------------------------------------------------------------------------- deletes

    private fun pendingFile(context: Context) = File(context.filesDir, "recipes_remote_deletes.txt")

    /**
     * Something that came from the server and was deleted here (a recipe of yours from another phone, one you could
     * edit, or a household meal on the plan): deleted on the server at the next sync.
     */
    fun deleteRemote(context: Context, collection: String, serverId: String) {
        if (serverId.isEmpty()) return
        synchronized(this) { pendingFile(context).appendText("$collection $serverId\n") }
        maybeSync(context, force = true)
    }

    private fun pushDeletes(context: Context) {
        val f = pendingFile(context)
        val lines = synchronized(this) { if (f.exists()) f.readLines().filter { it.isNotBlank() }.distinct() else emptyList() }
        if (lines.isEmpty()) return
        val changes = buildJsonArray {
            for (l in lines) add(buildJsonObject {
                put("c", l.substringBefore(' '))
                put("id", l.substringAfter(' '))
                put("base", 0)
                put("deleted", true)
            })
        }
        Connect.client(context).call("POST", "/api/v1/sync", buildJsonObject {
            put("lastWins", true)
            put("changes", changes)
        })
        synchronized(this) {
            val now = if (f.exists()) f.readLines().filter { it.isNotBlank() && it !in lines } else emptyList()
            if (now.isEmpty()) f.delete() else f.writeText(now.joinToString("\n", postfix = "\n"))
        }
    }
}
