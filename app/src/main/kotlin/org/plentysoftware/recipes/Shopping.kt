package org.plentysoftware.recipes

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.CheckBox
import android.widget.LinearLayout
import android.widget.ScrollView
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.KeyStore
import java.util.Locale
import java.util.UUID
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The shopping list. Ingredients go one of two ways, picked the first time something's added:
 *
 * - **Home Assistant**: onto a Home Assistant to-do list (its Shopping List, or one you pick). With Plenty Connect
 *   and Home Assistant set up on the server, it goes through the server (nothing to set up here); without, this app
 *   can talk to Home Assistant itself with an address and a long-lived access token. Restock picks things up from
 *   that list too, so they land in its pantry and shopping list.
 * - **Here**: a plain list in this app, on its own Shop tab. It's kept on this phone (and your other phone, when they
 *   sync with each other): not backed up, and not on Plenty Connect.
 *
 * Either way the name of each thing can be changed before it's added ("peas and corn" -> "Frozen peas and corn").
 */
class ShopPrefs(context: Context) {
    private val p = context.getSharedPreferences("plenty_recipes_shop", Context.MODE_PRIVATE)

    /** Where things go: "" (not asked yet), [HA] or [HERE]. */
    var mode: String
        get() = p.getString("mode", "") ?: ""
        set(v) = p.edit().putString("mode", v).apply()

    /** The Shop tab: shown when the list is here (on by default), and can be turned on for a Home Assistant list too. */
    var tab: Boolean
        get() = p.getBoolean("tab", true)
        set(v) = p.edit().putBoolean("tab", v).apply()

    /** With Home Assistant: the Shop tab shows Home Assistant's list ([MIRROR]) or this app's own one ([HERE]). */
    var tabShows: String
        get() = p.getString("tab_shows", MIRROR) ?: MIRROR
        set(v) = p.edit().putString("tab_shows", v).apply()

    /** Home Assistant's to-do list things go on (its entity, "todo.shopping_list"), or "" for the one called Shopping. */
    var haList: String
        get() = p.getString("ha_list", "") ?: ""
        set(v) = p.edit().putString("ha_list", v).apply()

    var haListName: String
        get() = p.getString("ha_list_name", "") ?: ""
        set(v) = p.edit().putString("ha_list_name", v).apply()

    /** Home Assistant straight from this app (no server): its address. The token is kept sealed (see [HomeAssistant]). */
    var haUrl: String
        get() = p.getString("ha_url", "") ?: ""
        set(v) = p.edit().putString("ha_url", v).apply()

    /** Shown the "it's going to Restock too" tip once. */
    var toldRestock: Boolean
        get() = p.getBoolean("told_restock", false)
        set(v) = p.edit().putBoolean("told_restock", v).apply()

    internal val raw get() = p

    /** Whether the bottom bar has a Shop tab. */
    fun showsTab(): Boolean = tab && (mode == HERE || (mode == HA && tabShowsChosen()))

    private fun tabShowsChosen() = p.getBoolean("tab_for_ha", false)

    /** With Home Assistant, the Shop tab is off unless turned on in Settings. */
    fun setTabForHa(on: Boolean) = p.edit().putBoolean("tab_for_ha", on).apply()
    fun tabForHa() = tabShowsChosen()

    companion object {
        const val HA = "ha"
        const val HERE = "here"
        const val MIRROR = "mirror"
        const val RESTOCK_URL = "https://github.com/plentysoftware/restock"
    }
}

/** One thing on a shopping list: its name, ticked off or not, and (on Home Assistant) its id there. */
data class ShopItem(val id: String = UUID.randomUUID().toString(), val name: String, val done: Boolean = false, val added: Long = System.currentTimeMillis(), val rev: Long = 0)

/**
 * This app's own shopping list: on this phone, and your other phone when they sync (Sync with your other phone).
 * Never in backups, exports or Plenty Connect.
 */
object LocalShop {
    private fun file(c: Context) = File(c.filesDir, "shopping_here.json")
    private val lock = Any()

