package org.plentysoftware.recipes

import org.junit.Assert.assertEquals
import org.junit.Test

/** 0.20.1: what Send once carries. */
class Recipes0201Test {
    @Test
    fun photosUpToTheBudgetGoInOrder() {
        val mb = 1024L * 1024
        // all fit
        assertEquals(listOf("a", "b"), RecipesData.photosThatFit(listOf("a" to 2 * mb, "b" to 3 * mb), budget = 10 * mb))
        // one too big to fit after the others is left out, a smaller one after it still goes
        assertEquals(listOf("a", "c"), RecipesData.photosThatFit(listOf("a" to 6 * mb, "b" to 5 * mb, "c" to 4 * mb), budget = 10 * mb))
        // exactly the budget fits
        assertEquals(listOf("a"), RecipesData.photosThatFit(listOf("a" to 10 * mb), budget = 10 * mb))
        // a missing or empty file isn't sent
        assertEquals(listOf("b"), RecipesData.photosThatFit(listOf("a" to 0L, "b" to 1L), budget = 10 * mb))
        // nothing
        assertEquals(emptyList<String>(), RecipesData.photosThatFit(emptyList()))
    }

    @Test
    fun sendOnceCodesStartWithTheirPrefix() {
        // older phones send plain text ("# Name" first); 0.20.1's start with this, so the two are never confused
        assertEquals("PLENTYRECIPES1:", RecipesData.SEND_PREFIX)
        assert(!RecipeText.toText(Recipe(name = "PLENTYRECIPES1:")).startsWith(RecipesData.SEND_PREFIX))
    }
}
