package org.plentysoftware.recipes

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.share.Sharing

/** 0.4.0: shared books, scaling anywhere in a line, units, shopping names, nutrition, cooking history. */
class UpdateTest {
    @Test
    fun bookSharingWidens() {
        // private + a book shared with Sarah = shared with Sarah
        assertEquals("people:sarah=edit", BookShares.merge("private", "people:sarah=edit"))
        // a recipe Dad can view, in a book Sarah can edit: both, each with their own
        val both = Sharing.parse(BookShares.merge("people:dad=view", "people:sarah=edit"))
        assertEquals(Sharing.Kind.PEOPLE, both.kind)
        assertEquals("view", both.rightOf("dad"))
        assertEquals("edit", both.rightOf("sarah"))
        // the most either gives
        assertEquals("edit", Sharing.parse(BookShares.merge("people:sarah=view", "people:sarah=edit")).rightOf("sarah"))
        // the household (view only) and Sarah editing: everyone sees, Sarah edits
        val h = Sharing.parse(BookShares.merge("household:view", "people:sarah=edit"))
        assertEquals(Sharing.Kind.HOUSEHOLD, h.kind)
        assertEquals("view", h.rightOf("mum"))
        assertEquals("edit", h.rightOf("sarah"))
        // household editing wins over household viewing
        assertEquals("household", BookShares.merge("household:view", "household"))
        // a private book changes nothing
        assertEquals("people:dad=view", BookShares.merge("people:dad=view", "private"))
    }

    @Test
    fun effectiveSharingFromBooks() {
        val shelf = mapOf("Weeknights" to Book("Weeknights", share = "people:sarah=edit"), "Mine" to Book("Mine"))
        assertEquals("people:sarah=edit", BookShares.effective("private", listOf("Weeknights", "Mine"), shelf))
        assertEquals("private", BookShares.effective("private", listOf("Mine"), shelf))
        assertEquals("private", BookShares.effective("private", emptyList(), shelf))
    }

    @Test
    fun bookJsonKeepsSharing() {
        val b = Book("Sunday roasts", Book.KIND_MINE, 0, "household:view")
        assertEquals(b, Book.fromJson(b.toJson()))
        assertEquals("private", Book.fromJson(JSONObject().put("name", "Old")).share)
    }

    @Test
    fun scalesAmountsAnywhere() {
        assertEquals("3 cups (750 ml) milk", IngredientParser.scale("2 cups (500 ml) milk", 1.5))
        assertEquals("Butter, 250 g", IngredientParser.scale("Butter, 125 g", 2.0))
        assertEquals("Salt, 1 tsp", IngredientParser.scale("Salt, ½ tsp", 2.0))
        // a tin's size isn't an amount
        assertEquals("2 x 20 cm tins", IngredientParser.scale("1 x 20 cm tins", 2.0))
        assertEquals("4 eggs", IngredientParser.scale("2 eggs", 2.0))
        assertEquals("Salt and pepper", IngredientParser.scale("Salt and pepper", 3.0))
        assertEquals("4–6 cloves garlic", IngredientParser.scale("2-3 cloves garlic", 2.0))
    }

    @Test
    fun unitsShown() {
        assertEquals("225 g plain flour", Amounts.toMetric("1½ cups plain flour"))
        assertEquals("115 g butter", Amounts.toMetric("4 oz butter"))
        assertEquals("1 kg beef", Amounts.toMetric("2.2 lb beef"))
        assertEquals("450 g mince", Amounts.toMetric("1 lb mince"))
        assertEquals("2 tbsp oil", Amounts.toMetric("2 tbsp oil"))
        assertEquals("2 eggs", Amounts.toMetric("2 eggs"))
        assertEquals("8 oz cheese", Amounts.toUs("225 g cheese"))
        assertEquals("1 cup milk", Amounts.toUs("250 ml milk"))
        assertEquals("350°F", Amounts.celsiusToFahrenheit("180°C"))
        assertEquals("Bake at 180°C", Converter.fahrenheitToCelsius("Bake at 350°F"))
    }

    @Test
    fun shoppingNames() {
        assertEquals("Plain flour", Shop.name("2 cups plain flour, sifted"))
        assertEquals("Paprika", Shop.name("1 tsp paprika"))
        assertEquals("Onion", Shop.name("1 large onion, finely chopped"))
        assertEquals("Salt and pepper", Shop.name("Salt and pepper, to taste"))
        assertEquals(listOf("Garlic", "Tomatoes"), Shop.names(listOf(Ingredient("For the sauce", heading = true), Ingredient("2 cloves garlic"), Ingredient("400 g tomatoes"), Ingredient("1 clove garlic"))))
    }

    @Test
    fun nutrition() {
        assertEquals("320 kcal", Nutrition.tidy(Nutrition.ENERGY, "320"))
        assertEquals("12 g", Nutrition.tidy("protein", " 12 "))
        assertEquals("320 kcal", Nutrition.tidy(Nutrition.ENERGY, "320 calories"))
        assertEquals("", Nutrition.tidy("fat", "  "))
        val r = Recipe(name = "Soup", nutrition = mapOf(Nutrition.ENERGY to "320 kcal", "protein" to "12 g"))
        assertEquals(r.nutrition, Recipe.fromJson(r.toJson()).nutrition)
        // unknown keys from somewhere else are left out
        assertTrue(Recipe.fromJson(JSONObject().put("name", "x").put("nutrition", JSONObject().put("vibes", "high"))).nutrition.isEmpty())
        val fromWeb = SchemaRecipe.nutrition(JSONObject().put("calories", "410 calories").put("proteinContent", "22 g").put("fiberContent", ""))
        assertEquals(mapOf(Nutrition.ENERGY to "410 kcal", "protein" to "22 g"), fromWeb)
    }

    @Test
    fun cookedJson() {
        val c = Cooked(recipeId = "r1", name = "Soup", at = 1_700_000_000_000L, serves = 4)
        assertEquals(c, Cooked.fromJson(c.toJson()))
    }

    @Test
    fun homeAssistantAddresses() {
        assertTrue(org.plentysoftware.PlentyNet.isLocal("homeassistant.local"))
        assertTrue(org.plentysoftware.PlentyNet.isLocal("192.168.1.20"))
        assertTrue(org.plentysoftware.PlentyNet.isLocal("10.0.0.5"))
        assertTrue(org.plentysoftware.PlentyNet.isLocal("100.101.102.103"))
        assertEquals("http://homeassistant.local:8123", HomeAssistant.tidyUrl("homeassistant.local:8123/"))
        assertEquals("https://ha.example.com", HomeAssistant.tidyUrl("https://ha.example.com"))
        // out on the internet, plain http would show the token to anyone on the way
        var refused = false
        try {
            HomeAssistant.tidyUrl("http://8.8.8.8:8123")
        } catch (_: HomeAssistant.Problem) {
            refused = true
        }
        assertTrue(refused)
    }
}
