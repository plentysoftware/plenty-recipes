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
                    )
                ),
            ),
            // cooking timers ring as notifications (alarms): they're in Notifications, like every Plenty app's
            notificationRows = listOf(SettingsRow.Page(s(R.string.rs_timers), R.drawable.rc_ic_timer, TIMERS)),
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
            openBin = { a -> a.startActivity(Intent(a, BinActivity::class.java)) },
        )
    }

    private fun recipesPage() = SettingsPage(
        RECIPES, s(R.string.rs_recipes_plan), R.drawable.rc_ic_recipes, s(R.string.rs_recipes_plan_desc), listOf(
            SettingsSection(
                s(R.string.rs_section_recipes), listOf(
                    SettingsRow.Choice(s(R.string.rs_default_serves), s(R.string.rs_default_serves_info), { (1..12).map { it to it.toString() } }, { prefs.defaultServes }, { prefs.defaultServes = it }),
                    SettingsRow.Choice(s(R.string.rs_sort), null, {
                        listOf("recent" to s(R.string.rc_sort_recent), "az" to s(R.string.rc_sort_az), "quick" to s(R.string.rc_sort_quick))
                    }, { prefs.sort }, { prefs.sort = it }),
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

    private fun timersPage(): SettingsPage {
        val nm = getSystemService(NotificationManager::class.java)
        val am = getSystemService(android.app.AlarmManager::class.java)
        fun allowed(on: Boolean) = s(if (on) R.string.rs_allowed else R.string.rs_not_allowed)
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
                SettingsSection(
                    s(R.string.rs_permissions), listOf(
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
            )
        )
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
        const val ABOUT = "about"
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
