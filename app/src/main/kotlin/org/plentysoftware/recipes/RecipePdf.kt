package org.plentysoftware.recipes

import org.plentysoftware.ui.list
import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.pdf.PdfDocument
import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintDocumentInfo
import android.print.PrintManager
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import androidx.core.content.FileProvider
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import java.io.File
import java.io.FileOutputStream
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale

/**
 * Clean printable cards (A4, PDF): one recipe (photo, facts, ingredients beside the method, notes, nutrition), a
 * week's meal plan with its shopping list, or a whole book. Made on the phone; then printed (Android's printing,
 * which also saves a PDF) or shared. The file is kept in the app's cache, and only the file picked is shared.
 */
object RecipePdf {
    private const val W = 595 // A4 in points
    private const val H = 842
    private const val M = 40f
    private val INK = 0xFF1E2419.toInt()
    private val SOFT = 0xFF5E6658.toInt()
    private val ACCENT = 0xFF2E4A2A.toInt()
    private val RULE = 0xFFD9DCD2.toInt()

    /** Writes pages, starting a new one whenever the next block won't fit. */
    private class Writer(val doc: PdfDocument, val footer: String) {
        var page: PdfDocument.Page? = null
        var canvas: Canvas? = null
        var y = M
        var n = 0
        var columnLeft = M
        var columnWidth = W - 2 * M

        fun newPage() {
            finishPage()
            n++
            page = doc.startPage(PdfDocument.PageInfo.Builder(W, H, n).create())
            canvas = page!!.canvas
            y = M
        }

        fun finishPage() {
            val p = page ?: return
            val c = p.canvas
            val f = paint(8f, SOFT)
            c.drawText(footer, M, H - 22f, f)
            val num = n.toString()
            c.drawText(num, W - M - f.measureText(num), H - 22f, f)
            doc.finishPage(p)
            page = null
        }

        fun room(h: Float) {
            if (page == null || y + h > H - 48f) newPage()
        }

        fun text(t: String, size: Float, color: Int = INK, bold: Boolean = false, after: Float = 4f, width: Float = columnWidth, left: Float = columnLeft) {
            if (t.isBlank()) return
            val layout = layout(t, size, color, bold, width)
            // long text breaks across pages line by line
            var line = 0
            while (line < layout.lineCount) {
                room(layout.getLineBottom(line) - layout.getLineTop(line).toFloat())
                val c = canvas!!
                val top = layout.getLineTop(line)
                var last = line
                while (last + 1 < layout.lineCount && y + (layout.getLineBottom(last + 1) - top) <= H - 48f) last++
                c.save()
                c.translate(left, y - top)
                c.clipRect(0f, top.toFloat(), width, layout.getLineBottom(last).toFloat())
                layout.draw(c)
                c.restore()
                y += layout.getLineBottom(last) - top
                line = last + 1
                if (line < layout.lineCount) newPage()
            }
            y += after
        }

        fun rule() {
            room(10f)
            canvas!!.drawLine(columnLeft, y + 4, columnLeft + columnWidth, y + 4, Paint().apply { color = RULE; strokeWidth = 1f })
            y += 12f
        }
    }

