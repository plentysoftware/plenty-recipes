package org.plentysoftware.recipes

import android.app.NotificationManager
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.format.DateUtils
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentyPermissions
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread

/**
 * Plenty Recipes' settings: the family's main page (SharedPages.main, the same order and pages as every Plenty app),
 * with Recipes' own section third (Recipes and meal plan, Shopping list, Cooking history), the cooking timers on the
 * Notifications page, and what timers need on the shared Permissions page.
 */
class RecipesSettingsActivity : RecipesBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { RecipesPrefs(this) }
    private val timers by lazy { TimerPrefs(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        RECIPES -> recipesPage()
        SHOPPING -> shoppingPage()
        // the cooking timers are on the Notifications page (0.20.0); the old page names still open it
        SharedPages.NOTIFICATIONS, TIMERS -> notificationsPage()
        // before 0.20.0 these were Recipes' own pages: now the shared ones
        PERMISSIONS -> SharedPages.shared(this, SharedPages.PERMISSIONS) { screen.draw() }
        ABOUT -> SharedPages.shared(this, SharedPages.ABOUT) { screen.draw() }
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, more = listOf(
            SettingsSection(s(R.string.rs_privacy_leaves), listOf(SettingsRow.Note(s(R.string.rs_privacy)))),
        ))
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(RecipesSync.RECIPES to s(R.string.rc_sync_recipes), RecipesSync.PLAN to s(R.string.rc_sync_plan)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                RecipesSync.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        // what each permission is for, in Recipes' words (Settings > Permissions)
        PlentyPermissions.why = mapOf(
            PlentyPermissions.NOTIFICATIONS to s(R.string.rs_perm_notifications_info),
            PlentyPermissions.EXACT_ALARMS to s(R.string.rs_perm_alarms_info),
            PlentyPermissions.FULL_SCREEN to s(R.string.rs_perm_full_screen_info),
            PlentyPermissions.CAMERA to s(R.string.rs_perm_camera_info),
        )
        return SharedPages.main(
            context = this,
            icon = R.drawable.rc_ic_recipes,
            description = s(R.string.rs_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.rs_section_recipes), listOf(
                        SettingsRow.Page(s(R.string.rs_recipes_plan), R.drawable.rc_ic_recipes, RECIPES),
                        SettingsRow.Page(s(R.string.rs_shopping), R.drawable.rc_ic_basket, SHOPPING),
                        SettingsRow.Action(s(R.string.rs_history), icon = R.drawable.rc_ic_history) { a ->
                            a.startActivity(Intent(a, HistoryActivity::class.java))
                        },
                    )
                ),
            ),
            // cooking timers ring as notifications: they're on the Notifications page, like every Plenty app's reminders
            notificationsPage = SharedPages.NOTIFICATIONS,
            permissions = permissionNeeds(),
            // what needs no permission at all, under the list (photos through the photo picker, the internet)
            permissionRows = listOf(
                SettingsRow.Note(s(R.string.rs_perm_photos_note)),
                SettingsRow.Note(s(R.string.rs_perm_internet_note)),
            ),
            helpUrl = "$REPO#help",
            about = SharedPages.AboutInfo(
                sourceUrl = REPO,
                extra = listOf(
                    SettingsRow.Action(s(R.string.rs_privacy_policy), value = { "README" }) { SharedPages.openLink(it, "$REPO#privacy") },
                    SettingsRow.Action(s(R.string.rs_security), value = { "SECURITY.md" }) { SharedPages.openLink(it, "$REPO/blob/main/SECURITY.md") },
                ),
                credits = listOf(
                    "Tesseract OCR (Apache-2.0)" to "https://github.com/tesseract-ocr/tesseract",
                    "Tesseract4Android (Apache-2.0)" to "https://github.com/adaptech-cz/Tesseract4Android",
                    "tessdata_fast, English (Apache-2.0)" to "https://github.com/tesseract-ocr/tessdata_fast",
                    "schema.org Recipe (CC BY-SA 3.0)" to "https://schema.org/Recipe",
                    s(R.string.rs_credit_mealie) to "https://mealie.io",
                    s(R.string.rs_credit_nextcloud) to "https://github.com/nextcloud/cookbook",
                ),
            ),
            openBin = { a -> a.startActivity(Intent(a, BinActivity::class.java)) },
        )
    }

    /**
     * Everything Plenty Recipes may be allowed, for the shared Permissions page: what the manifest asks for
     * (notifications, the camera, full-screen alerts), alarms on Android 12 (from 13 a kitchen timer has them without
     * asking), and Do Not Disturb, which lets a timer ring even when Do Not Disturb holds alarms back.
     */
    private fun permissionNeeds(): List<PlentyPermissions.Need> {
        val declared = PlentyPermissions.declared(this)
        val alarms = if (Build.VERSION.SDK_INT in 31..32 && declared.none { it.id == PlentyPermissions.EXACT_ALARMS }) listOf(PlentyPermissions.exactAlarms(this)) else emptyList()
        val dnd = PlentyPermissions.Need(
            DND, s(R.string.rs_perm_dnd), s(R.string.rs_perm_dnd_info),
            { c -> c.getSystemService(NotificationManager::class.java)?.isNotificationPolicyAccessGranted == true },
        ) { a ->
            try {
                a.startActivity(Intent(Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS))
            } catch (_: Exception) {
                SharedPages.openAppDetails(a)
            }
        }
        return declared + alarms + dnd
    }

    private fun recipesPage() = SettingsPage(
        RECIPES, s(R.string.rs_recipes_plan), R.drawable.rc_ic_recipes, s(R.string.rs_recipes_plan_desc), listOf(
            SettingsSection(
                s(R.string.rs_section_recipes), listOf(
                    SettingsRow.Choice(s(R.string.rs_default_serves), s(R.string.rs_default_serves_info), { (1..12).map { it to it.toString() } }, { prefs.defaultServes }, { prefs.defaultServes = it }),
                    SettingsRow.Choice(s(R.string.rs_sort), null, {
                        listOf("recent" to s(R.string.rc_sort_recent), "az" to s(R.string.rc_sort_az), "quick" to s(R.string.rc_sort_quick), "cooked" to s(R.string.rc_sort_cooked))
                    }, { prefs.sort }, { prefs.sort = it }),
                    // which units is Settings > Format's (metric or US, °C or °F): here only whether to change them
                    SettingsRow.Toggle(s(R.string.rs_convert), s(R.string.rs_convert_info), { prefs.convert }, { prefs.convert = it }),
                    SettingsRow.Toggle(s(R.string.rs_show_nutrition), s(R.string.rs_show_nutrition_info), { prefs.showNutrition }, { prefs.showNutrition = it }),
                )
            ),
            SettingsSection(
                s(R.string.rs_section_plan), listOf(
                    SettingsRow.Toggle(s(R.string.rs_family_plan), s(R.string.rs_family_plan_info), { prefs.familyPlan }, {
                        prefs.familyPlan = it
                        RecipesSync.maybeSync(this, force = true)
                    }),
                    SettingsRow.Note(s(R.string.rs_week_start_note)),
                )
            ),
            SettingsSection(
                s(R.string.rs_section_coming), listOf(
                    SettingsRow.Note(s(R.string.rs_restock_note)),
                )
            ),
        )
    )

    // ------------------------------------------------------------------------------------------------ Shopping list

    private val shop by lazy { ShopPrefs(this) }

    /** Home Assistant's lists in the background, then a picker. */
    private fun pickHaList() {
        toast(R.string.rs_shop_finding_lists)
        ensureBackgroundThread {
            val r = try {
                Result.success(Shop.haLists(this) ?: throw java.io.IOException(s(R.string.rc_shop_no_ha)))
            } catch (e: Exception) {
                Result.failure(e)
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                // said in a box, with what to do next (a toast is easy to miss)
                r.onFailure { PlentyDialogs.show(this, s(R.string.rs_shop_which_list), (it.message ?: s(R.string.rc_shop_no_ha)) + "\n\n" + s(R.string.rs_ha_how), s(org.fossify.commons.R.string.ok), {}) }
                r.onSuccess { (_, lists) ->
                    if (lists.isEmpty()) {
                        PlentyDialogs.show(this, s(R.string.rs_shop_which_list), s(R.string.rc_shop_no_lists), s(org.fossify.commons.R.string.ok), {})
                        return@onSuccess
                    }
                    val now = Shop.pickList(this, lists)?.first
                    PlentyDialogs.choose(this, s(R.string.rs_shop_which_list), null, lists.map { (entity, name) ->
                        PlentyChoice(name, null) {
                            shop.haList = entity
                            shop.haListName = name
                            screen.draw()
                        }
                    }, picked = lists.indexOfFirst { it.first == now })
                }
            }
        }
    }

    /** Home Assistant straight from this app: its address and a long-lived access token. */
    private fun connectHa() {
        val box = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(Bits.dp(context, 20), Bits.dp(context, 8), Bits.dp(context, 20), 0) }
        val url = Bits.field(this, s(R.string.rs_ha_address_hint)).apply {
            setText(shop.haUrl)
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_URI
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_NEXT
        }
        val token = Bits.field(this, s(if (HomeAssistant.isSet(this)) R.string.rs_ha_token_keep_hint else R.string.rs_ha_token_hint)).apply {
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_DONE
        }
        box.addView(PlentyUi.text(this, s(R.string.rs_ha_connect_body), 0.88f).apply { setPadding(0, 0, 0, Bits.dp(context, 10)) })
        box.addView(url)
        box.addView(token, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@RecipesSettingsActivity, 8) })
        box.addView(PlentyUi.text(this, s(R.string.rs_ha_token_private), 0.78f).apply { alpha = 0.75f; setPadding(0, Bits.dp(context, 8), 0, 0) })
        val d = PlentyAlertBuilder(this)
            .setTitle(R.string.rs_ha_connect)
            .setView(ScrollView(this).apply { addView(box) })
            .setPositiveButton(R.string.rs_ha_connect_button, null)
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
        d.getButton(androidx.appcompat.app.AlertDialog.BUTTON_POSITIVE)?.setOnClickListener {
            val u = url.text.toString()
            val t = token.text.toString()
            it.isEnabled = false
            ensureBackgroundThread {
                val r = try {
                    Result.success(HomeAssistant.connect(this, u, t))
                } catch (e: Exception) {
                    Result.failure(e)
                }
                runOnUiThread {
                    if (isDestroyed) return@runOnUiThread
                    it.isEnabled = true
                    r.onFailure { e -> toast(e.message ?: s(R.string.rc_shop_no_ha)) }
                    r.onSuccess { lists ->
                        d.dismiss()
                        Shop.pickList(this, lists)?.let { (e, n) -> shop.haList = e; shop.haListName = n }
                        toast(resources.getQuantityString(R.plurals.rs_ha_connected_n, lists.size, lists.size))
                        screen.draw()
                    }
                }
            }
        }
    }

    private fun shoppingPage(): SettingsPage {
        val joined = org.plentysoftware.connect.Connect.client(this).isJoined
        val ha = { shop.mode == ShopPrefs.HA }
        return SettingsPage(
            SHOPPING, s(R.string.rs_shopping), R.drawable.rc_ic_basket, s(R.string.rs_shopping_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Choice(s(R.string.rs_shop_where), s(R.string.rs_shop_where_info), {
                            listOf(ShopPrefs.HA to s(R.string.rs_shop_where_ha), ShopPrefs.HERE to s(R.string.rs_shop_where_here))
                        }, { shop.mode.ifEmpty { ShopPrefs.HERE } }, {
                            shop.mode = it
                            screen.draw()
                        }),
                        SettingsRow.Toggle(s(R.string.rs_shop_tab), s(R.string.rs_shop_tab_info), { if (ha()) shop.tabForHa() else shop.tab }, {
                            if (ha()) shop.setTabForHa(it) else shop.tab = it
                            screen.draw()
                        }),
                        SettingsRow.Choice(s(R.string.rs_shop_tab_shows), s(R.string.rs_shop_tab_shows_info), {
                            listOf(ShopPrefs.MIRROR to s(R.string.rs_shop_tab_shows_ha), ShopPrefs.HERE to s(R.string.rs_shop_tab_shows_here))
                        }, { shop.tabShows }, {
                            shop.tabShows = it
                            screen.draw()
                        }, visible = { ha() && shop.tabForHa() }),
                    )
                ),
                SettingsSection(
                    s(R.string.rs_section_ha), listOf(
                        SettingsRow.Note(s(if (joined) R.string.rs_ha_server_note else R.string.rs_ha_no_server_note)),
                        SettingsRow.Action(s(R.string.rs_shop_which_list), s(R.string.rs_shop_which_list_info), value = { shop.haListName.ifEmpty { null } }) { pickHaList() },
                        SettingsRow.Action(s(if (HomeAssistant.isSet(this)) R.string.rs_ha_change else R.string.rs_ha_connect), s(R.string.rs_ha_connect_info),
                            value = { shop.haUrl.removePrefix("https://").removePrefix("http://").ifEmpty { null } }) { connectHa() },
                        SettingsRow.Action(s(R.string.rs_ha_forget), s(R.string.rs_ha_forget_info), danger = true, visible = { HomeAssistant.isSet(this) }) {
                            HomeAssistant.forget(this)
                            toast(R.string.rs_ha_forgotten)
                            screen.draw()
                        },
                        SettingsRow.Action(s(R.string.rc_shop_restock_title), s(R.string.rc_shop_restock_short)) { a -> ShopSheet.restockInfo(a) },
                    )
                ),
                SettingsSection(
                    s(R.string.rs_section_shop_here), listOf(
                        SettingsRow.Note(s(R.string.rs_shop_here_note)),
                        SettingsRow.Action(s(R.string.rs_shop_empty_here), null, value = { LocalShop.items(this).size.takeIf { it > 0 }?.toString() }, danger = true,
                            visible = { LocalShop.items(this).isNotEmpty() }) {
                            ConfirmationDialog(this, s(R.string.rs_shop_empty_here_confirm), 0, R.string.rs_shop_empty_here, org.fossify.commons.R.string.cancel) {
                                LocalShop.save(this, emptyList())
                                screen.draw()
                            }
                        },
                    )
                ),
            )
        )
    }

    // ------------------------------------------------------------------------------------------------ Notifications

    /** The cooking timers (how they ring), then Android's notification settings for the app, last. */
    private fun notificationsPage() = SharedPages.notifications(
        this, SharedPages.NOTIFICATIONS, s(R.string.rs_notifications_desc), listOf(
            SettingsSection(
                s(R.string.rs_timers), listOf(
                    SettingsRow.Choice(s(R.string.rs_sound), null, {
                        listOf("beep" to s(R.string.rs_sound_beep), "alarm" to s(R.string.rs_sound_alarm))
                    }, { timers.sound.takeIf { it == "beep" || it == "alarm" } ?: "beep" }, { timers.sound = it }),
                    SettingsRow.Action(s(R.string.rs_try_sound), s(R.string.rs_try_sound_info)) { hearIt() },
                    SettingsRow.Toggle(s(R.string.rs_vibrate), null, { timers.vibrate }, { timers.vibrate = it }),
                    SettingsRow.Choice(s(R.string.rs_ring_for), s(R.string.rs_ring_for_info), {
                        listOf(0 to s(R.string.rs_until_stopped), 1 to s(R.string.rs_one_minute), 5 to s(R.string.rs_five_minutes), 10 to s(R.string.rs_ten_minutes))
                    }, { timers.ringFor }, { timers.ringFor = it }),
                    SettingsRow.Toggle(s(R.string.rs_lock_screen), s(R.string.rs_lock_screen_info), { timers.showOnLockScreen }, { timers.showOnLockScreen = it }),
                    SettingsRow.Toggle(s(R.string.rs_screen_on), s(R.string.rs_screen_on_info), { timers.keepScreenOn }, { timers.keepScreenOn = it }),
                    SettingsRow.Note(s(R.string.rs_timers_note)),
                )
            ),
        ),
    )

    /**
     * Hear it: the timer sound, on the alarm volume, for a few seconds, with a box that says what's playing and stops
     * it (no timer, so nothing is left ringing).
     */
    private fun hearIt() {
        val attrs = android.media.AudioAttributes.Builder().setUsage(android.media.AudioAttributes.USAGE_ALARM)
            .setContentType(android.media.AudioAttributes.CONTENT_TYPE_SONIFICATION).build()
        val beep = android.net.Uri.parse("android.resource://$packageName/${R.raw.rc_beep}")
        val uri = when (timers.sound) {
            "alarm" -> android.media.RingtoneManager.getActualDefaultRingtoneUri(this, android.media.RingtoneManager.TYPE_ALARM) ?: beep
            else -> beep
        }
        fun play(u: android.net.Uri) = try {
            android.media.MediaPlayer().apply {
                setAudioAttributes(attrs)
                setDataSource(this@RecipesSettingsActivity, u)
                isLooping = true
                prepare()
                start()
            }
        } catch (_: Exception) {
            null
        }
        val player = play(uri) ?: play(beep)
        val words = if (timers.sound == "alarm") s(R.string.rs_sound_alarm) else s(R.string.rs_sound_beep)
        val main = android.os.Handler(android.os.Looper.getMainLooper())
        var d: androidx.appcompat.app.AlertDialog? = null
        var stopped = false
        val stop = Runnable {
            if (stopped) return@Runnable
            stopped = true
            try {
                player?.stop()
                player?.release()
            } catch (_: Exception) {
            }
        }
        d = PlentyDialogs.show(this, s(R.string.rs_try_sound), if (player == null) s(R.string.rs_try_sound_failed) else getString(R.string.rs_try_sound_playing, words),
            s(org.fossify.commons.R.string.ok), {})
        d?.setOnDismissListener {
            main.removeCallbacksAndMessages(null)
            stop.run()
        }
        // the sound stops by itself after a few seconds; the box stays until it's closed (so Back still closes it)
        if (d == null) stop.run() else main.postDelayed(stop, 4000)
    }

    companion object {
        const val RECIPES = "recipes"
        const val TIMERS = "timers"
        const val SHOPPING = "shopping"
        const val PERMISSIONS = "permissions"
        const val ABOUT = "about"
        const val DND = "dnd"
        const val REPO = "https://github.com/plentysoftware/plenty-recipes"
    }
}