    fun items(c: Context): List<ShopItem> = synchronized(lock) {
        try {
            val a = JSONArray(file(c).readText())
            (0 until a.length()).map { a.getJSONObject(it) }.map { ShopItem(it.optString("id"), it.optString("name"), it.optBoolean("done"), it.optLong("added")) }
                .filter { it.name.isNotBlank() }
        } catch (_: Exception) {
            emptyList()
        }
    }

    fun save(c: Context, list: List<ShopItem>) = synchronized(lock) {
        val f = file(c)
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeText(JSONArray(list.map { JSONObject().put("id", it.id).put("name", it.name).put("done", it.done).put("added", it.added) }).toString())
        if (!tmp.renameTo(f)) {
            f.writeText(tmp.readText())
            tmp.delete()
        }
        // your other phone's copy (Sync with your other phone) hears soon
        if (!RecipesPhoneSync.applying) org.plentysoftware.sync.PlentySync.soon(c)
    }

    /** Adds names not already on the list (and not ticked off); a ticked one with the same name comes back unticked. */
    fun add(c: Context, names: List<String>): Int = synchronized(lock) {
        val now = items(c).toMutableList()
        var added = 0
        for (n in names) {
            val i = now.indexOfFirst { it.name.equals(n, true) }
            when {
                i < 0 -> { now.add(ShopItem(name = n)); added++ }
                now[i].done -> { now[i] = now[i].copy(done = false); added++ }
            }
        }
        save(c, now)
        added
    }
}

/**
 * Home Assistant straight from this app, for when there's no Plenty Connect server doing it. The address and a
 * long-lived access token are kept on this phone; the token is sealed with a key in the phone's keystore, and is
 * never in backups, exports, settings files or anything sent to the server or another phone. Plain http is only for
 * addresses on the home network (or Tailscale, or .local); anything out on the internet must be https.
 */
object HomeAssistant {
    private const val ALIAS = "plenty_recipes_ha_token"
    private const val TIMEOUT = 15_000

    class Problem(message: String) : IOException(message)

