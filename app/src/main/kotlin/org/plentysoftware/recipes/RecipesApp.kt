package org.plentysoftware.recipes

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.view.ViewCompat
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperPrimaryColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread

/** Plenty Recipes' application (Fossify's, which sets up the shared code). */
class RecipesApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        org.plentysoftware.bin.PlentyBin.opener = { a -> a.startActivity(Intent(a, BinActivity::class.java)) }
        org.plentysoftware.bin.PlentyBin.emptier = { c -> RecipeStore.get(c).emptyBin() }
        // Settings > Your data
        org.plentysoftware.share.PlentyData.app = RecipesData
        // scheduled backups (Settings › Backups): the same export as Your data's
        org.plentysoftware.share.PlentyBackups.schedule(this)
        // Plenty Connect: background sync at the phone's interval (the same for every Plenty app), soon after changes
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> RecipesSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> RecipesSync.forget(c) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(
            RecipesSync.RECIPES to getString(R.string.rc_sync_recipes),
            RecipesSync.PLAN to getString(R.string.rc_sync_plan),
        )
        // Recipes' own settings files go in settings files, Move and Export everything (never the Home Assistant
        // token or address: the shared rules leave anything secret out). Every setting a person can change is listed
        // with its default, so the settings reach a fresh phone too.
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_recipes", mapOf(
            "family_plan" to true, "plan_breakfast" to false, "plan_lunch" to true, "default_serves" to 4,
            "show_nutrition" to true, "sort" to "recent", "convert" to false,
        ))
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_recipes_shop", mapOf(
            "mode" to "", "tab" to true, "tab_shows" to ShopPrefs.MIRROR, "tab_for_ha" to false,
            "ha_list" to "", "ha_list_name" to "",
        ))
        // the Home Assistant address and the one-time Restock note are this phone's own
        org.plentysoftware.settings.PlentySettingsFile.phoneOnly("plenty_recipes_shop", "ha_url", "told_restock")
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_recipes_timer_settings", mapOf(
            "sound" to "beep", "vibrate" to true, "ring_for" to 0, "screen_on" to true, "lock_screen" to true,
        ))
        org.plentysoftware.settings.PlentySettingsRules.appTextRules += mapOf(
            "sort" to { v -> v in setOf("recent", "az", "quick", "cooked") },
            "mode" to { v -> v in setOf("", ShopPrefs.HA, ShopPrefs.HERE) },
            "tab_shows" to { v -> v in setOf(ShopPrefs.MIRROR, ShopPrefs.HERE) },
            "ha_list" to { v -> v.isEmpty() || Regex("^todo\\.[a-z0-9_]+$").matches(v) },
            "sound" to { v -> v in setOf("beep", "alarm") },
        )
        // Amounts (as written / metric / US) became Convert amounts, to Settings > Format's units
        RecipesPrefs(this).moveUnitsToFormat(this)
        // the Today widget, under Settings > Make it yours
        org.plentysoftware.settings.SharedPages.makeItYoursExtras = { c -> TodayWidget.settings(c) }
        // Sync with your other phone, and through a folder (Settings > Plenty Connect > Other ways to sync)
        org.plentysoftware.sync.PlentySync.register(this, RecipesPhoneSync)
        CookTimers.channels(this)
        // the Today widget follows the plan (and recipe names) as they change: once things settle (a sync saves
        // many recipes in a row), and off the main thread
        val main = android.os.Handler(android.os.Looper.getMainLooper())
        val redraw = Runnable {
            ensureBackgroundThread {
                try {
                    TodayWidget.update(this)
                } catch (_: Exception) {
                }
            }
        }
        RecipeStore.onChange {
            main.removeCallbacks(redraw)
            main.postDelayed(redraw, 1500)
            // a paired phone hears soon, if it's listening (not for changes that came from it)
            if (!RecipesPhoneSync.applying) org.plentysoftware.sync.PlentySync.soon(this)
        }
        // the recycle bin empties itself after 30 days
        ensureBackgroundThread {
            try {
                RecipeStore.get(this).emptyBin(RecipeStore.BIN_DAYS)
            } catch (_: Exception) {
            }
        }
    }
}

