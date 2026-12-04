package org.plentysoftware.recipes

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The parts of syncing, restoring and fetching that don't need a phone. */
class SyncPartsTest {
    private fun recipe(name: String, vararg lines: String, url: String = "") =
        Recipe(name = name, ingredients = lines.map { Ingredient(it) }, sourceUrl = url)

    @Test
    fun sameRecipeForRestoring() {
        val a = recipe("Spag bol", "500g beef mince", "1 onion")
        // the same recipe, written a little differently
        assertTrue(RecipesSync.Restore.sameRecipe(a, recipe(" spag BOL ", "500g beef mince ", "1 Onion")))
        // same name, same web page, different lines (edited on one phone)
        assertTrue(RecipesSync.Restore.sameRecipe(recipe("Pavlova", "4 eggs", url = "https://example.com/pav"), recipe("Pavlova", "4 egg whites", url = "https://example.com/pav")))
        // different ingredients: two recipes that happen to share a name
        assertFalse(RecipesSync.Restore.sameRecipe(a, recipe("Spag bol", "500g pork mince", "1 onion")))
        // different name
        assertFalse(RecipesSync.Restore.sameRecipe(a, recipe("Lasagne", "500g beef mince", "1 onion")))
    }

    @Test
    fun planEntryKeepsItsServerVersion() {
        val e = PlanEntry(day = "2026-12-05", slot = PlanEntry.DINNER, text = "Leftovers", from = "me", remote = "dev_abcdefgh.1", rev = 42, dirty = true)
        val back = PlanEntry.fromJson(e.toJson())
        assertEquals(e, back)
        // kept from another phone when leaving: remembers its record
        val kept = PlanEntry(day = "2026-12-06", slot = PlanEntry.LUNCH, text = "Soup", was = "dev_abcdefgh.2")
        assertEquals(kept, PlanEntry.fromJson(kept.toJson()))
        // files from before 0.3.0 have neither
        val old = PlanEntry.fromJson(org.json.JSONObject("{\"id\":\"x\",\"day\":\"2026-12-05\",\"slot\":\"lunch\",\"recipe\":\"\",\"text\":\"Soup\",\"serves\":0,\"from\":\"\",\"remote\":\"\"}"))
        assertEquals(0L, old.rev)
        assertFalse(old.dirty)
        assertEquals("", old.was)
    }

    @Test
    fun recipeRoundTrip() {
        val r = Recipe(name = "Anzac biscuits", ingredients = listOf(Ingredient("Biscuits", heading = true), Ingredient("1 cup rolled oats")),
            steps = listOf("Mix.", "Bake."), serves = 0, yieldText = "Makes 24", remote = "dev_x.1", rev = 3, dirty = true, owner = "Sam", viewOnly = true)
        assertEquals(r, Recipe.fromJson(r.toJson()))
    }

    @Test
    fun photosOnlyFromTheInternet() {
        assertFalse(LinkReader.isPublic("http://127.0.0.1/a.jpg"))
        assertFalse(LinkReader.isPublic("http://localhost/a.jpg"))
        assertFalse(LinkReader.isPublic("http://10.69.1.11:8788/a.jpg"))
        assertFalse(LinkReader.isPublic("http://192.168.1.1/a.jpg"))
        assertFalse(LinkReader.isPublic("http://169.254.169.254/latest"))
        assertFalse(LinkReader.isPublic("http://100.100.1.1/a.jpg"))
        assertFalse(LinkReader.isPublic("http://[::1]/a.jpg"))
        assertFalse(LinkReader.isPublic("http://[fd12:3456::1]/a.jpg"))
        assertFalse(LinkReader.isPublic("not a link"))
        assertTrue(LinkReader.isPublic("https://1.1.1.1/a.jpg"))
        assertTrue(LinkReader.isPublic("https://[2606:4700::1111]/a.jpg"))
    }
}