    private fun key(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setKeySize(256).build())
        return gen.generateKey()
    }

    private fun prefs(c: Context) = ShopPrefs(c).raw

    fun isSet(c: Context) = ShopPrefs(c).haUrl.isNotEmpty() && prefs(c).contains("ha_token")

    private fun token(c: Context): String? {
        val sealed = prefs(c).getString("ha_token", null)?.let { Base64.decode(it, Base64.NO_WRAP) } ?: return null
        return try {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, sealed, 0, 12)) }
            String(cipher.doFinal(sealed, 12, sealed.size - 12))
        } catch (_: Exception) {
            null
        }
    }

    private fun seal(c: Context, token: String) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.ENCRYPT_MODE, key()) }
        val sealed = cipher.iv + cipher.doFinal(token.toByteArray())
        prefs(c).edit().putString("ha_token", Base64.encodeToString(sealed, Base64.NO_WRAP)).apply()
    }

    fun forget(c: Context) {
        prefs(c).edit().remove("ha_token").remove("ha_url").apply()
    }

    /** "homeassistant.local:8123" -> "http://homeassistant.local:8123"; checks it's an address that's allowed. */
    fun tidyUrl(raw: String): String {
        var t = raw.trim().trimEnd('/')
        if (t.isEmpty()) throw Problem("Type your Home Assistant address, like http://homeassistant.local:8123.")
        if (!t.startsWith("http://") && !t.startsWith("https://")) t = "http://$t"
        val u = try {
            URL(t)
        } catch (_: Exception) {
            throw Problem("That isn't an address. Use your Home Assistant address, like http://homeassistant.local:8123.")
        }
        if (u.host.isNullOrEmpty()) throw Problem("That isn't an address. Use your Home Assistant address, like http://homeassistant.local:8123.")
        if (u.protocol == "http" && !org.plentysoftware.PlentyNet.safeToUse(t)) throw Problem("Out on the internet, Home Assistant needs an https address, so the token can't be read on the way.")
        return "${u.protocol}://${u.authority}${u.path.trimEnd('/')}"
    }

    private fun call(url: String, token: String, method: String, path: String, body: String? = null): String {
        // plain http only to your own network: a name is looked up each time, and must still point there, before the
        // token is sent (PlentyNet.safeToConnect)
        if (!org.plentysoftware.PlentyNet.safeToConnect(url)) throw Problem("Out on the internet, Home Assistant needs an https address, so the token can't be read on the way.")
        val c = URL(url + path).openConnection() as HttpURLConnection
        try {
            c.instanceFollowRedirects = false // a redirect could carry the token somewhere else
            c.connectTimeout = TIMEOUT
            c.readTimeout = TIMEOUT
            c.requestMethod = method
            c.setRequestProperty("Authorization", "Bearer $token")
            c.setRequestProperty("Content-Type", "application/json")
            if (body != null) {
                c.doOutput = true
                c.outputStream.use { it.write(body.toByteArray()) }
            }
            val code = try {
                c.responseCode
            } catch (_: Exception) {
                throw Problem("Couldn't reach Home Assistant at that address.")
            }
            if (code == 401 || code == 403) throw Problem("Home Assistant didn't accept that token. Make a new long-lived access token in your Home Assistant profile.")
            if (code !in 200..299) throw Problem("Home Assistant answered $code.")
            return c.inputStream.use { input ->
                val out = java.io.ByteArrayOutputStream()
                val buf = ByteArray(16 * 1024)
                while (true) {
                    val n = input.read(buf)
                    if (n < 0) break
                    out.write(buf, 0, n)
                    if (out.size() > 4 * 1024 * 1024) throw Problem("Home Assistant sent too much back.")
                }
                String(out.toByteArray())
            }
        } finally {
            c.disconnect()
        }
    }

    private fun lists(url: String, token: String): List<Pair<String, String>> {
        val a = JSONArray(call(url, token, "GET", "/api/states"))
        return (0 until a.length()).mapNotNull { a.optJSONObject(it) }.filter { Regex("^todo\\.[a-z0-9_]+$").matches(it.optString("entity_id")) }
            .map { it.optString("entity_id") to (it.optJSONObject("attributes")?.optString("friendly_name")?.ifEmpty { null } ?: it.optString("entity_id")) }
    }

    /** Checks the address and token, saves them (the token sealed), and gives back Home Assistant's to-do lists. Background thread. */
    fun connect(c: Context, rawUrl: String, pasted: String): List<Pair<String, String>> {
        val url = tidyUrl(rawUrl)
        // the token saved for one address is never sent to another: a new address needs it pasted again
        val t = pasted.trim().ifEmpty { if (url == ShopPrefs(c).haUrl) token(c) ?: "" else "" }
        if (t.isEmpty()) throw Problem("Paste a long-lived access token from your Home Assistant profile (at the bottom of the Security tab).")
        val found = lists(url, t)
        ShopPrefs(c).haUrl = url
        seal(c, t)
        return found
    }

    fun lists(c: Context): List<Pair<String, String>> = lists(ShopPrefs(c).haUrl, token(c) ?: throw Problem("Connect Home Assistant again in Settings."))

    fun add(c: Context, entity: String, names: List<String>) {
        val url = ShopPrefs(c).haUrl
        val t = token(c) ?: throw Problem("Connect Home Assistant again in Settings.")
        for (n in names) call(url, t, "POST", "/api/services/todo/add_item", JSONObject().put("entity_id", entity).put("item", n).toString())
    }

    /** What's on the list now (ticked-off ones too). */
    fun items(c: Context, entity: String): List<ShopItem> {
        val url = ShopPrefs(c).haUrl
        val t = token(c) ?: throw Problem("Connect Home Assistant again in Settings.")
        val r = JSONObject(call(url, t, "POST", "/api/services/todo/get_items?return_response", JSONObject().put("entity_id", entity).toString()))
        val items = (r.optJSONObject("service_response") ?: r).optJSONObject(entity)?.optJSONArray("items") ?: JSONArray()
        return (0 until items.length()).mapNotNull { items.optJSONObject(it) }.map {
            ShopItem(id = it.optString("uid"), name = it.optString("summary"), done = it.optString("status") == "completed")
        }.filter { it.name.isNotBlank() }
    }

    fun setDone(c: Context, entity: String, item: ShopItem, done: Boolean) {
        val url = ShopPrefs(c).haUrl
        val t = token(c) ?: throw Problem("Connect Home Assistant again in Settings.")
        call(url, t, "POST", "/api/services/todo/update_item", JSONObject().put("entity_id", entity).put("item", item.id).put("status", if (done) "completed" else "needs_action").toString())
    }

    fun clearDone(c: Context, entity: String) {
        val url = ShopPrefs(c).haUrl
        val t = token(c) ?: throw Problem("Connect Home Assistant again in Settings.")
        call(url, t, "POST", "/api/services/todo/remove_completed_items", JSONObject().put("entity_id", entity).toString())
    }
}