/** Every Plenty Recipes screen: Fossify's base screen with Plenty Recipes' name and icon. */
abstract class RecipesBaseActivity : BaseSimpleActivity() {
    /** Starts a cooking timer, asking first (once) to show notifications, which is how a timer rings. */
    fun startTimer(seconds: Int, label: String, recipeId: String = "", step: Int = -1, then: (() -> Unit)? = null) {
        handleNotificationPermission { _ ->
            CookTimers.start(this, seconds, label, recipeId, step)
            then?.invoke()
        }
    }

    /**
     * Send once: [recipes] with their photos to someone nearby (a QR code their Plenty Recipes scans, fetched over
     * Wi-Fi when it's big), or as plain text through another app ("Send another way").
     */
    fun sendOnce(recipes: List<Recipe>, title: String) {
        toast(R.string.rc_preparing)
        ensureBackgroundThread {
            // as plain text if the photos can't be packed (or the phone runs short of memory doing it)
            val text = try { RecipesData.sendText(this, recipes) } catch (_: Exception) { null } catch (_: OutOfMemoryError) { null }
            val plain = recipes.joinToString("\n\n") { RecipeText.toText(it) }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                org.plentysoftware.share.SendOnce(this, title, text ?: plain, shareText = plain)
            }
        }
    }

    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}

/** Small pieces of screen every Plenty Recipes screen uses. */
object Bits {
    fun dp(c: Context, v: Int) = PlentyUi.dp(c, v)

    fun label(c: Context, text: String) = PlentyUi.text(c, text.uppercase(), 0.72f, bold = true).apply {
        alpha = 0.75f
        letterSpacing = 0.06f
        setPadding(dp(c, 6), dp(c, 16), 0, dp(c, 6))
        contentDescription = text
        ViewCompat.setAccessibilityHeading(this, true)
    }

    fun card(c: Context, vertical: Boolean = false, build: LinearLayout.() -> Unit) = LinearLayout(c).apply {
        orientation = if (vertical) LinearLayout.VERTICAL else LinearLayout.HORIZONTAL
        gravity = if (vertical) Gravity.START else Gravity.CENTER_VERTICAL
        minimumHeight = dp(c, if (PlentyTheme.bigTouch(c)) 64 else 56)
        setPadding(dp(c, 14), dp(c, 10), dp(c, 14), dp(c, 10))
        PlentyUi.card(this)
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { setMargins(0, dp(c, 4), 0, dp(c, 4)) }
        build()
    }

    fun clickable(v: View, onClick: (View) -> Unit) {
        v.isClickable = true
        v.isFocusable = true
        val tv = android.util.TypedValue()
        v.context.theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
        v.foreground = v.context.getDrawable(tv.resourceId)
        v.setOnClickListener { onClick(it) }
    }

    /** A pill-shaped button: filled with the accent (main actions) or outlined. */
    fun button(c: Context, text: String, filled: Boolean, icon: Int? = null, onClick: (View) -> Unit): TextView {
        val accent = PlentyTheme.buttonColor(c)
        val ink = if (filled) PlentyTheme.onColor(accent) else c.getProperTextColor()
        return TextView(c).apply {
            this.text = text
            gravity = Gravity.CENTER
            textSize = 15f
            setTypeface(typeface, android.graphics.Typeface.BOLD)
            setTextColor(ink)
            minHeight = dp(c, if (PlentyTheme.bigTouch(c)) 56 else 48)
            setPadding(dp(c, 16), dp(c, 8), dp(c, 16), dp(c, 8))
            background = if (filled) PlentyUi.rounded(c, accent, 16) else PlentyUi.rounded(c, PlentyUi.cardColor(c), 16, stroke = PlentyTheme.mix(ink, PlentyUi.cardColor(c), 0.75f))
            if (icon != null) {
                val d = c.getDrawable(icon)?.mutate()
                d?.setTint(ink)
                d?.setBounds(0, 0, dp(c, 20), dp(c, 20))
                setCompoundDrawablesRelative(d, null, null, null)
                compoundDrawablePadding = dp(c, 8)
            }
            clickable(this, onClick)
        }
    }

