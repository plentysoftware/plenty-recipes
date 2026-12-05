package org.plentysoftware.recipes

import android.app.NotificationManager
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.format.DateUtils
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ScrollView
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.dialogs.ConfirmationDialog
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread

/** Plenty Recipes' settings, the same layout, names and behaviour as every Plenty app (Restock style). */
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
        TIMERS -> timersPage()
        SHOPPING -> shoppingPage()
        PERMISSIONS -> permissionsPage()
        ABOUT -> about()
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
        return SharedPages.main(
            context = this,
            icon = R.drawable.rc_ic_recipes,
            description = s(R.string.rs_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.rs_section_recipes), listOf(
                        SettingsRow.Page(s(R.string.rs_recipes_plan), R.drawable.rc_ic_recipes, RECIPES),
                        SettingsRow.Page(s(R.string.rs_shopping), R.drawable.rc_ic_basket, SHOPPING, summary = { shopSummary() }),
                        SettingsRow.Action(s(R.string.rs_history), icon = R.drawable.rc_ic_history, value = { CookingHistory.all(this).size.takeIf { it > 0 }?.toString() }) { a ->
                            a.startActivity(Intent(a, HistoryActivity::class.java))
                        },
                    )
                ),
            ),
            // cooking timers ring as notifications (alarms): they're in Notifications, like every Plenty app's; what
            // the app is allowed to do has its own page right under them
            notificationRows = listOf(
                SettingsRow.Page(s(R.string.rs_timers), R.drawable.rc_ic_timer, TIMERS),
                SettingsRow.Page(s(R.string.rs_permissions), R.drawable.rc_ic_shield, PERMISSIONS, summary = { permissionsSummary() }),
            ),
            helpUrl = "$REPO#help",
            aboutPage = ABOUT,
            // for anyone without a GitHub account (Send feedback opens GitHub issues)
            extraHelp = listOf(SettingsRow.Action(s(R.string.rs_feedback_email), s(R.string.rs_feedback_email_info), icon = org.fossify.commons.R.drawable.plenty_ic_send) { a -> emailSupport(a) }),
            openBin = { a -> a.startActivity(Intent(a, BinActivity::class.java)) },
        )
    }

    private fun recipesPage() = SettingsPage(
        RECIPES, s(R.string.rs_recipes_plan), R.drawable.rc_ic_recipes, s(R.string.rs_recipes_plan_desc), listOf(
            SettingsSection(
                s(R.string.rs_section_recipes), listOf(
                    SettingsRow.Choice(s(R.string.rs_default_serves), s(R.string.rs_default_serves_info), { (1..12).map { it to it.toString() } }, { prefs.defaultServes }, { prefs.defaultServes = it }),
                    SettingsRow.Choice(s(R.string.rs_sort), null, {
                        listOf("recent" to s(R.string.rc_sort_recent), "az" to s(R.string.rc_sort_az), "quick" to s(R.string.rc_sort_quick), "cooked" to s(R.string.rc_sort_cooked))
                    }, { prefs.sort }, { prefs.sort = it }),
                    SettingsRow.Choice(s(R.string.rs_amounts), s(R.string.rs_amounts_info), {
                        listOf(Amounts.AS_WRITTEN to s(R.string.rs_amounts_written), Amounts.METRIC to s(R.string.rs_amounts_metric), Amounts.US to s(R.string.rs_amounts_us))
                    }, { prefs.units.takeIf { it == Amounts.METRIC || it == Amounts.US } ?: Amounts.AS_WRITTEN }, { prefs.units = it }),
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
                s(R.string.rs_section_widget), listOf(
                    SettingsRow.Action(s(R.string.rs_widget_add), s(R.string.rs_widget_add_info)) { a -> addWidget(a) },
                )
            ),
            SettingsSection(
                s(R.string.rs_section_coming), listOf(
                    SettingsRow.Note(s(R.string.rs_restock_note)),
                )
            ),
        )
    )

    /** Puts the Today widget on the home screen (Android asks first), or says how where that can't be done. */
    private fun addWidget(a: android.app.Activity) {
        val m = android.appwidget.AppWidgetManager.getInstance(a)
        val ok = try {
            m != null && m.isRequestPinAppWidgetSupported && m.requestPinAppWidget(android.content.ComponentName(a, TodayWidget::class.java), null, null)
        } catch (_: Exception) {
            false
        }
        if (!ok) androidx.appcompat.app.AlertDialog.Builder(a)
            .setTitle(R.string.rs_widget_add)
            .setMessage(R.string.rs_widget_by_hand)
            .setPositiveButton(org.fossify.commons.R.string.ok, null)
            .showPlenty(a)
    }

    // ------------------------------------------------------------------------------------------------ Shopping list

    private val shop by lazy { ShopPrefs(this) }

    private fun shopSummary(): String = s(when (shop.mode) {
        ShopPrefs.HA -> R.string.rs_shop_to_ha
        ShopPrefs.HERE -> R.string.rs_shop_to_here
        else -> R.string.rs_shop_not_yet
    })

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
                r.onFailure { toast(it.message ?: s(R.string.rc_shop_no_ha)) }
                r.onSuccess { (_, lists) ->
                    if (lists.isEmpty()) {
                        toast(R.string.rc_shop_no_lists)
                        return@onSuccess
                    }
                    val now = Shop.pickList(this, lists)?.first
                    androidx.appcompat.app.AlertDialog.Builder(this)
                        .setTitle(R.string.rs_shop_which_list)
                        .setSingleChoiceItems(lists.map { it.second }.toTypedArray(), lists.indexOfFirst { it.first == now }) { d, i ->
                            shop.haList = lists[i].first
                            shop.haListName = lists[i].second
                            d.dismiss()
                            screen.draw()
                        }
                        .setNegativeButton(org.fossify.commons.R.string.cancel, null)
                        .showPlenty(this)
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
        }
        val token = Bits.field(this, s(if (HomeAssistant.isSet(this)) R.string.rs_ha_token_keep_hint else R.string.rs_ha_token_hint)).apply {
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD
        }
        box.addView(PlentyUi.text(this, s(R.string.rs_ha_connect_body), 0.88f).apply { setPadding(0, 0, 0, Bits.dp(context, 10)) })
        box.addView(url)
        box.addView(token, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@RecipesSettingsActivity, 8) })
        box.addView(PlentyUi.text(this, s(R.string.rs_ha_token_private), 0.78f).apply { alpha = 0.75f; setPadding(0, Bits.dp(context, 8), 0, 0) })
        val d = androidx.appcompat.app.AlertDialog.Builder(this)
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
                        SettingsRow.Action(s(R.string.rc_shop_restock_title), s(R.string.rc_shop_restock_short), icon = org.fossify.commons.R.drawable.plenty_ic_info) { a -> ShopSheet.restockInfo(a) },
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

    private fun timersPage(): SettingsPage {
        return SettingsPage(
            TIMERS, s(R.string.rs_timers), R.drawable.rc_ic_timer, s(R.string.rs_timers_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Choice(s(R.string.rs_sound), null, {
                            listOf("beep" to s(R.string.rs_sound_beep), "alarm" to s(R.string.rs_sound_alarm))
                        }, { timers.sound.takeIf { it == "beep" || it == "alarm" } ?: "beep" }, { timers.sound = it }),
                        SettingsRow.Action(s(R.string.rs_try_sound), s(R.string.rs_try_sound_info)) {
                            startTimer(1, s(R.string.rs_try_sound)) { toast(R.string.rs_try_sound_soon) }
                        },
                        SettingsRow.Toggle(s(R.string.rs_vibrate), null, { timers.vibrate }, { timers.vibrate = it }),
                        SettingsRow.Choice(s(R.string.rs_ring_for), s(R.string.rs_ring_for_info), {
                            listOf(0 to s(R.string.rs_until_stopped), 1 to s(R.string.rs_one_minute), 5 to s(R.string.rs_five_minutes), 10 to s(R.string.rs_ten_minutes))
                        }, { timers.ringFor }, { timers.ringFor = it }),
                        SettingsRow.Toggle(s(R.string.rs_lock_screen), s(R.string.rs_lock_screen_info), { timers.showOnLockScreen }, { timers.showOnLockScreen = it }),
                        SettingsRow.Toggle(s(R.string.rs_screen_on), s(R.string.rs_screen_on_info), { timers.keepScreenOn }, { timers.keepScreenOn = it }),
                    )
                ),
                // what a timer needs to ring on time and through Do Not Disturb is on Permissions
                SettingsSection(null, listOf(SettingsRow.Page(s(R.string.rs_permissions), R.drawable.rc_ic_shield, PERMISSIONS, summary = { permissionsSummary() }))),
            )
        )
    }

    // ------------------------------------------------------------------------------------------------ Permissions

    private fun allowed(on: Boolean) = s(if (on) R.string.rs_allowed else R.string.rs_not_allowed)

    private fun permissionsSummary(): String? {
        val nm = getSystemService(NotificationManager::class.java)
        return if (!nm.areNotificationsEnabled()) s(R.string.rs_perm_needs_you) else null
    }

    /** Everything Plenty Recipes may do on the phone, what it's for, and where to change it. */
    private fun permissionsPage(): SettingsPage {
        val nm = getSystemService(NotificationManager::class.java)
        val am = getSystemService(android.app.AlarmManager::class.java)
        return SettingsPage(
            PERMISSIONS, s(R.string.rs_permissions), R.drawable.rc_ic_shield, s(R.string.rs_permissions_desc), listOf(
                SettingsSection(
                    s(R.string.rs_section_timers_need), listOf(
                        SettingsRow.Action(s(R.string.rs_perm_notifications), s(R.string.rs_perm_notifications_info), value = { allowed(nm.areNotificationsEnabled()) }) { _ ->
                            open(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName))
                        },
                        SettingsRow.Action(s(R.string.rs_perm_alarms), s(R.string.rs_perm_alarms_info), value = { allowed(Build.VERSION.SDK_INT < 31 || am.canScheduleExactAlarms()) },
                            visible = { Build.VERSION.SDK_INT >= 31 }) { _ ->
                            if (Build.VERSION.SDK_INT >= 31) open(Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:$packageName")))
                        },
                        SettingsRow.Action(s(R.string.rs_perm_dnd), s(R.string.rs_perm_dnd_info), value = { allowed(nm.isNotificationPolicyAccessGranted) }) { _ ->
                            open(Intent(Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS))
                        },
                        SettingsRow.Action(s(R.string.rs_perm_full_screen), s(R.string.rs_perm_full_screen_info),
                            value = { allowed(Build.VERSION.SDK_INT < 34 || nm.canUseFullScreenIntent()) }, visible = { Build.VERSION.SDK_INT >= 34 }) { _ ->
                            if (Build.VERSION.SDK_INT >= 34) open(Intent(Settings.ACTION_MANAGE_APP_USE_FULL_SCREEN_INTENT, Uri.parse("package:$packageName")))
                        },
                    )
                ),
                SettingsSection(
                    s(R.string.rs_section_no_permission), listOf(
                        SettingsRow.Note(s(R.string.rs_perm_photos_note)),
                        SettingsRow.Note(s(R.string.rs_perm_internet_note)),
                    )
                ),
                SettingsSection(
                    null, listOf(
                        SettingsRow.Action(s(R.string.rs_perm_all), s(R.string.rs_perm_all_info)) { _ ->
                            open(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName")))
                        },
                    )
                ),
            )
        )
    }

    /** An email to Plenty Software support, with the app's version (nothing else about the phone or your recipes). */
    private fun emailSupport(a: android.app.Activity) {
        val i = Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:")).putExtra(Intent.EXTRA_EMAIL, arrayOf(SUPPORT))
            .putExtra(Intent.EXTRA_SUBJECT, "Plenty Recipes " + BuildConfig.VERSION_NAME)
        try {
            a.startActivity(i)
        } catch (_: Exception) {
            a.toast(org.fossify.commons.R.string.no_app_found)
        }
    }

    private fun open(i: Intent) {
        try {
            startActivity(i)
        } catch (_: Exception) {
            try {
                startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName")))
            } catch (_: Exception) {
            }
        }
    }

    private fun about() = SettingsPage(
        ABOUT, s(R.string.rs_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.rs_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.rs_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.rs_whats_new), value = { "GitHub" }) { SharedPages.openLink(it, "$REPO/releases") },
                    SettingsRow.Action(s(R.string.rs_website), value = { WEBSITE.removePrefix("https://") }) { SharedPages.openLink(it, WEBSITE) },
                    SettingsRow.Action(s(R.string.rs_privacy_policy), value = { "README" }) { SharedPages.openLink(it, "$REPO#privacy") },
                    SettingsRow.Action(s(R.string.rs_security), value = { "SECURITY.md" }) { SharedPages.openLink(it, "$REPO/blob/main/SECURITY.md") },
                    SettingsRow.Action(s(R.string.rs_licence), value = { s(R.string.rs_licence_value) }) { SharedPages.openLink(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.rs_source), value = { REPO.removePrefix("https://") }) { SharedPages.openLink(it, REPO) },
                )
            ),
            SettingsSection(
                s(R.string.rs_credits), listOf(
                    SettingsRow.Note(s(R.string.rs_credits_body)),
                    SettingsRow.Action("Fossify Commons and Fossify Clock", value = { "GPL-3.0" }) { SharedPages.openLink(it, "https://github.com/FossifyOrg") },
                    SettingsRow.Action("Tesseract OCR", value = { "Apache-2.0" }) { SharedPages.openLink(it, "https://github.com/tesseract-ocr/tesseract") },
                    SettingsRow.Action("Tesseract4Android", value = { "Apache-2.0" }) { SharedPages.openLink(it, "https://github.com/adaptech-cz/Tesseract4Android") },
                    SettingsRow.Action("tessdata_fast (English)", value = { "Apache-2.0" }) { SharedPages.openLink(it, "https://github.com/tesseract-ocr/tessdata_fast") },
                    SettingsRow.Action("Mealie", value = { s(R.string.rs_ideas) }) { SharedPages.openLink(it, "https://mealie.io") },
                    SettingsRow.Action("Nextcloud Cookbook", value = { s(R.string.rs_ideas) }) { SharedPages.openLink(it, "https://github.com/nextcloud/cookbook") },
                    SettingsRow.Action("schema.org Recipe", value = { "CC BY-SA 3.0" }) { SharedPages.openLink(it, "https://schema.org/Recipe") },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.rs_privacy)))),
        )
    )

    companion object {
        const val RECIPES = "recipes"
        const val TIMERS = "timers"
        const val SHOPPING = "shopping"
        const val PERMISSIONS = "permissions"
        const val ABOUT = "about"
        const val REPO = "https://github.com/plentysoftware/plenty-recipes"
        const val WEBSITE = "https://apps.plentysoftware.org/recipes/"
        const val SUPPORT = "support@plentysoftware.org"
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
        root.addView(ScrollView(this).apply { addView(Wide.centred(col, 720)) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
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