/**
 * Home Assistant through the household's Plenty Connect server: the server already keeps Home Assistant's to-do
 * lists in step with Plenty To Do, so a thing added here is a to-do on that list (Plenty To Do shows it too) and the
 * server puts it on Home Assistant within a minute. Nothing about Home Assistant is kept on this phone.
 */
object ServerHomeAssistant {
    private const val TODO = "todo"

    /** Home Assistant on the server, if it's connected and you're allowed to use it: its to-do lists. Background thread. */
    fun lists(c: Context): List<Pair<String, String>>? {
        val client = Connect.client(c)
        if (!client.isJoined) return null
        val ha = client.hello()["homeAssistant"] as? JsonObject ?: return null
        if (ha["connected"]?.jsonPrimitive?.booleanOrNull != true) return null
        return (ha["lists"] as? JsonArray)?.mapNotNull { (it as? JsonObject) }?.mapNotNull { o ->
            val e = o["entity"]?.jsonPrimitive?.contentOrNull ?: return@mapNotNull null
            e to (o["name"]?.jsonPrimitive?.contentOrNull ?: e)
        }.orEmpty()
    }

    private fun send(c: Context, changes: List<JsonObject>) {
        if (changes.isEmpty()) return
        val answer = Connect.client(c).call("POST", "/api/v1/sync", buildJsonObject {
            put("lastWins", true)
            put("changes", JsonArray(changes))
        }).jsonObject
        val bad = (answer["results"] as? JsonArray).orEmpty().mapNotNull { it as? JsonObject }.firstOrNull { it["error"] != null }
        if (bad != null) throw IOException(RecipesSync.refusedWords(c, bad["error"]?.jsonPrimitive?.contentOrNull)?.takeIf { bad["error"]?.jsonPrimitive?.contentOrNull in setOf("too-big", "full") }
            ?: c.getString(R.string.rc_shop_server_refused))
    }

    fun add(c: Context, entity: String, listName: String, names: List<String>) {
        val prefix = Connect.client(c).prefix ?: throw IOException(c.getString(R.string.rc_shop_join_again))
        val now = System.currentTimeMillis()
        send(c, names.mapIndexed { i, n ->
            buildJsonObject {
                put("c", TODO)
                put("id", prefix + "shop" + UUID.randomUUID().toString().replace("-", "").take(16))
                put("base", 0)
                // on the household's Home Assistant list, shared the way that list is
                put("owner", "household")
                put("share", "household")
                put("deleted", false)
                put("data", buildJsonObject {
                    put("list", listName)
                    put("haList", entity)
                    put("title", n)
                    put("done", false)
                    put("order", (now + i).toDouble())
                    // a shopping item (the web page shows shopping lists in their own view)
                    put("shopping", true)
                })
            }
        })
    }

    private class Row(val item: ShopItem, val data: JsonObject, val share: String)