    /**
     * A text box, the same everywhere in the app: its own card colour with a clear edge, text at a readable size, and
     * the hint (what to type) dark enough to read at a glance but still plainly a hint, in light, dark and high contrast.
     */
    fun field(c: Context, hint: String, multi: Boolean = false): android.widget.EditText = android.widget.EditText(c).apply {
        val card = PlentyUi.cardColor(c)
        val ink = c.getProperTextColor()
        this.hint = hint
        textSize = 16f
        setTextColor(ink)
        // hint words readable at 4.5:1 on the box (the family's shared rule, WCAG 2.2 AA)
        PlentyUi.readableHint(this, card)
        background = PlentyUi.rounded(c, card, 14, stroke = PlentyTheme.mix(ink, card, 0.6f))
        val p = dp(c, 14)
        setPadding(p, dp(c, 12), p, dp(c, 12))
        minHeight = dp(c, if (PlentyTheme.bigTouch(c)) 56 else 50)
        if (multi) {
            isSingleLine = false
            gravity = Gravity.TOP or Gravity.START
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE or android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        } else {
            isSingleLine = true
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        }
        contentDescription = hint
    }

    /** A chip: picked ones are filled with the accent. */
    fun chip(c: Context, text: String, on: Boolean, onClick: (View) -> Unit): TextView {
        val accent = PlentyTheme.buttonColor(c)
        val card = PlentyUi.cardColor(c)
        return TextView(c).apply {
            this.text = text
            gravity = Gravity.CENTER
            textSize = 14f
            setTextColor(if (on) PlentyTheme.onColor(accent) else c.getProperTextColor())
            if (on) setTypeface(typeface, android.graphics.Typeface.BOLD)
            // 48dp tall at least, so every chip is easy to tap (WCAG 2.2)
            minHeight = dp(c, 48)
            minWidth = dp(c, 48)
            setPadding(dp(c, 14), dp(c, 6), dp(c, 14), dp(c, 6))
            background = if (on) PlentyUi.rounded(c, accent, 14) else PlentyUi.rounded(c, card, 14, stroke = PlentyTheme.mix(c.getProperTextColor(), card, 0.8f))
            contentDescription = text
            clickable(this, onClick)
            // a button that screen readers say is selected (or not)
            isSelected = on
            androidx.core.view.ViewCompat.setAccessibilityDelegate(this, object : androidx.core.view.AccessibilityDelegateCompat() {
                override fun onInitializeAccessibilityNodeInfo(host: View, info: androidx.core.view.accessibility.AccessibilityNodeInfoCompat) {
                    super.onInitializeAccessibilityNodeInfo(host, info)
                    info.className = android.widget.Button::class.java.name
                    if (on) info.stateDescription = c.getString(R.string.rc_selected)
                }
            })
        }
    }

    /** Chips that wrap onto more lines. */
    fun flow(c: Context, views: List<View>, gap: Int = 8): View = FlowLayout(c, dp(c, gap)).apply { views.forEach { addView(it) } }

