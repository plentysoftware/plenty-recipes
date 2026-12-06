package org.plentysoftware.recipes

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.net.Uri
import android.os.ParcelFileDescriptor
import com.googlecode.tesseract.android.TessBaseAPI
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

/** Gets a recipe from a web page: the page's schema.org recipe, and its photo. Only the link given is fetched. */
object LinkReader {
    class NoRecipe(message: String) : IOException(message)

    private const val MAX_PAGE = 6 * 1024 * 1024
    private const val MAX_IMAGE = 12 * 1024 * 1024

    /** The first web address in some text ("Check this out https://..."), or null. */
    fun findUrl(text: String?): String? = text?.let { Regex("https?://[^\\s<>\"']+").find(it)?.value?.trimEnd('.', ',', ')') }

    /** Whether a web address is out on the internet (not this phone, or a device on your home network). */
    fun isPublic(url: String): Boolean = try {
        val host = URL(url).host.trim('[', ']')
        host.isNotEmpty() && !host.equals("localhost", true) && java.net.InetAddress.getAllByName(host).none { a ->
            a.isLoopbackAddress || a.isSiteLocalAddress || a.isLinkLocalAddress || a.isAnyLocalAddress || a.isMulticastAddress ||
                (a is java.net.Inet6Address && (a.address[0].toInt() and 0xfe) == 0xfc) || // fc00::/7, the home network's own
                (a is java.net.Inet4Address && a.address[0].toInt() and 0xff == 100 && (a.address[1].toInt() and 0xc0) == 64) // 100.64/10
        }
    } catch (_: Exception) {
        false
    }

    /**
     * Fetches [url], following up to five redirects. [publicOnly]: never on to this phone or the home network (a
     * photo a web page names can't reach into your network; a link you give yourself can, for a home Mealie).
     */
    fun fetch(url: String, max: Int, accept: String, publicOnly: Boolean = false): Pair<ByteArray, String> {
        var address = url
        // a page out on the internet can't send the phone on to your home network (a redirect to your router)
        val stayPublic = publicOnly || isPublic(url)
        repeat(6) {
            if (stayPublic && !isPublic(address)) throw IOException("That address is on your own network.")
            // plain http only on your own network (a home Mealie): out on the internet the page is fetched over https
            if (address.startsWith("http://", true) && !org.plentysoftware.PlentyNet.safeToConnect(address)) address = "https://" + address.substring(7)
            val c = URL(address).openConnection() as HttpURLConnection
            try {
                c.instanceFollowRedirects = false
                c.connectTimeout = 15_000
                c.readTimeout = 20_000
                // a plain phone browser: some sites send nothing (or a "use our app" page) to unknown clients
                c.setRequestProperty("User-Agent", "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Mobile Safari/537.36")
                c.setRequestProperty("Accept", accept)
                c.setRequestProperty("Accept-Language", "en-AU,en;q=0.9")
                val code = c.responseCode
                if (code in 300..399) {
                    val next = c.getHeaderField("Location") ?: throw IOException("The site sent a redirect without an address.")
                    address = URL(URL(address), next).toString()
                    if (!address.startsWith("https://") && !address.startsWith("http://")) throw IOException("Only web links can be opened.")
                    return@repeat
                }
                if (code !in 200..299) throw IOException("The site answered $code.")
                val bytes = c.inputStream.use { input ->
                    val out = java.io.ByteArrayOutputStream()
                    val buf = ByteArray(16 * 1024)
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        if (out.size() > max) throw IOException("That page is too big to read.")
                    }
                    out.toByteArray()
                }
                return bytes to address
            } finally {
                c.disconnect()
            }
        }
        throw IOException("Too many redirects.")
    }

    /** The recipe at [url], with its photo saved. Throws [NoRecipe] when the page has no recipe in it. */
    fun read(context: Context, url: String): Recipe {
        if (!url.startsWith("https://") && !url.startsWith("http://")) throw IOException(context.getString(R.string.rc_link_not_web))
        val (bytes, finalUrl) = fetch(url, MAX_PAGE, "text/html,application/xhtml+xml")
        val html = String(bytes, Charsets.UTF_8)
        val found = SchemaRecipe.fromHtml(html, finalUrl).firstOrNull()
            ?: throw NoRecipe(context.getString(R.string.rc_link_no_recipe))
        val imageUrl = found.photo.removePrefix(SchemaRecipe.REMOTE).ifEmpty { SchemaRecipe.ogImage(html)?.let { SchemaRecipe.resolve(finalUrl, it) } ?: "" }
        // a page out on the internet can't point the photo at something on your home network
        val photo = if (imageUrl.startsWith("http")) photo(context, imageUrl, publicOnly = isPublic(finalUrl)) else null
        return found.copy(photo = photo.orEmpty(), sourceUrl = finalUrl)
    }

    /** Downloads a picture into the photos folder: its file name, or null. */
    fun photo(context: Context, url: String, publicOnly: Boolean = true): String? = try {
        val (b, _) = fetch(url, MAX_IMAGE, "image/*", publicOnly)
        RecipeStore.get(context).savePhoto(b)
    } catch (_: Exception) {
        null
    }
}

