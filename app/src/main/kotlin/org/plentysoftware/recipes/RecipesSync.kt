package org.plentysoftware.recipes

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectProtocol
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.connect.ConnectPush
import org.plentysoftware.connect.ConnectRestore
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
    /** Where each pull got to (recipes kept the name it had when it also carried the plan). */
    private const val PULL = "recipes-v1"
    private const val PULL_PLAN = "mealplan-v1"
    private val running = AtomicBoolean(false)
    /** Asked for while a sync was running (a delete, a change): one more straight after, so it isn't left waiting. */
    private val again = AtomicBoolean(false)
    /** What the server refused in this round's changes: each one's name and why, in plain words (see [summary]). */
    private val refusals = java.util.Collections.synchronizedList(ArrayList<Pair<String, String>>())

    /** A server's refusal (0.20.0's codes) in plain words, or null for one that needs no words. */
    fun refusedWords(context: Context, code: String?): String? = when (code) {
        null, "" -> null
        "too-big" -> context.getString(R.string.rc_sync_too_big)
        "full" -> context.getString(R.string.rc_sync_full)
        "private-only" -> context.getString(R.string.rc_sync_private_only)
        "taken", "name-taken" -> context.getString(R.string.rc_sync_taken)
        else -> context.getString(R.string.rc_sync_refused)
    }

    /** One change the server didn't keep: [name] (a recipe or a meal) and the server's reason, in plain words. */
    private fun noteRefusal(context: Context, result: JsonObject?, name: String, sentId: String, collection: String) {
        if (result == null) return
        val code = (result["error"] as? JsonPrimitive)?.contentOrNull ?: return
        val words = org.plentysoftware.connect.ConnectProblem.of(result, sentId, collection, "")?.message?.takeIf { it.isNotBlank() }
            ?: refusedWords(context, code) ?: return
        refusals += name to words
    }

    /** New things the server didn't keep (from ConnectPush), by name. */
    private fun noteProblems(context: Context, problems: List<org.plentysoftware.connect.ConnectProblem>, name: (String) -> String) {
        for (p in problems) {
            val words = p.message?.takeIf { it.isNotBlank() } ?: refusedWords(context, p.code) ?: continue
            refusals += name(p.localId) to words
        }
    }

    /**
     * What to show for the changes the server didn't keep: the first by name with the server's reason, and how many
     * more there were (null when it kept them all).
     */
    internal fun summary(context: Context, refused: List<Pair<String, String>>): String? {
        val (name, why) = refused.firstOrNull() ?: return null
        val first = context.getString(if (name.isBlank()) R.string.rc_sync_unnamed else R.string.rc_sync_named, name.trim(), why)
        val more = refused.size - 1
        return if (more == 0) first else first + " " + context.resources.getQuantityString(R.plurals.rc_sync_more, more, more)
    }

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY)) {
            done?.invoke(null)
            return
        }
        if (!running.compareAndSet(false, true)) {
            if (force) again.set(true)
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            refusals.clear()
            val problem = try {
                val store = RecipeStore.get(app)
                val recipesOn = Connect.sends(app, RECIPES)
                val planOn = Connect.sends(app, PLAN)
                // your own things from an old install (a reinstall, the old app ID) or an old phone come back first
                val kinds = listOfNotNull(RECIPES.takeIf { recipesOn }, PLAN.takeIf { planOn })
                if (kinds.isNotEmpty()) ConnectRestore.run(app, client, Restore(app, store, kinds))
                // recipes before the plan, so a meal finds its recipe
                if (recipesOn) pull(app, store, RECIPES, PULL)
                if (planOn) {
                    pull(app, store, PLAN, PULL_PLAN)
                    // kept from your other phones when you left, and not on the server any more: this phone's own now
                    if (store.plan().any { it.was.isNotEmpty() }) store.savePlan(store.plan().map { if (it.was.isNotEmpty()) it.copy(was = "") else it })
                }
                if (recipesOn) {
                    pushEdits(app, store)
                    pushOwn(app, store)
                }
                if (planOn) {
                    pushPlanEdits(app, store)
                    pushPlan(app, store)
                }
                if (kinds.isNotEmpty()) pushDeletes(app)
                Connect.setLastSync(app, System.currentTimeMillis())
                summary(app, refusals.toList())
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
            if (again.getAndSet(false) && problem == null) maybeSync(app, force = true)
        }
    }

    /** After leaving a server: what came from it goes, what's yours stays (your other phones' things become this phone's). */
    fun forget(context: Context) {
        val store = RecipeStore.get(context)
        store.all().filter { it.remote.isNotEmpty() && !it.isMine }.forEach { store.forget(it.id) }
        store.saveAll(store.all().filter { it.remote.isNotEmpty() }.map { it.copy(remote = "", rev = 0, dirty = false) })
        // the meal plan: the household's meals go, yours from your other phones stay as this phone's
        store.savePlan(store.plan().mapNotNull { e ->
            when {
                e.remote.isEmpty() -> e
                e.from == "me" -> e.copy(from = "", remote = "", rev = 0, dirty = false, was = e.remote)
                else -> null
            }
        })
        photoHashes(context).delete()
        synchronized(this) { pendingFile(context).delete() }
        ConnectPull(context, Connect.client(context), PULL).reset()
        ConnectPull(context, Connect.client(context), PULL_PLAN).reset()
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
    private fun data(context: Context, store: RecipeStore, r: Recipe, hashes: MutableMap<String, String>, shelf: Map<String, Book> = emptyMap()): JsonObject {
        val o = r.toJson()
        for (k in listOf("share", "place", "owner", "viewOnly", "remote", "rev", "dirty", "pages", "photo", "favourite", "unsure")) o.remove(k)
        if (r.isMine) {
            // for your other phones: the recipe's own sharing (the server's is widened by its shared books), and how
            // its books are shared, so a book shared on one phone is shared on all of them
            o.put("ownShare", r.share.ifEmpty { Sharing.PRIVATE })
            val books = r.books.mapNotNull { shelf[it] }
            if (books.isNotEmpty()) o.put("bookShares", JSONObject(books.associate { it.name to it.share }))
        }
        val photo = try {
            upload(context, store, r.photo, hashes)
        } catch (_: Exception) {
            null
        }
        return buildJsonObject {
            o.keys().forEach { k -> put(k, toKx(o.get(k))) }
            if (photo != null) put("photoFile", photo)
            // a 0.20.0 server keeps these when they're left out (so an older app can't wipe them): null takes them off
            if (r.nutrition.isEmpty()) put("nutrition", kotlinx.serialization.json.JsonNull)
            if (r.isMine && !o.has("bookShares")) put("bookShares", kotlinx.serialization.json.JsonNull)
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

    /** How a recipe of yours is shared on the server: as you picked, widened by any shared book it's in. */
    private fun shareOf(r: Recipe, shelf: Map<String, Book>): String {
        val own = when (r.place) {
            Recipe.PLACE_FAMILY -> if (Sharing.isShared(r.share)) r.share else "household"
            else -> r.share.ifEmpty { Sharing.PRIVATE }
        }
        return BookShares.effective(own, r.books, shelf)
    }

    private fun shelf(store: RecipeStore) = store.books().associateBy { it.name }

    private fun pushOwn(context: Context, store: RecipeStore) {
        val hashes = loadHashes(context)
        val shelf = shelf(store)
        val mine = store.all().filter { it.remote.isEmpty() && it.place != Recipe.PLACE_DEVICE }
        val records = LinkedHashMap<String, JsonObject>()
        val shares = HashMap<String, String>()
        for (r in mine) {
            records[r.id] = data(context, store, r, hashes, shelf)
            shares[r.id] = shareOf(r, shelf)
        }
        val result = ConnectPush(context, Connect.client(context)).push(RECIPES, records) { shares[it] ?: Sharing.PRIVATE }
        saveHashes(context, hashes)
        noteProblems(context, result.problems) { id -> store.get(id)?.name.orEmpty() }
    }

    /** Changes you made to recipes that came from the server (yours from another phone, or ones you can edit). */
    private fun pushEdits(context: Context, store: RecipeStore) {
        val client = Connect.client(context)
        val hashes = loadHashes(context)
        val shelf = shelf(store)
        for (r in store.all().filter { it.remote.isNotEmpty() && it.dirty && !it.viewOnly }) {
            val change = buildJsonObject {
                put("c", RECIPES)
                put("id", r.remote)
                put("base", r.rev)
                put("deleted", false)
                // yours from another phone: who it's shared with goes too (only the owner can change that)
                if (r.isMine) put("share", shareOf(r, shelf))
                put("data", data(context, store, r, hashes, shelf))
            }
            val answer = client.call("POST", "/api/v1/sync", buildJsonObject {
                put("lastWins", true)
                put("changes", buildJsonArray { add(change) })
            }).jsonObject
            val result = (answer["results"] as? JsonArray)?.firstOrNull()?.jsonObject
            val rev = result?.get("rev")?.jsonPrimitive?.longOrNull
            if (result?.get("ok")?.jsonPrimitive?.booleanOrNull == true && rev != null) store.save(r.copy(rev = rev, dirty = false), touch = false)
            else noteRefusal(context, result, r.name, r.remote, RECIPES)
        }
        saveHashes(context, hashes)
    }

    /** Meals that came from the server (your other phone's, the household's) and were moved to another day here. */
    private fun pushPlanEdits(context: Context, store: RecipeStore) {
        val client = Connect.client(context)
        val recipes = store.all().associateBy { it.id }
        for (e in store.plan().filter { it.remote.isNotEmpty() && it.dirty }) {
            val r = recipes[e.recipeId]
            val change = buildJsonObject {
                put("c", PLAN)
                put("id", e.remote)
                put("base", e.rev)
                put("deleted", false)
                put("data", planData(context, e, r))
            }
            val answer = client.call("POST", "/api/v1/sync", buildJsonObject {
                put("lastWins", true)
                put("changes", buildJsonArray { add(change) })
            }).jsonObject
            val result = (answer["results"] as? JsonArray)?.firstOrNull()?.jsonObject
            val rev = result?.get("rev")?.jsonPrimitive?.longOrNull
            if (result?.get("ok")?.jsonPrimitive?.booleanOrNull == true && rev != null) {
                store.savePlan(store.plan().map { if (it.id == e.id && it.day == e.day) it.copy(rev = rev, dirty = false) else it })
            } else noteRefusal(context, result, e.text.ifEmpty { r?.name.orEmpty() }, e.remote, PLAN)
        }
    }

    /** What the server keeps of a meal on the plan. */
    private fun planData(context: Context, e: PlanEntry, r: Recipe?): JsonObject = buildJsonObject {
        put("day", e.day)
        put("slot", e.slot)
        put("text", e.text.ifEmpty { r?.name.orEmpty() })
        // a recipe kept on this phone only isn't on the server: the meal goes up by its name alone
        if (r != null && (r.remote.isNotEmpty() || r.place != Recipe.PLACE_DEVICE)) put("recipe", r.remote.ifEmpty { (Connect.client(context).prefix ?: "") + r.id })
        if (e.serves > 0) put("serves", e.serves)
        // how the server's web page lists it
        put("name", e.day + " · " + PlanDialogs.slotName(context, e.slot) + ": " + e.text.ifEmpty { r?.name.orEmpty() })
    }

    private fun pushPlan(context: Context, store: RecipeStore) {
        val shared = RecipesPrefs(context).familyPlan
        val records = LinkedHashMap<String, JsonObject>()
        val recipes = store.all().associateBy { it.id }
        for (e in store.plan().filter { it.from.isEmpty() }) {
            records[e.id] = planData(context, e, recipes[e.recipeId])
        }
        val result = ConnectPush(context, Connect.client(context)).push(PLAN, records, if (shared) "household" else Sharing.PRIVATE)
        val meals = store.plan().associateBy { it.id }
        noteProblems(context, result.problems) { id -> meals[id]?.let { e -> e.text.ifEmpty { recipes[e.recipeId]?.name.orEmpty() } }.orEmpty() }
    }

    // -------------------------------------------------------------------------------------------- down

    private fun localId(serverId: String) = "s" + ConnectProtocol.b64u(ConnectProtocol.sha256(serverId.toByteArray())).take(22)

    private fun pull(context: Context, store: RecipeStore, kind: String, position: String) {
        val client = Connect.client(context)
        val me = client.personId
        val myPrefix = (client.deviceId ?: return).take(12) + "."
        val names = client.people.toMap()
        val hashes = loadHashes(context)
        // each kind keeps its own place: one that's turned off catches up when it's turned on again
        ConnectPull(context, client, position).pull(listOf(kind)) { changes ->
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
        // only the copy that came from this record (one taken back as yours by ConnectRestore isn't it any more)
        val known = store.get(id)?.takeIf { it.remote == ch.id }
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
        // yours from another phone: its own sharing (the server's is widened by its books), and its books' sharing
        val yours = ch.owner == me
        if (yours) o.optJSONObject("bookShares")?.let { b -> store.learnBookShares(b.keys().asSequence().associateWith { b.optString(it, Sharing.PRIVATE) }) }
        val owner = when {
            ch.owner == me -> ""
            ch.owner == "household" -> context.getString(R.string.rc_household)
            else -> names[ch.owner] ?: context.getString(R.string.rc_someone)
        }
        store.save(
            theirs.copy(
                id = id, photo = photo, remote = ch.id, rev = ch.rev, dirty = false,
                owner = owner, share = if (yours && o.has("ownShare")) o.optString("ownShare", Sharing.PRIVATE) else ch.share,
                place = if ((if (yours && o.has("ownShare")) o.optString("ownShare") else ch.share).startsWith("household")) Recipe.PLACE_FAMILY else Recipe.PLACE_ACCOUNT,
                viewOnly = ch.owner != me && !Sharing.canEdit(ch.share, ch.owner, me),
                favourite = known?.favourite ?: false,
                // yours: its books as your other phone has them (so taking it out of a book there takes it out here);
                // someone else's: theirs, plus the books you put it in here
                books = if (yours) theirs.books else (theirs.books + (known?.books ?: emptyList())).distinct(),
            ),
            touch = false,
        )
    }

    private fun planDown(store: RecipeStore, ch: ConnectPull.Change, me: String?, names: Map<String, String>, myPrefix: String) {
        val plan = store.plan()
        // its copy here, or the one kept as this phone's when you left (joined again: it's that record's copy again)
        val known = plan.firstOrNull { it.remote == ch.id } ?: plan.firstOrNull { it.was == ch.id }
        if (ch.deleted || ch.data == null) {
            if (known != null) store.savePlan(plan.filter { it.id != known.id })
            return
        }
        // moved here and not sent yet: yours goes up next, and wins
        if (known != null && known.dirty) return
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
            rev = ch.rev,
        )
        if (entry.day.isEmpty()) return
        store.savePlan(plan.filter { it.id != entry.id && it.remote != ch.id } + entry)
    }

    // -------------------------------------------------------------------------------------------- taking your things back

    /**
     * Your recipes and meals from an old install (a reinstall, the old family.plenty app) or an old phone, made again
     * here so they're this phone's own (see ConnectRestore). Never a second copy: a recipe already here with the same
     * name and ingredients (an import, or the copy an older version pulled down from the old install) becomes the
     * restored one. Nothing here is deleted or written over.
     */
    internal class Restore(private val context: Context, private val store: RecipeStore, kinds: List<String>) : ConnectRestore.App {
        override val collections = listOf(RECIPES, PLAN).filter { it in kinds }
        private val client = Connect.client(context)
        private val hashes = loadHashes(context)
        /** What restore made new (taken back again if the move is refused), and copies it took over (put back). */
        private val made = HashSet<String>()
        private val tookRecipe = HashMap<String, Recipe>()
        private val tookMeal = HashMap<String, PlanEntry>()

        override fun isHere(change: ConnectPull.Change, localId: String) = when (change.collection) {
            RECIPES -> store.get(localId) != null || store.binned().any { it.first.id == localId }
            else -> store.plan().any { it.id == localId }
        }

        override fun restore(change: ConnectPull.Change): String? = try {
            when (change.collection) {
                RECIPES -> recipe(change)
                PLAN -> meal(change)
                else -> null
            }
        } finally {
            saveHashes(context, hashes)
        }

        private fun recipe(change: ConnectPull.Change): String? {
            val data = change.data ?: return null
            val theirs = Recipe.fromJson(JSONObject(data.toString()))
            if (theirs.name.isBlank() && theirs.ingredients.isEmpty()) return null
            // the copy an older version pulled down from this very record, or the same recipe already here
            val same = store.all().firstOrNull { it.remote == change.id }
                ?: store.all().firstOrNull { it.isMine && it.remote.isEmpty() && sameRecipe(it, theirs) }
            if (same != null) {
                if (same.remote.isNotEmpty()) {
                    tookRecipe[same.id] = same
                    store.save(same.copy(remote = "", rev = 0, dirty = false, owner = "", viewOnly = false), touch = false)
                }
                return same.id
            }
            val photo = data["photoFile"]?.jsonPrimitive?.contentOrNull?.let { download(context, store, it, hashes) }.orEmpty()
            val own = data["ownShare"]?.jsonPrimitive?.contentOrNull ?: change.share
            val r = theirs.copy(
                id = java.util.UUID.randomUUID().toString(), photo = photo, pages = emptyList(), remote = "", rev = 0, dirty = false,
                owner = "", viewOnly = false, favourite = false, share = own,
                place = if (own.startsWith("household")) Recipe.PLACE_FAMILY else Recipe.PLACE_ACCOUNT,
            )
            JSONObject(data.toString()).optJSONObject("bookShares")?.let { b -> store.learnBookShares(b.keys().asSequence().associateWith { b.optString(it, Sharing.PRIVATE) }) }
            store.save(r, touch = false)
            made.add(r.id)
            return r.id
        }

        private fun meal(change: ConnectPull.Change): String? {
            val d = change.data ?: return null
            val day = d["day"]?.jsonPrimitive?.contentOrNull.orEmpty()
            if (day.isEmpty()) return null
            val slot = d["slot"]?.jsonPrimitive?.contentOrNull ?: PlanEntry.DINNER
            val text = d["text"]?.jsonPrimitive?.contentOrNull.orEmpty()
            val ref = d["recipe"]?.jsonPrimitive?.contentOrNull.orEmpty()
            val recipeId = when {
                ref.isEmpty() -> ""
                else -> ConnectRestore.localIdOf(client, ref) ?: store.all().firstOrNull { it.remote == ref }?.id ?: localId(ref)
            }.takeIf { it.isNotEmpty() && store.get(it) != null }.orEmpty()
            val plan = store.plan()
            val same = plan.firstOrNull { it.remote == change.id }
                ?: plan.firstOrNull { it.from.isEmpty() && it.day == day && it.slot == slot && (if (recipeId.isNotEmpty()) it.recipeId == recipeId else it.recipeId.isEmpty() && it.text == text) }
            if (same != null) {
                if (same.remote.isNotEmpty()) {
                    tookMeal[same.id] = same
                    store.savePlan(plan.map { if (it.id == same.id) it.copy(from = "", remote = "", rev = 0, dirty = false, recipeId = recipeId.ifEmpty { it.recipeId }) else it })
                }
                return same.id
            }
            // with its recipe, the recipe's name shows; without, the words that went up
            val e = PlanEntry(day = day, slot = slot, recipeId = recipeId, text = if (recipeId.isEmpty()) text else "",
                serves = d["serves"]?.jsonPrimitive?.contentOrNull?.toIntOrNull() ?: 0)
            store.addToPlan(e)
            made.add(e.id)
            return e.id
        }

        override fun discard(change: ConnectPull.Change, localId: String) {
            when (change.collection) {
                RECIPES -> when {
                    localId in made -> store.forget(localId)
                    localId in tookRecipe -> store.save(tookRecipe.getValue(localId), touch = false)
                }
                PLAN -> when {
                    localId in made -> store.savePlan(store.plan().filter { it.id != localId })
                    localId in tookMeal -> store.savePlan(store.plan().map { if (it.id == localId) tookMeal.getValue(localId) else it })
                }
            }
        }

        companion object {
            /** The same recipe: the same name, and the same ingredients or the same web page. */
            fun sameRecipe(a: Recipe, b: Recipe): Boolean {
                if (!a.name.trim().equals(b.name.trim(), ignoreCase = true)) return false
                if (a.sourceUrl.isNotEmpty() && a.sourceUrl == b.sourceUrl) return true
                fun lines(r: Recipe) = r.ingredients.map { it.text.trim().lowercase() }.filter { it.isNotEmpty() }
                return lines(a) == lines(b)
            }
        }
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