    private fun rows(c: Context, entity: String): List<Row> {
        val client = Connect.client(c)
        val latest = LinkedHashMap<String, Row?>()
        var since = 0L
        repeat(50) {
            val a = client.call("GET", "/api/v1/sync?c=$TODO&since=$since&limit=2000").jsonObject
            for (ch in (a["changes"] as? JsonArray).orEmpty().map { it.jsonObject }) {
                val id = ch["id"]?.jsonPrimitive?.contentOrNull ?: continue
                val d = ch["data"] as? JsonObject
                if (ch["deleted"]?.jsonPrimitive?.booleanOrNull == true || d == null) {
                    latest[id] = null
                    continue
                }
                if (d["haList"]?.jsonPrimitive?.contentOrNull != entity || d["kind"]?.jsonPrimitive?.contentOrNull == "list") {
                    latest.remove(id)
                    continue
                }
                latest[id] = Row(
                    ShopItem(id = id, name = d["title"]?.jsonPrimitive?.contentOrNull.orEmpty(), done = d["done"]?.jsonPrimitive?.booleanOrNull == true,
                        rev = ch["rev"]?.jsonPrimitive?.longOrNull ?: 0),
                    d, ch["share"]?.jsonPrimitive?.contentOrNull ?: "household",
                )
            }
            since = a["until"]?.jsonPrimitive?.longOrNull ?: since
            if (a["more"]?.jsonPrimitive?.booleanOrNull != true) return latest.values.filterNotNull().filter { it.item.name.isNotBlank() }
        }
        return latest.values.filterNotNull().filter { it.item.name.isNotBlank() }
    }

    fun items(c: Context, entity: String): List<ShopItem> = rows(c, entity).map { it.item }

    fun setDone(c: Context, entity: String, items: List<ShopItem>, done: Boolean) {
        val byId = rows(c, entity).associateBy { it.item.id }
        send(c, items.mapNotNull { byId[it.id] }.map { r ->
            buildJsonObject {
                put("c", TODO)
                put("id", r.item.id)
                put("base", r.item.rev)
                put("deleted", false)
                put("data", JsonObject(r.data + ("done" to kotlinx.serialization.json.JsonPrimitive(done))))
            }
        })
    }

    fun clearDone(c: Context, entity: String) {
        send(c, rows(c, entity).filter { it.item.done }.map { r ->
            buildJsonObject {
                put("c", TODO)
                put("id", r.item.id)
                put("base", r.item.rev)
                put("deleted", true)
            }
        })
    }
}

/** Where the shopping list is, and adding to it. Network calls: background thread. */
object Shop {
    enum class Via { SERVER, APP, NONE }

    /** The Home Assistant this phone can use: the server's (when connected there), else this app's own, else none. */
    fun via(c: Context, serverLists: List<Pair<String, String>>?): Via = when {
        serverLists != null -> Via.SERVER
        HomeAssistant.isSet(c) -> Via.APP
        else -> Via.NONE
    }

    /** Home Assistant's lists the way they can be reached, or null when there's no Home Assistant. */
    fun haLists(c: Context): Pair<Via, List<Pair<String, String>>>? {
        val server = try {
            ServerHomeAssistant.lists(c)
        } catch (_: Exception) {
            null
        }
        return when (via(c, server)) {
            Via.SERVER -> Via.SERVER to server.orEmpty()
            Via.APP -> Via.APP to HomeAssistant.lists(c)
            Via.NONE -> null
        }
    }

    /** The list things go on: the one picked, or Home Assistant's Shopping List, or the first with "shop" in its name. */
    fun pickList(c: Context, lists: List<Pair<String, String>>): Pair<String, String>? {
        val p = ShopPrefs(c)
        return lists.firstOrNull { it.first == p.haList }
            ?: lists.firstOrNull { it.first == "todo.shopping_list" }
            ?: lists.firstOrNull { it.second.contains("shop", true) || it.first.contains("shop") }
            ?: lists.firstOrNull()
    }

    /** Adds [names] to Home Assistant's list. Returns the list's name. */
    fun toHomeAssistant(c: Context, names: List<String>): String {
        val (via, lists) = haLists(c) ?: throw IOException(c.getString(R.string.rc_shop_no_ha))
        val (entity, name) = pickList(c, lists) ?: throw IOException(c.getString(R.string.rc_shop_no_lists))
        when (via) {
            Via.SERVER -> ServerHomeAssistant.add(c, entity, name, names)
            else -> HomeAssistant.add(c, entity, names)
        }
        return name
    }

    /** The names of a recipe's ingredients, ready for a shopping list ("2 cups plain flour, sifted" -> "Plain flour"). */
    fun names(ingredients: List<Ingredient>): List<String> = ingredients.filter { !it.heading }.map { name(it.text) }.filter { it.isNotEmpty() }
        .distinctBy { it.lowercase(Locale.ROOT) }

