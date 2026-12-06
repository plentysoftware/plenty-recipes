package org.plentysoftware.recipes

import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Sync with your other phone: the records and what's taken from them (the parts that don't need a phone). */
class PhoneSyncTest {
    private val hash = "A".repeat(43)

    @Test
    fun recipeGoesWithoutThisPhonesOwnDetails() {
        val r = Recipe(id = "r1", name = "Pavlova", ingredients = listOf(Ingredient("4 egg whites")), photo = "abc.jpg", pages = listOf("p1.jpg"),
            remote = "dev.r1", rev = 3, dirty = true, favourite = true, nutrition = mapOf(Nutrition.ENERGY to "320 kcal"))
        val d = RecipesPhoneSync.recipeData(r, hash to 1234L)
        for (k in listOf("remote", "rev", "dirty", "pages", "photo", "owner", "viewOnly")) assertFalse(k, d.containsKey(k))
        assertEquals("Pavlova", d["name"]?.jsonPrimitive?.contentOrNull)
        assertEquals(hash, d["photoHash"]?.jsonPrimitive?.contentOrNull)
        assertEquals(1234L, (d["photoSize"] as JsonPrimitive).content.toLong())
        assertTrue(d.containsKey("favourite"))
        assertTrue(d.containsKey("nutrition"))
        // the same recipe gives the same record (the other phone isn't sent it again)
        assertEquals(d, RecipesPhoneSync.recipeData(r, hash to 1234L))
    }

    @Test
    fun recipeFromTheOtherPhoneKeepsThisPhonesDetails() {
        val theirs = RecipesPhoneSync.recipeData(Recipe(id = "r1", name = "Pavlova", ingredients = listOf(Ingredient("4 egg whites")), place = Recipe.PLACE_DEVICE), hash to 10L)
        val here = Recipe(id = "r1", name = "Old", pages = listOf("p1.jpg"), remote = "dev.r1", rev = 7)
        val r = RecipesPhoneSync.recipeFrom("r1", theirs, here) { "h_$it.jpg" }!!
        assertEquals("r1", r.id)
        assertEquals("Pavlova", r.name)
        assertEquals(listOf("p1.jpg"), r.pages)
        assertEquals("dev.r1", r.remote)
        assertEquals(7L, r.rev)
        // on the server too: goes back up changed
        assertTrue(r.dirty)
        assertEquals("h_$hash.jpg", r.photo)
        // "this phone only" never comes from another phone
        assertEquals(Recipe.PLACE_ACCOUNT, r.place)
        // a new one keeps the other phone's id
        assertEquals("r1", RecipesPhoneSync.recipeFrom(null, theirs, null) { "" }!!.id)
        // nothing in it: not kept
        assertNull(RecipesPhoneSync.recipeFrom(null, RecipesPhoneSync.recipeData(Recipe(name = " "), null), null) { "" })
    }

    @Test
    fun whatSyncs() {
        val mine = Recipe(name = "Mine")
        assertTrue(RecipesPhoneSync.recipeSyncs(mine, connectKeeps = false))
        // Plenty Connect keeps it in step already
        assertFalse(RecipesPhoneSync.recipeSyncs(mine, connectKeeps = true))
        // this phone only, or someone else's
        assertFalse(RecipesPhoneSync.recipeSyncs(mine.copy(place = Recipe.PLACE_DEVICE), connectKeeps = false))
        assertFalse(RecipesPhoneSync.recipeSyncs(mine.copy(owner = "Sarah"), connectKeeps = false))
        // meals: yours (here or your other phone's), not the household's
        assertTrue(RecipesPhoneSync.mealSyncs(PlanEntry(day = "2026-12-06", slot = PlanEntry.DINNER), false))
        assertTrue(RecipesPhoneSync.mealSyncs(PlanEntry(day = "2026-12-06", slot = PlanEntry.DINNER, from = "me"), false))
        assertFalse(RecipesPhoneSync.mealSyncs(PlanEntry(day = "2026-12-06", slot = PlanEntry.DINNER, from = "Sarah"), false))
        assertFalse(RecipesPhoneSync.mealSyncs(PlanEntry(day = "2026-12-06", slot = PlanEntry.DINNER), true))
    }

    @Test
    fun kindsOfRecord() {
        assertEquals(RecipesPhoneSync.BOOK, RecipesPhoneSync.bookData(Book("Dinners")).get("kind")?.jsonPrimitive?.contentOrNull)
        val meal = RecipesPhoneSync.mealData(PlanEntry(id = "m1", day = "2026-12-06", slot = PlanEntry.LUNCH, recipeId = "r1"))
        assertEquals(RecipesPhoneSync.MEAL, meal["kind"]?.jsonPrimitive?.contentOrNull)
        // the meal names its recipe in "recipe", the field the sync engine renames between phones
        assertEquals("r1", meal["recipe"]?.jsonPrimitive?.contentOrNull)
        assertEquals(RecipesPhoneSync.SHOP, RecipesPhoneSync.shopData(ShopItem(name = "Milk")).get("kind")?.jsonPrimitive?.contentOrNull)
    }

    @Test
    fun photoNamesNeverReachOutsideThePhotosFolder() {
        assertTrue(RecipeStore.isSafeName("3f9c2a1b7d4e.jpg"))
        assertTrue(RecipeStore.isSafeName("h_$hash.jpg"))
        assertFalse(RecipeStore.isSafeName("../shared_prefs/Prefs.xml"))
        assertFalse(RecipeStore.isSafeName("photos/a.jpg"))
        assertFalse(RecipeStore.isSafeName(".."))
        assertFalse(RecipeStore.isSafeName(""))
        val r = Recipe.fromJson(org.json.JSONObject("""{"name":"x","photo":"../../databases/a","pages":["ok.jpg","../b"]}"""))
        assertEquals("", r.photo)
        assertEquals(listOf("ok.jpg"), r.pages)
        // a web page's photo still to fetch is kept
        assertEquals("remote:https://example.com/a.jpg", Recipe.fromJson(org.json.JSONObject("""{"name":"x","photo":"remote:https://example.com/a.jpg"}""")).photo)
    }
}
