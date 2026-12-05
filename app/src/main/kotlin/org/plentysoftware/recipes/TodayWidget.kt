package org.plentysoftware.recipes

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.view.View
import android.widget.RemoteViews
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * The home screen widget: today's meals from the plan. Tap a meal to open its recipe (Start cooking is right
 * there), or the heading to open the plan. It shows names only, so it never puts more on the home screen than the
 * plan's own names.
 */
class TodayWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        ids.forEach { manager.updateAppWidget(it, views(context)) }
    }

    companion object {
        private val LINES = intArrayOf(R.id.rc_widget_line1, R.id.rc_widget_line2, R.id.rc_widget_line3, R.id.rc_widget_line4)

        /** Redraws every Today widget (the plan changed, a recipe was renamed, a new day). */
        fun update(context: Context) {
            val m = AppWidgetManager.getInstance(context) ?: return
            val ids = m.getAppWidgetIds(ComponentName(context, TodayWidget::class.java))
            if (ids.isEmpty()) return
            val v = views(context)
            ids.forEach { m.updateAppWidget(it, v) }
        }

        private fun views(c: Context): RemoteViews {
            val v = RemoteViews(c.packageName, R.layout.rc_widget_today)
            val store = RecipeStore.get(c)
            val today = RecipesActivity.DAY.format(Date())
            val meals = store.plan().filter { it.day == today }.sortedBy { PlanEntry.SLOTS.indexOf(it.slot) }.take(LINES.size)
            v.setTextViewText(R.id.rc_widget_title, c.getString(R.string.rc_widget_today_x, SimpleDateFormat("EEE d MMM", Locale.getDefault()).format(Date())))
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            val plan = Intent(c, RecipesActivity::class.java).putExtra(RecipesActivity.EXTRA_TAB, RecipesActivity.PLAN).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            v.setOnClickPendingIntent(R.id.rc_widget_title, PendingIntent.getActivity(c, 0, plan, flags))
            v.setViewVisibility(R.id.rc_widget_empty, if (meals.isEmpty()) View.VISIBLE else View.GONE)
            v.setOnClickPendingIntent(R.id.rc_widget_empty, PendingIntent.getActivity(c, 0, plan, flags))
            LINES.forEachIndexed { i, id ->
                val e = meals.getOrNull(i)
                if (e == null) {
                    v.setViewVisibility(id, View.GONE)
                    return@forEachIndexed
                }
                val r = if (e.recipeId.isNotEmpty()) store.get(e.recipeId) else null
                val name = r?.name ?: e.text.ifEmpty { c.getString(R.string.rc_untitled) }
                v.setViewVisibility(id, View.VISIBLE)
                v.setTextViewText(id, PlanDialogs.slotName(c, e.slot) + "  ·  " + name)
                val open = if (r != null) Intent(c, RecipeActivity::class.java).putExtra(RecipeActivity.EXTRA_ID, r.id).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    else plan
                v.setOnClickPendingIntent(id, PendingIntent.getActivity(c, 10 + i, open, flags))
            }
            return v
        }
    }
}
