package org.plentysoftware.recipes

import android.content.Context
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import org.plentysoftware.ui.PlentyUi

/**
 * Wide screens: tablets, foldables opened out, and phones turned sideways. Nothing here changes a phone held upright:
 * there the grid has one column and the centred box is as wide as the screen.
 */
object Wide {
    /** How wide the screen is now, in dp (it changes when the phone turns or a foldable opens). */
    fun widthDp(c: Context) = c.resources.configuration.screenWidthDp

    /** Room for a recipe's ingredients and its method side by side. */
    fun twoPanes(c: Context) = widthDp(c) >= 720

    /** How many tiles across a list (recipe cards, days, books): one on a phone, two or three on a tablet. */
    fun columns(c: Context, tileDp: Int = 340, most: Int = 3): Int = ((widthDp(c) - 24) / tileDp).coerceIn(1, most)

    /** Marks [v] as a tile: one column of the grid on a wide screen. Everything else takes the whole width. */
    fun <T : View> tile(v: T): T = v.apply { setTag(R.id.rc_tile, true) }

    fun isTile(v: View) = v.getTag(R.id.rc_tile) == true

    /** [child] no wider than [maxDp], in the middle of the screen (a line of text across a tablet is hard to read). */
    fun centred(child: View, maxDp: Int): View = Centred(child.context, maxDp).apply {
        addView(child, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    }

    /** Lays its one child out no wider than [maxDp], centred. */
    private class Centred(c: Context, private val maxDp: Int) : FrameLayout(c) {
        override fun onMeasure(widthSpec: Int, heightSpec: Int) {
            val width = MeasureSpec.getSize(widthSpec)
            val max = PlentyUi.dp(context, maxDp)
            val mode = MeasureSpec.getMode(widthSpec)
            if (mode == MeasureSpec.UNSPECIFIED || width <= max || childCount == 0) {
                super.onMeasure(widthSpec, heightSpec)
                return
            }
            val child = getChildAt(0)
            child.measure(MeasureSpec.makeMeasureSpec(max, MeasureSpec.EXACTLY), getChildMeasureSpec(heightSpec, 0, child.layoutParams.height))
            val h = when (MeasureSpec.getMode(heightSpec)) {
                MeasureSpec.EXACTLY -> MeasureSpec.getSize(heightSpec)
                MeasureSpec.AT_MOST -> minOf(child.measuredHeight, MeasureSpec.getSize(heightSpec))
                else -> child.measuredHeight
            }
            setMeasuredDimension(width, maxOf(h, suggestedMinimumHeight))
        }

        override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
            if (childCount == 0) return
            val child = getChildAt(0)
            val x = ((right - left) - child.measuredWidth) / 2
            child.layout(x, 0, x + child.measuredWidth, child.measuredHeight)
        }
    }
}