    private fun paint(size: Float, color: Int, bold: Boolean = false) = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        textSize = size
        this.color = color
        typeface = if (bold) Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD) else Typeface.SANS_SERIF
    }

    private fun layout(t: String, size: Float, color: Int, bold: Boolean, width: Float): StaticLayout =
        StaticLayout.Builder.obtain(t, 0, t.length, paint(size, color, bold), width.toInt().coerceAtLeast(10))
            .setAlignment(Layout.Alignment.ALIGN_NORMAL).setLineSpacing(1.5f, 1f).setIncludePad(false).build()

    private fun footer(c: Context) = c.getString(R.string.rc_pdf_footer, SimpleDateFormat("d MMMM yyyy", Locale.getDefault()).format(Date()))

    // ------------------------------------------------------------------------------------------------ one recipe

    private fun drawRecipe(c: Context, w: Writer, r: Recipe, serves: Int) {
        w.newPage()
        val store = RecipeStore.get(c)
        val factor = if (r.serves > 0 && serves > 0) serves.toDouble() / r.serves else 1.0
        // the photo across the top, when there is one
        store.photoFile(r.photo)?.let { f ->
            val b = try {
                BitmapFactory.decodeFile(f.path, BitmapFactory.Options().apply { inSampleSize = 2 })
            } catch (_: Exception) {
                null
            }
            if (b != null) {
                val box = RectF(M, w.y, W - M, w.y + 190f)
                drawCropped(w.canvas!!, b, box)
                w.y += 204f
            }
        }
        w.text(r.name, 22f, INK, bold = true, after = 4f)
        val facts = listOfNotNull(
            Durations.short(r.minutes).ifEmpty { null },
            Bits.effortName(c, r.effortOrGuess),
            if (serves > 0) c.getString(R.string.rc_serves_n, serves) else r.yieldText.ifEmpty { null },
            r.sourceName.ifEmpty { null },
        ).joinToString("  ·  ")
        w.text(facts, 10f, SOFT, after = 6f)
        if (r.description.isNotBlank()) w.text(r.description, 10.5f, INK, after = 8f)
        w.rule()

        // ingredients on the left, the method on the right (each runs on to the next page if it must)
        val gap = 22f
        val leftW = (W - 2 * M - gap) * 0.38f
        val rightW = W - 2 * M - gap - leftW
        val startPage = w.n
        val startY = w.y
        w.columnLeft = M
        w.columnWidth = leftW
        w.text(c.getString(R.string.rc_ingredients).uppercase(Locale.getDefault()), 9f, ACCENT, bold = true, after = 6f)
        for (i in r.ingredients) {
            if (i.heading) w.text(i.text, 10f, ACCENT, bold = true, after = 3f)
            else w.text("•  " + Amounts.show(c, IngredientParser.scale(i.text, factor)), 10f, INK, after = 3f)
        }
        val leftEndPage = w.n
        val leftEndY = w.y
        // the method starts beside the ingredients, on the page they started on
        if (w.n != startPage) {
            // the ingredients ran over: the method goes after them, full width
            w.columnLeft = M
            w.columnWidth = W - 2 * M
            w.y += 8f
        } else {
            w.y = startY
            w.columnLeft = M + leftW + gap
            w.columnWidth = rightW
        }
        w.text(c.getString(R.string.rc_method).uppercase(Locale.getDefault()), 9f, ACCENT, bold = true, after = 6f)
        r.steps.forEachIndexed { i, s -> w.text("${i + 1}.  $s", 10.5f, INK, after = 7f) }
        if (w.n == leftEndPage) w.y = maxOf(w.y, leftEndY)
        w.columnLeft = M
        w.columnWidth = W - 2 * M
        if (r.notes.isNotBlank()) {
            w.y += 6f
            w.text(c.getString(R.string.rc_notes).uppercase(Locale.getDefault()), 9f, ACCENT, bold = true, after = 4f)
            w.text(r.notes, 10f, INK, after = 6f)
        }
        if (r.nutrition.isNotEmpty()) {
            w.y += 6f
            w.text(c.getString(R.string.rc_nutrition_per_serve).uppercase(Locale.getDefault()), 9f, ACCENT, bold = true, after = 4f)
            w.text(Nutrition.KEYS.mapNotNull { k -> r.nutrition[k]?.let { NutritionNames.name(c, k) + " " + it } }.joinToString("   ·   "), 10f, INK, after = 6f)
        }
        if (r.sourceUrl.isNotBlank()) w.text(r.sourceUrl, 8.5f, SOFT, after = 2f)
    }

    private fun drawCropped(canvas: Canvas, b: Bitmap, box: RectF) {
        val scale = maxOf(box.width() / b.width, box.height() / b.height)
        val sw = box.width() / scale
        val sh = box.height() / scale
        val sx = (b.width - sw) / 2
        val sy = (b.height - sh) / 2
        canvas.drawBitmap(b, android.graphics.Rect(sx.toInt(), sy.toInt(), (sx + sw).toInt(), (sy + sh).toInt()), box, Paint(Paint.FILTER_BITMAP_FLAG))
    }

    // ------------------------------------------------------------------------------------------------ the week

    private fun drawWeek(c: Context, w: Writer, weekStart: Calendar) {
        w.newPage()
        val store = RecipeStore.get(c)
        val plan = store.plan()
        val end = (weekStart.clone() as Calendar).apply { add(Calendar.DAY_OF_YEAR, 6) }
        val df = SimpleDateFormat("d MMM", Locale.getDefault())
        w.text(c.getString(R.string.rc_pdf_week_title, df.format(weekStart.time), df.format(end.time)), 22f, INK, bold = true, after = 10f)
        val day = weekStart.clone() as Calendar
        val used = ArrayList<Recipe>()
        repeat(7) {
            val key = RecipesActivity.DAY.format(day.time)
            val entries = plan.filter { it.day == key }.sortedBy { PlanEntry.SLOTS.indexOf(it.slot) }
            val name = SimpleDateFormat("EEEE d MMMM", Locale.getDefault()).format(day.time)
            w.room(30f)
            w.text(name, 12f, ACCENT, bold = true, after = 3f)
            if (entries.isEmpty()) w.text("–", 10.5f, SOFT, after = 6f)
            for (e in entries) {
                val r = if (e.recipeId.isNotEmpty()) store.get(e.recipeId) else null
                if (r != null) used.add(r)
                w.text(PlanDialogs.slotName(c, e.slot) + ":  " + (r?.name ?: e.text.ifEmpty { c.getString(R.string.rc_untitled) }), 10.5f, INK, after = 3f)
            }
            w.y += 5f
            day.add(Calendar.DAY_OF_YEAR, 1)
        }
        val lines = ShoppingList.lines(used)
        if (lines.isNotEmpty()) {
            w.rule()
            w.text(c.getString(R.string.rc_week_list_title).uppercase(Locale.getDefault()), 9f, ACCENT, bold = true, after = 6f)
            lines.forEach { w.text("☐  " + Amounts.show(c, it), 10.5f, INK, after = 3f) }
        }
    }

    // ------------------------------------------------------------------------------------------------ making it

    private fun make(a: Activity, name: String, draw: (Context, Writer) -> Unit) {
        a.toast(R.string.rc_pdf_making)
        ensureBackgroundThread {
            val file = try {
                val dir = File(a.cacheDir, "pdf").apply { mkdirs() }
                dir.listFiles()?.forEach { it.delete() } // only the newest is kept
                val safe = name.replace(Regex("[^\\p{L}\\p{N} _.-]"), "").trim().take(60).ifEmpty { "Recipe" }
                val f = File(dir, "$safe.pdf")
                val doc = PdfDocument()
                val w = Writer(doc, footer(a))
                try {
                    draw(a, w)
                    w.finishPage()
                    FileOutputStream(f).use { doc.writeTo(it) }
                } finally {
                    doc.close()
                }
                f
            } catch (_: Exception) {
                null
            }
            a.runOnUiThread {
                if (a.isDestroyed) return@runOnUiThread
                if (file == null) a.toast(R.string.rc_pdf_failed) else done(a, file)
            }
        }
    }

    /** Print it (Android's printing can also save it as a PDF) or share it. */
    private fun done(a: Activity, f: File) {
        org.plentysoftware.ui.PlentyDialogs.list(a, f.nameWithoutExtension, null, listOf(
            org.plentysoftware.ui.PlentyListItem(a.getString(R.string.rc_pdf_print), icon = R.drawable.rc_ic_pdf) { print(a, f) },
            org.plentysoftware.ui.PlentyListItem(a.getString(R.string.rc_pdf_share), icon = org.fossify.commons.R.drawable.ic_share_vector) { share(a, f) },
        ))
    }

    private fun share(a: Activity, f: File) {
        try {
            val uri = FileProvider.getUriForFile(a, a.packageName + ".provider", f)
            a.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("application/pdf").putExtra(Intent.EXTRA_STREAM, uri)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION), f.nameWithoutExtension))
        } catch (_: Exception) {
            a.toast(org.fossify.commons.R.string.no_app_found)
        }
    }

    private fun print(a: Activity, f: File) {
        val pm = a.getSystemService(PrintManager::class.java) ?: return share(a, f)
        pm.print(f.nameWithoutExtension, object : PrintDocumentAdapter() {
            override fun onLayout(old: PrintAttributes?, new: PrintAttributes?, cancel: CancellationSignal?, cb: LayoutResultCallback, extras: Bundle?) {
                if (cancel?.isCanceled == true) return cb.onLayoutCancelled()
                cb.onLayoutFinished(PrintDocumentInfo.Builder(f.name).setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT).build(), true)
            }

            override fun onWrite(pages: Array<out PageRange>?, out: ParcelFileDescriptor, cancel: CancellationSignal?, cb: WriteResultCallback) {
                try {
                    f.inputStream().use { input -> FileOutputStream(out.fileDescriptor).use { input.copyTo(it) } }
                    cb.onWriteFinished(arrayOf(PageRange.ALL_PAGES))
                } catch (e: Exception) {
                    cb.onWriteFailed(e.message)
                }
            }
        }, PrintAttributes.Builder().setMediaSize(PrintAttributes.MediaSize.ISO_A4).build())
    }

    fun recipe(a: Activity, r: Recipe, serves: Int) = make(a, r.name) { c, w -> drawRecipe(c, w, r, serves) }

    fun week(a: Activity, weekStart: Calendar) = make(a, a.getString(R.string.rc_pdf_week_file, RecipesActivity.DAY.format(weekStart.time))) { c, w -> drawWeek(c, w, weekStart) }

    fun book(a: Activity, name: String, recipes: List<Recipe>) {
        if (recipes.isEmpty()) {
            a.toast(R.string.rc_pdf_book_empty)
            return
        }
        make(a, name) { c, w ->
            // a title page, then each recipe on its own page(s)
            w.newPage()
            w.y = H / 3f
            w.text(name, 30f, INK, bold = true, after = 10f)
            w.text(c.resources.getQuantityString(R.plurals.rc_recipes_n, recipes.size, recipes.size), 12f, SOFT, after = 18f)
            recipes.sortedBy { it.name.lowercase() }.forEach { w.text(it.name, 11f, INK, after = 3f) }
            recipes.sortedBy { it.name.lowercase() }.forEach { drawRecipe(c, w, it, it.serves) }
        }
    }
}
