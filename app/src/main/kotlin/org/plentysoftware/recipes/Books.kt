package org.plentysoftware.recipes

import org.plentysoftware.share.Sharing

/**
 * Shared books. A book is shared the same way a recipe is (just you, the household, or some people, each able to
 * edit or only view), and every recipe of yours in it is shared that way as well as however the recipe itself is
 * shared: the wider of the two wins, person by person. A recipe added to a shared book later is shared with it.
 */
object BookShares {
    private fun rank(r: String?) = when (r) {
        Sharing.EDIT -> 2
        Sharing.VIEW -> 1
        else -> 0
    }

    private fun wider(a: String?, b: String?) = if (rank(a) >= rank(b)) a else b

    /** The two sharings together: everyone either one reaches, each with the most either one gives them. */
    fun merge(a: String, b: String): String {
        val x = Sharing.parse(a)
        val y = Sharing.parse(b)
        if (!x.isShared) return Sharing.format(y)
        if (!y.isShared) return Sharing.format(x)
        val people = (x.rights.keys + y.rights.keys).toSet()
        return if (x.kind == Sharing.Kind.HOUSEHOLD || y.kind == Sharing.Kind.HOUSEHOLD) {
            val everyone = listOf(x, y).filter { it.kind == Sharing.Kind.HOUSEHOLD }.map { it.everyone }.reduce { p, q -> wider(p, q)!! }
            val rights = people.associateWith { id -> wider(x.rightOf(id), y.rightOf(id)) ?: everyone }.filterValues { it != everyone }
            Sharing.format(Sharing.Spec(Sharing.Kind.HOUSEHOLD, everyone, rights))
        } else {
            val rights = people.associateWith { id -> wider(x.rightOf(id), y.rightOf(id))!! }
            Sharing.format(Sharing.Spec(Sharing.Kind.PEOPLE, Sharing.VIEW, rights))
        }
    }

    /** How a recipe of yours is shared on the server: its own sharing, widened by every shared book it's in. */
    fun effective(own: String, books: List<String>, shelf: Map<String, Book>): String =
        books.mapNotNull { shelf[it]?.share }.filter { Sharing.isShared(it) }.fold(own) { acc, s -> merge(acc, s) }

    /** In words, for the Books tab ("Shared · Sarah can edit"), or null when the book is just yours. */
    fun label(context: android.content.Context, b: Book): String? =
        if (!Sharing.isShared(b.share)) null else Sharing.label(context, b.share)
}
