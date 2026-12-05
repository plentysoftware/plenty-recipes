package org.plentysoftware.recipes

import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.SpannableString
import android.text.Spanned
import android.text.style.BackgroundColorSpan
import android.text.style.StyleSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import kotlin.math.max

/**
 * Cooking, a step at a time, big and easy to read from across the kitchen. Any time in a step gets a Start timer
 * button; running timers sit at the top of the screen with their countdowns, and ring like an alarm when done.
 */
class CookActivity : RecipesBaseActivity() {
    private var recipe: Recipe? = null
    private var step = 0
    private var serves = 0
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var timersBox: LinearLayout
    private val tick = object : Runnable {
        override fun run() {
            drawTimers()
            handler.postDelayed(this, 500)
        }
    }
    private val timersChanged = { runOnUiThread { drawTimers() } }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        step = savedInstanceState?.getInt("step") ?: 0
        serves = intent.getIntExtra(EXTRA_SERVES, 0)
        CookTimers.onChange(timersChanged)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putInt("step", step)
    }

    override fun onDestroy() {
        CookTimers.removeListener(timersChanged)
        super.onDestroy()
    }

    override fun onResume() {
        super.onResume()
        val r = RecipeStore.get(this).get(intent.getStringExtra(EXTRA_ID).orEmpty())
        recipe = r
        if (TimerPrefs(this).keepScreenOn) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        val bar = PlentyTheme.shownBarColor(this)
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(getProperBackgroundColor())
        if (serves == 0) serves = r?.serves ?: 0
        draw()
        handler.post(tick)
    }

    override fun onPause() {
        handler.removeCallbacks(tick)
        super.onPause()
    }

    private fun draw() {
        val r = recipe
        val bar = PlentyTheme.shownBarColor(this)
        val on = PlentyTheme.onColor(bar)
        val page = getProperBackgroundColor()
        val ink = getProperTextColor()
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(page) }

        val head = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = PlentyUi.rounded(context, bar, 28, top = false)
            val p = Bits.dp(context, 16)
            setPadding(p, p, p, p)
        }
        ViewCompat.setOnApplyWindowInsetsListener(head) { v, insets ->
            v.setPadding(v.paddingLeft, Bits.dp(v.context, 16) + insets.getInsets(WindowInsetsCompat.Type.statusBars()).top, v.paddingRight, v.paddingBottom)
            insets
        }
        val titleRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        titleRow.addView(PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_cross_vector, getString(R.string.rc_leave_cooking), on) { finish() })
        titleRow.addView(LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            addView(PlentyUi.text(context, r?.name ?: getString(R.string.rc_timers), 1.1f, color = on, bold = true))
            if (TimerPrefs(context).keepScreenOn) addView(PlentyUi.text(context, getString(R.string.rc_screen_stays_on), 0.78f, color = on).apply { alpha = 0.8f })
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        titleRow.addView(PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.rc_timer_settings), on) {
            org.plentysoftware.settings.PlentySettingsScreen.open(this, RecipesSettingsActivity::class.java, RecipesSettingsActivity.TIMERS)
        })
        head.addView(titleRow)
        timersBox = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        head.addView(timersBox)
        root.addView(head)

        val scroll = ScrollView(this)
        val body = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val p = Bits.dp(context, 20)
            setPadding(p, Bits.dp(context, 16), p, Bits.dp(context, 16))
        }
        // a step reads best as a column, not a line across a tablet
        scroll.addView(Wide.centred(body, 840))
        root.addView(scroll, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))

        if (r == null || r.steps.isEmpty()) {
            body.addView(PlentyUi.text(this, getString(R.string.rc_no_steps), 1f).apply { alpha = 0.7f })
            body.addView(Bits.button(this, getString(R.string.rc_extra_timer), false) { askTimer(null) }.apply { (layoutParams as? LinearLayout.LayoutParams)?.topMargin = Bits.dp(context, 16) })
            setContentView(root)
            drawTimers()
            return
        }
        step = step.coerceIn(0, r.steps.size - 1)
        val text = Amounts.step(this, r.steps[step])
        // progress along the top
        body.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            for (i in r.steps.indices) addView(View(context).apply {
                background = PlentyUi.rounded(context, if (i <= step) bar else PlentyTheme.mix(ink, page, 0.8f), 3)
            }, LinearLayout.LayoutParams(0, Bits.dp(context, 5), 1f).apply { marginEnd = Bits.dp(context, 4) })
        })
        body.addView(PlentyUi.text(this, getString(R.string.rc_step_x_of_y, step + 1, r.steps.size).uppercase(), 0.78f, bold = true).apply {
            alpha = 0.75f
            setPadding(0, Bits.dp(context, 14), 0, 0)
            ViewCompat.setAccessibilityHeading(this, true)
        })
        val times = Durations.find(text)
        val span = SpannableString(text)
        val soft = PlentyTheme.mix(page, PlentyTheme.buttonColor(this), 0.22f)
        times.forEach {
            span.setSpan(BackgroundColorSpan(soft), it.range.first, it.range.last + 1, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            span.setSpan(StyleSpan(android.graphics.Typeface.BOLD), it.range.first, it.range.last + 1, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
        body.addView(PlentyUi.text(this, span, 1.45f).apply { setLineSpacing(0f, 1.25f); setPadding(0, Bits.dp(context, 8), 0, 0) })
        times.forEachIndexed { n, t ->
            body.addView(Bits.button(this, getString(R.string.rc_start_timer_x, t.words), n == 0, R.drawable.rc_ic_timer) {
                startTimer(t.seconds, r.name + " · " + getString(R.string.rc_step_n, step + 1), r.id, step)
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@CookActivity, if (n == 0) 18 else 8) })
        }
        body.addView(LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            addView(Bits.button(context, getString(if (times.isEmpty()) R.string.rc_set_timer else R.string.rc_change_time), false) { askTimer(times.firstOrNull()?.seconds) },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            addView(Bits.button(context, getString(R.string.rc_extra_timer), false) { askTimer(null) }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@CookActivity, 8) })

        // the ingredients this step uses
        val factor = if (r.serves > 0 && serves > 0) serves.toDouble() / r.serves else 1.0
        val lower = text.lowercase()
        val used = r.ingredients.filter { !it.heading && it.parsed.item.isNotEmpty() && IngredientParser.keyWords(it.parsed.item).any { w -> w.length > 2 && lower.contains(w.removeSuffix("es").removeSuffix("s")) } }
        if (used.isNotEmpty()) body.addView(Bits.card(this, vertical = true) {
            addView(PlentyUi.text(context, getString(R.string.rc_for_this_step), 0.8f, bold = true).apply { alpha = 0.75f })
            used.forEach { addView(PlentyUi.text(context, "• " + Amounts.show(context, IngredientParser.scale(it.text, factor)), 1f).apply { setPadding(0, Bits.dp(context, 4), 0, 0) }) }
        }.apply { (layoutParams as LinearLayout.LayoutParams).topMargin = Bits.dp(this@CookActivity, 18) })

        val nav = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            val p = Bits.dp(context, 16)
            setPadding(p, Bits.dp(context, 10), p, Bits.dp(context, 14))
            addView(Bits.button(context, getString(R.string.rc_back), false) {
                if (step > 0) { step--; draw() }
            }.apply { isEnabled = step > 0; alpha = if (step > 0) 1f else 0.45f }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = Bits.dp(context, 8) })
            val last = step == r.steps.size - 1
            addView(Bits.button(context, getString(if (last) R.string.rc_done_cooking else R.string.rc_next_step), true) {
                if (last) {
                    // done: it goes in the cooking history (once a day; Settings > Cooking history to take it out)
                    val rr = recipe
                    if (rr != null) org.fossify.commons.helpers.ensureBackgroundThread {
                        if (CookingHistory.add(applicationContext, rr, serves)) runOnUiThread { applicationContext.toast(R.string.rc_cooked_added) }
                    }
                    finish()
                } else { step++; draw() }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.4f))
        }
        ViewCompat.setOnApplyWindowInsetsListener(nav) { v, insets ->
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, Bits.dp(v.context, 14) + insets.getInsets(WindowInsetsCompat.Type.navigationBars()).bottom)
            insets
        }
        root.addView(Wide.centred(nav, 840))
        setContentView(root)
        drawTimers()
    }

    /** The running timers, at the top: what each is for, its countdown, pause and stop (or Time's up). */
    private fun drawTimers() {
        if (!::timersBox.isInitialized) return
        val bar = PlentyTheme.shownBarColor(this)
        val on = PlentyTheme.onColor(bar)
        val accent = PlentyTheme.buttonColor(this)
        val list = CookTimers.all(this)
        // update the numbers in place when nothing else changed (no flicker, no lost focus for TalkBack)
        if (timersBox.tag == list.map { it.id to it.running to it.rang }.toString()) {
            list.forEachIndexed { i, t ->
                (timersBox.getChildAt(i)?.findViewWithTag<android.widget.TextView>("left"))?.text = Durations.clock(CookTimers.leftNow(this@CookActivity, t))
            }
            return
        }
        timersBox.tag = list.map { it.id to it.running to it.rang }.toString()
        timersBox.removeAllViews()
        for (t in list) {
            val done = t.rang || (CookTimers.leftNow(this@CookActivity, t) == 0L && !t.running)
            val bg = if (done) accent else PlentyTheme.mix(bar, on, 0.14f)
            val fg = PlentyTheme.onColor(bg)
            timersBox.addView(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                background = PlentyUi.rounded(context, bg, 16)
                setPadding(Bits.dp(context, 12), Bits.dp(context, 8), Bits.dp(context, 6), Bits.dp(context, 8))
                addView(LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    addView(PlentyUi.text(context, t.label.substringAfter(" · ", t.label).ifEmpty { getString(R.string.rc_timer) }, 0.8f, color = fg, bold = true))
                    addView(PlentyUi.text(context, if (done) getString(R.string.rc_times_up) else Durations.clock(CookTimers.leftNow(this@CookActivity, t)), 1.5f, color = fg, bold = true).apply {
                        tag = if (done) null else "left"
                        typeface = android.graphics.Typeface.create(typeface, android.graphics.Typeface.BOLD)
                        fontFeatureSettings = "tnum"
                    })
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                if (done) {
                    addView(Bits.chip(context, getString(R.string.rc_add_minute), false) {
                        if (Ringing.now == t.id) Ringing.addMinute(this@CookActivity) else { CookTimers.resume(this@CookActivity, t.id); CookTimers.addMinute(this@CookActivity, t.id) }
                    })
                    addView(Bits.chip(context, getString(R.string.rc_stop), true) {
                        if (Ringing.now == t.id) Ringing.stop(this@CookActivity) else CookTimers.remove(this@CookActivity, t.id)
                    }.apply { (layoutParams as? ViewGroup.MarginLayoutParams)?.marginStart = Bits.dp(context, 6) })
                } else {
                    addView(PlentyUi.iconButton(context, if (t.running) org.fossify.commons.R.drawable.ic_pause_vector else org.fossify.commons.R.drawable.ic_play_vector,
                        getString(if (t.running) R.string.rc_pause else R.string.rc_resume), fg) {
                        if (t.running) CookTimers.pause(this@CookActivity, t.id) else CookTimers.resume(this@CookActivity, t.id)
                    })
                    addView(PlentyUi.iconButton(context, org.fossify.commons.R.drawable.ic_stop_vector, getString(R.string.rc_stop_timer), fg) {
                        CookTimers.remove(this@CookActivity, t.id)
                    })
                }
                contentDescription = t.label + ", " + if (done) getString(R.string.rc_times_up) else Durations.clock(CookTimers.leftNow(this@CookActivity, t))
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Bits.dp(this@CookActivity, 8) })
        }
    }

    /** A timer for any time: minutes (and seconds) typed in. */
    private fun askTimer(seconds: Int?) {
        val r = recipe
        val field = Bits.field(this, getString(R.string.rc_minutes)).apply {
            inputType = android.text.InputType.TYPE_CLASS_NUMBER or android.text.InputType.TYPE_NUMBER_FLAG_DECIMAL
            if (seconds != null) setText(IngredientParser.format(seconds / 60.0))
        }
        val box = android.widget.FrameLayout(this).apply {
            val p = Bits.dp(context, 20)
            setPadding(p, Bits.dp(context, 8), p, 0)
            addView(field)
        }
        androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.rc_how_long)
            .setView(box)
            .setPositiveButton(R.string.rc_start) { _, _ ->
                val mins = field.text.toString().replace(',', '.').toDoubleOrNull() ?: return@setPositiveButton
                val secs = max(1, (mins * 60).toInt())
                val label = if (r != null && r.steps.isNotEmpty()) r.name + " · " + getString(R.string.rc_step_n, step + 1) else getString(R.string.rc_timer)
                startTimer(secs, label, r?.id.orEmpty(), step) {
                    toast(getString(R.string.rc_timer_started, Durations.short(max(1, secs / 60))))
                }
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    companion object {
        const val EXTRA_ID = "recipe_id"
        const val EXTRA_SERVES = "serves"
    }
}