/**
 * Reads the words in photos of recipe pages and in PDF cookbooks, on the phone, with Tesseract (nothing is sent
 * anywhere). The English language data ships inside the app.
 */
object PageReader {
    private fun dataDir(context: Context): File {
        val base = File(context.filesDir, "tesseract")
        val td = File(base, "tessdata").apply { mkdirs() }
        val f = File(td, "eng.traineddata")
        if (!f.exists() || f.length() < 1000) {
            context.assets.open("tessdata/eng.traineddata").use { input -> File(td, "eng.tmp").outputStream().use { input.copyTo(it) } }
            File(td, "eng.tmp").renameTo(f)
        }
        return base
    }

    /** Text from one page picture. [progress] gets 0..100. */
    fun read(context: Context, bitmap: Bitmap, progress: ((Int) -> Unit)? = null): String {
        val tess = TessBaseAPI { p -> progress?.invoke(p.percent) }
        try {
            if (!tess.init(dataDir(context).absolutePath, "eng")) throw IOException(context.getString(R.string.rc_reader_failed))
            tess.pageSegMode = TessBaseAPI.PageSegMode.PSM_AUTO
            tess.setImage(prepare(bitmap))
            val text = tess.getHOCRText(0).let { hocrToText(it) }.ifBlank { tess.utF8Text.orEmpty() }
            return text
        } finally {
            tess.recycle()
        }
    }

    /**
     * hOCR keeps Tesseract's blocks (columns, boxes on the page) apart: each block becomes its own paragraph, so a
     * two-column page reads one column then the other instead of across.
     */
    private fun hocrToText(hocr: String): String {
        val out = StringBuilder()
        val par = Regex("<p class='ocr_par'.*?</p>", RegexOption.DOT_MATCHES_ALL)
        val line = Regex("<span class='ocr_(?:line|caption|textfloat|header)'.*?</span>\\s*</span>", RegexOption.DOT_MATCHES_ALL)
        val word = Regex("<span class='ocrx_word'[^>]*>(.*?)</span>", RegexOption.DOT_MATCHES_ALL)
        for (p in par.findAll(hocr)) {
            for (l in line.findAll(p.value)) {
                val words = word.findAll(l.value).map { android.text.Html.fromHtml(it.groupValues[1], 0).toString() }.toList()
                if (words.isNotEmpty()) out.append(words.joinToString(" ")).append('\n')
            }
            out.append('\n')
        }
        return out.toString()
    }

    /** Grey, and a bit larger when small: Tesseract reads best with dark text on white, ~300 dpi. */
    private fun prepare(b: Bitmap): Bitmap {
        val scale = if (maxOf(b.width, b.height) < 1600) 1600f / maxOf(b.width, b.height) else 1f
        val src = if (scale > 1f) Bitmap.createScaledBitmap(b, (b.width * scale).toInt(), (b.height * scale).toInt(), true) else b
        val out = src.copy(Bitmap.Config.ARGB_8888, true)
        val px = IntArray(out.width * out.height)
        out.getPixels(px, 0, out.width, 0, 0, out.width, out.height)
        for (i in px.indices) {
            val c = px[i]
            val g = (Color.red(c) * 299 + Color.green(c) * 587 + Color.blue(c) * 114) / 1000
            px[i] = Color.rgb(g, g, g)
        }
        out.setPixels(px, 0, out.width, 0, 0, out.width, out.height)
        return out
    }

    /** How many pages a PDF has. */
    fun pdfPages(context: Context, uri: Uri): Int = open(context, uri).use { PdfRenderer(it).use { r -> r.pageCount } }

    private fun open(context: Context, uri: Uri): ParcelFileDescriptor =
        context.contentResolver.openFileDescriptor(uri, "r") ?: throw IOException(context.getString(R.string.rc_cant_open_file))

    /** One PDF page as a picture, about 200 dpi (enough to read, small enough for the phone). */
    fun pdfPage(context: Context, uri: Uri, index: Int): Bitmap = open(context, uri).use { fd ->
        PdfRenderer(fd).use { r ->
            r.openPage(index).use { page ->
                val scale = 200f / 72f
                var w = (page.width * scale).toInt()
                var h = (page.height * scale).toInt()
                if (maxOf(w, h) > 2600) {
                    val f = 2600f / maxOf(w, h)
                    w = (w * f).toInt()
                    h = (h * f).toInt()
                }
                val bmp = Bitmap.createBitmap(w.coerceAtLeast(1), h.coerceAtLeast(1), Bitmap.Config.ARGB_8888)
                bmp.eraseColor(Color.WHITE)
                page.render(bmp, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                bmp
            }
        }
    }
}