    /** A recipe's photo (or a coloured tile with a pot when it has none). */
    fun photo(c: Context, r: Recipe?, sizeDp: Int, radiusDp: Int = 14, bitmap: Bitmap? = null): View {
        val size = dp(c, sizeDp)
        val box = FrameLayout(c)
        box.layoutParams = LinearLayout.LayoutParams(size, size)
        box.background = PlentyUi.rounded(c, tint(c, r?.name.orEmpty()), radiusDp)
        box.clipToOutline = true
        val img = ImageView(c).apply {
            scaleType = ImageView.ScaleType.CENTER_CROP
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        box.addView(img, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        if (bitmap != null) img.setImageBitmap(bitmap)
        else {
            img.setImageResource(R.drawable.rc_ic_pot)
            img.scaleType = ImageView.ScaleType.CENTER_INSIDE
            img.setPadding(size / 4, size / 4, size / 4, size / 4)
            img.imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.mix(tint(c, r?.name.orEmpty()), 0xFF000000.toInt(), 0.45f))
            val name = r?.photo
            if (r != null && !name.isNullOrEmpty() && c is Activity) {
                ensureBackgroundThread {
                    val b = RecipeStore.get(c).thumb(name, sizeDp * 3)
                    if (b != null) c.runOnUiThread {
                        img.setPadding(0, 0, 0, 0)
                        img.imageTintList = null
                        img.scaleType = ImageView.ScaleType.CENTER_CROP
                        img.setImageBitmap(b)
                    }
                }
            }
        }
        return box
    }

    private val TINTS = intArrayOf(0xFFE8A08A.toInt(), 0xFFB9D3A4.toInt(), 0xFFE9CF9B.toInt(), 0xFFF0C08F.toInt(), 0xFFC9D4E3.toInt(), 0xFFD9B8C4.toInt())
    fun tint(c: Context, name: String): Int = TINTS[Math.floorMod(name.hashCode(), TINTS.size)]

    /** "25 min · Easy · Serves 4". */
    fun meta(c: Context, r: Recipe): String = listOfNotNull(
        Durations.short(r.minutes).ifEmpty { null },
        effortName(c, r.effortOrGuess),
        if (r.serves > 0) c.getString(R.string.rc_serves_n, r.serves) else r.yieldText.ifEmpty { null },
    ).joinToString(" · ")

    fun effortName(c: Context, e: Effort) = c.getString(when (e) {
        Effort.EASY -> R.string.rc_effort_easy
        Effort.MEDIUM -> R.string.rc_effort_medium
        Effort.PROJECT -> R.string.rc_effort_project
    })

    /** Whose it is and how it's shared, in words ("Sarah's", "Family", "This phone only"), or null when private. */
    fun whose(c: Context, r: Recipe): String? = when {
        !r.isMine -> c.getString(R.string.rc_whose, r.owner) + if (r.viewOnly) " · " + c.getString(R.string.rc_view_only) else ""
        r.place == Recipe.PLACE_DEVICE -> c.getString(R.string.rc_phone_only)
        r.place == Recipe.PLACE_FAMILY -> c.getString(R.string.rc_family)
        org.plentysoftware.share.Sharing.isShared(r.share) -> c.getString(R.string.rc_shared)
        else -> null
    }

    /** A recipe as a card in a list. */
    fun recipeCard(a: Activity, r: Recipe, extra: String? = null, onClick: () -> Unit): View = card(a) {
        addView(photo(a, r, 64))
        val words = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(a, 14), 0, 0, 0)
        }
        words.addView(PlentyUi.text(a, r.name, 1.05f, bold = true).apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.END })
        val m = meta(a, r)
        if (m.isNotEmpty()) words.addView(PlentyUi.text(a, m, 0.82f).apply { alpha = 0.75f })
        val who = whose(a, r)
        val line = listOfNotNull(extra, who).joinToString(" · ")
        if (line.isNotEmpty()) words.addView(PlentyUi.text(a, line, 0.8f, color = PlentyTheme.readableAccent(a.getProperPrimaryColor(), PlentyUi.cardColor(a), PlentyTheme.highContrast(a)), bold = true))
        addView(words, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        if (r.favourite) addView(ImageView(a).apply {
            setImageResource(org.fossify.commons.R.drawable.ic_heart_vector)
            imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(a, 20), dp(a, 20)))
        contentDescription = listOfNotNull(r.name, m, extra, who, if (r.favourite) a.getString(R.string.rc_favourite) else null).joinToString(". ")
        clickable(this) { onClick() }
    }
}

/** Lays children out in rows, wrapping to the next line when a row is full (chips). */
class FlowLayout(context: Context, private val gap: Int) : ViewGroup(context) {
    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val maxW = MeasureSpec.getSize(widthMeasureSpec) - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        for (i in 0 until childCount) {
            val ch = getChildAt(i)
            if (ch.visibility == GONE) continue
            measureChild(ch, MeasureSpec.makeMeasureSpec(maxW, MeasureSpec.AT_MOST), heightMeasureSpec)
            if (x > 0 && x + ch.measuredWidth > maxW) {
                x = 0
                y += rowH + gap
                rowH = 0
            }
            x += ch.measuredWidth + gap
            rowH = maxOf(rowH, ch.measuredHeight)
        }
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), y + rowH + paddingTop + paddingBottom)
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        val maxW = r - l - paddingLeft - paddingRight
        var x = 0
        var y = 0
        var rowH = 0
        val rtl = layoutDirection == LAYOUT_DIRECTION_RTL
        for (i in 0 until childCount) {
            val ch = getChildAt(i)
            if (ch.visibility == GONE) continue
            if (x > 0 && x + ch.measuredWidth > maxW) {
                x = 0
                y += rowH + gap
                rowH = 0
            }
            val left = if (rtl) r - l - paddingRight - x - ch.measuredWidth else paddingLeft + x
            ch.layout(left, paddingTop + y, left + ch.measuredWidth, paddingTop + y + ch.measuredHeight)
            x += ch.measuredWidth + gap
            rowH = maxOf(rowH, ch.measuredHeight)
        }
    }
}