/** The recycle bin: recipes deleted in the last 30 days, to put back or delete for good. */
class BinActivity : RecipesBaseActivity() {
    private lateinit var top: PlentyTopBar
    private lateinit var col: LinearLayout

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        top = PlentyTopBar(this)
        top.showBack { finish() }
        top.setTitle(getString(R.string.rc_bin))
        top.addAction(org.fossify.commons.R.drawable.ic_delete_vector, getString(R.string.rc_empty_bin)) { empty() }
        root.addView(top)
        col = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val p = Bits.dp(context, 12)
            setPadding(p, Bits.dp(context, 8), p, Bits.dp(context, 24))
        }
        val scroll = ScrollView(this).apply { addView(Wide.centred(col, 720)) }
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        // the last recipe stays clear of Android's own bars
        PlentyUi.padForBottomBar(scroll)
    }

    override fun onResume() {
        super.onResume()
        top.colour()
        window.decorView.setBackgroundColor(getProperBackgroundColor())
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        draw()
    }

    private fun draw() {
        col.removeAllViews()
        val items = RecipeStore.get(this).binned()
        col.addView(PlentyUi.text(this, getString(R.string.rc_bin_info, RecipeStore.BIN_DAYS), 0.88f).apply { alpha = 0.8f; setPadding(Bits.dp(context, 6), Bits.dp(context, 8), Bits.dp(context, 6), Bits.dp(context, 8)) })
        if (items.isEmpty()) col.addView(PlentyUi.text(this, getString(R.string.rc_bin_empty), 1f).apply { gravity = Gravity.CENTER; alpha = 0.7f; setPadding(0, Bits.dp(context, 40), 0, 0) })
        for ((r, at) in items) {
            col.addView(Bits.recipeCard(this, r, getString(R.string.rc_deleted_when, DateUtils.getRelativeTimeSpanString(at, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS))) {
                ConfirmationDialog(this, getString(R.string.rc_restore_x, r.name), 0, R.string.rc_restore, org.fossify.commons.R.string.cancel) {
                    RecipeStore.get(this).restore(r.id)
                    RecipesSync.maybeSync(this, force = true)
                    toast(R.string.rc_restored)
                    draw()
                }
            })
        }
    }

    private fun empty() {
        val n = RecipeStore.get(this).binned().size
        if (n == 0) {
            toast(R.string.rc_bin_empty)
            return
        }
        ConfirmationDialog(this, getString(R.string.rc_empty_bin_confirm, n), 0, R.string.rc_empty_bin, org.fossify.commons.R.string.cancel) {
            ensureBackgroundThread {
                RecipeStore.get(this).emptyBin()
                runOnUiThread { draw() }
            }
        }
    }
}