    private val DROP = Regex("^(?:(?:large|small|medium|big|fresh|freshly|finely|roughly|thinly|chopped|diced|sliced|grated|minced|crushed|ground|whole|ripe|extra|heaped|level|good|quality|a|an|about|approx\\.?|of)\\s+)+", RegexOption.IGNORE_CASE)

    fun name(line: String): String {
        val p = IngredientParser.parse(line)
        var n = p.item.ifEmpty { line.trim().lowercase(Locale.ROOT) }
        n = n.replace(DROP, "").replace(Regex("\\s+(?:to taste|to serve|for serving|optional)$", RegexOption.IGNORE_CASE), "").trim().trim('-', '–', ',', '.', ':')
        if (n.isEmpty()) return ""
        return n.replaceFirstChar { it.titlecase(Locale.getDefault()) }.take(120)
    }
}

/**
 * "Add to shopping list": each thing with its name ready to change, a tick to leave some out, and one button to add
 * them. The first time, it asks where the list should be.
 */
object ShopSheet {
    fun show(a: Activity, names: List<String>, title: String = a.getString(R.string.rc_shop_add_title)) {
        if (names.isEmpty()) {
            a.toast(R.string.rc_shop_nothing)
            return
        }
        val prefs = ShopPrefs(a)
        if (prefs.mode.isEmpty()) {
            firstTime(a) { show(a, names, title) }
            return
        }
        val ink = a.getProperTextColor()
        val box = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL; setPadding(Bits.dp(a, 20), Bits.dp(a, 4), Bits.dp(a, 20), 0) }
        val where = PlentyUi.text(a, a.getString(if (prefs.mode == ShopPrefs.HA) R.string.rc_shop_goes_ha else R.string.rc_shop_goes_here), 0.85f).apply { alpha = 0.8f }
        box.addView(where)
        val rows = names.map { n ->
            val tick = CheckBox(a).apply {
                isChecked = true
                buttonTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
                contentDescription = a.getString(R.string.rc_shop_include_x, n)
            }
            val field = Bits.field(a, a.getString(R.string.rc_shop_name_hint)).apply {
                setText(n)
                contentDescription = a.getString(R.string.rc_shop_name_of_x, n)
            }
            box.addView(LinearLayout(a).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(0, Bits.dp(a, 6), 0, 0)
                addView(tick)
                addView(field, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            })
            tick to field
        }
        if (prefs.mode == ShopPrefs.HA) box.addView(restockTip(a, ink))
        val d = org.plentysoftware.ui.PlentyAlertBuilder(a)
            .setTitle(title)
            .setView(ScrollView(a).apply { addView(box) })
            .setPositiveButton(R.string.rc_shop_add_button, null)
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(a)
        d.getButton(androidx.appcompat.app.AlertDialog.BUTTON_POSITIVE)?.setOnClickListener {
            val picked = rows.filter { it.first.isChecked }.map { it.second.text.toString().trim() }.filter { it.isNotEmpty() }.distinctBy { it.lowercase(Locale.ROOT) }
            if (picked.isEmpty()) {
                a.toast(R.string.rc_shop_none_ticked)
                return@setOnClickListener
            }
            d.dismiss()
            add(a, picked)
        }
    }

    /** Adds the names where the list is, and says how it went. */
    fun add(a: Activity, names: List<String>) {
        val prefs = ShopPrefs(a)
        if (prefs.mode != ShopPrefs.HA) {
            ensureBackgroundThread {
                val n = LocalShop.add(a, names)
                a.runOnUiThread { a.toast(a.resources.getQuantityString(R.plurals.rc_shop_added_here, n, n)) }
            }
            return
        }
        ensureBackgroundThread {
            val result = try {
                Result.success(Shop.toHomeAssistant(a, names))
            } catch (e: Exception) {
                Result.failure(e)
            }
            a.runOnUiThread {
                if (a.isDestroyed) return@runOnUiThread
                result.onSuccess { list ->
                    a.toast(a.resources.getQuantityString(R.plurals.rc_shop_added_ha, names.size, names.size, list))
                }.onFailure { e ->
                    // Home Assistant couldn't be reached: nothing's lost, it can go on this app's own list instead
                    org.plentysoftware.ui.PlentyAlertBuilder(a)
                        .setTitle(R.string.rc_shop_ha_failed)
                        .setMessage((e.message ?: a.getString(R.string.rc_shop_no_ha)) + "\n\n" + a.getString(R.string.rc_shop_ha_failed_body))
                        .setPositiveButton(R.string.rc_shop_keep_here_instead) { _, _ ->
                            ensureBackgroundThread {
                                val n = LocalShop.add(a, names)
                                a.runOnUiThread { a.toast(a.resources.getQuantityString(R.plurals.rc_shop_added_here, n, n)) }
                            }
                        }
                        .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                        .showPlenty(a)
                }
            }
        }
    }

    /** "Have Restock? It picks these up from Home Assistant too", with an ⓘ that says more and links to Restock. */
    fun restockTip(a: Activity, ink: Int): View = LinearLayout(a).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        setPadding(0, Bits.dp(a, 12), 0, Bits.dp(a, 4))
        addView(PlentyUi.text(a, a.getString(R.string.rc_shop_restock_short), 0.82f).apply { alpha = 0.85f }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        addView(PlentyUi.iconButton(a, org.fossify.commons.R.drawable.plenty_ic_info, a.getString(R.string.rc_shop_restock_title), ink) { restockInfo(a) })
    }

    fun restockInfo(a: Activity) {
        org.plentysoftware.ui.PlentyAlertBuilder(a)
            .setTitle(R.string.rc_shop_restock_title)
            .setMessage(R.string.rc_shop_restock_body)
            .setPositiveButton(R.string.rc_shop_restock_open) { _, _ ->
                try {
                    a.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(ShopPrefs.RESTOCK_URL)))
                } catch (_: Exception) {
                    a.toast(org.fossify.commons.R.string.no_app_found)
                }
            }
            .setNegativeButton(R.string.rc_close, null)
            .showPlenty(a)
    }

    /**
     * The first thing added: where should the list be? With Home Assistant on hand (through the server, or connected
     * here), it asks: Home Assistant (no Shop tab needed) or this app's own list (on a Shop tab). Without, the list
     * is here, and Settings says how to use Home Assistant instead.
     */
    fun firstTime(a: Activity, then: () -> Unit) {
        ensureBackgroundThread {
            val ha = try {
                Shop.haLists(a)
            } catch (_: Exception) {
                null
            }
            a.runOnUiThread {
                if (a.isDestroyed) return@runOnUiThread
                val prefs = ShopPrefs(a)
                if (ha == null) {
                    prefs.mode = ShopPrefs.HERE
                    prefs.tab = true
                    org.plentysoftware.ui.PlentyAlertBuilder(a)
                        .setTitle(R.string.rc_shop_first_title)
                        .setMessage(R.string.rc_shop_first_here_body)
                        .setPositiveButton(org.fossify.commons.R.string.ok) { _, _ -> then() }
                        .showPlenty(a)
                    return@runOnUiThread
                }
                val list = Shop.pickList(a, ha.second)?.second ?: a.getString(R.string.rc_shop_ha_shopping)
                val d = org.plentysoftware.ui.PlentyAlertBuilder(a)
                    .setTitle(R.string.rc_shop_first_title)
                    .setMessage(a.getString(if (ha.first == Shop.Via.SERVER) R.string.rc_shop_first_ha_server else R.string.rc_shop_first_ha_app, list))
                    .setPositiveButton(R.string.rc_shop_use_ha) { _, _ ->
                        prefs.mode = ShopPrefs.HA
                        Shop.pickList(a, ha.second)?.let { (e, n) -> prefs.haList = e; prefs.haListName = n }
                        then()
                    }
                    .setNegativeButton(R.string.rc_shop_keep_here) { _, _ ->
                        prefs.mode = ShopPrefs.HERE
                        prefs.tab = true
                        then()
                    }
                    .setCancelable(false)
                    .showPlenty(a)
                d.setCanceledOnTouchOutside(false)
            }
        }
    }
}
