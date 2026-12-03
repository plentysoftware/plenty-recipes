package org.plentysoftware.recipes

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ParsersTest {
    @Test
    fun ingredientLines() {
        val a = IngredientParser.parse("1½ cups (185 g) plain flour, sifted")
        assertEquals(1.5, a.amount!!, 1e-9)
        assertEquals("cups", a.unit)
        assertEquals("plain flour", a.item)
        assertEquals("sifted", a.note)

        val b = IngredientParser.parse("500g beef mince")
        assertEquals(500.0, b.amount!!, 1e-9)
        assertEquals("g", b.unit)
        assertEquals("beef mince", b.item)

        val c = IngredientParser.parse("2-3 cloves garlic, crushed")
        assertEquals(2.0, c.amount!!, 1e-9)
        assertEquals(3.0, c.amountTo!!, 1e-9)
        assertEquals("cloves", c.unit)
        assertEquals("garlic", c.item)

        val d = IngredientParser.parse("Salt and pepper, to taste")
        assertNull(d.amount)
        assertEquals("salt and pepper", d.item)

        // a word starting like a unit isn't a unit
        val e = IngredientParser.parse("1 large onion")
        assertEquals("", e.unit)
        assertEquals("large onion", e.item)
        assertEquals("carrots", IngredientParser.parse("3 carrots").item)
        assertEquals("", IngredientParser.parse("1 lemon").unit)

        val f = IngredientParser.parse("1 1/2 tsp baking powder")
        assertEquals(1.5, f.amount!!, 1e-9)
        assertEquals("tsp", f.unit)
        assertEquals(0.75, IngredientParser.parse("¾ cup milk").amount!!, 1e-9)
    }

    @Test
    fun scaling() {
        assertEquals("3 cups plain flour", IngredientParser.scale("2 cups plain flour", 1.5))
        assertEquals("1½ tbsp olive oil", IngredientParser.scale("3 tbsp olive oil", 0.5))
        assertEquals("Salt, to taste", IngredientParser.scale("Salt, to taste", 2.0))
        assertEquals("4–6 cloves garlic", IngredientParser.scale("2-3 cloves garlic", 2.0))
        assertEquals("⅓", IngredientParser.format(1.0 / 3))
        assertEquals("250", IngredientParser.format(250.0))
        assertEquals("2¼", IngredientParser.format(2.25))
    }

    @Test
    fun timesInSteps() {
        val a = Durations.find("Simmer for 20-25 minutes, stirring often.")
        assertEquals(1, a.size)
        assertEquals(20 * 60, a[0].seconds)
        val b = Durations.find("Roast for 1 hr 30 min, then rest 10 minutes.")
        assertEquals(listOf(90 * 60, 10 * 60), b.map { it.seconds })
        assertEquals(90 * 60, Durations.find("Bake for 1½ hours")[0].seconds)
        assertTrue(Durations.find("Add 2 small onions and 3 medium carrots.").isEmpty())
        assertEquals(45, Durations.isoMinutes("PT45M"))
        assertEquals(90, Durations.isoMinutes("PT1H30M"))
        assertEquals(70, Durations.wordsMinutes("1 hr 10 mins"))
        assertEquals("1 hr 10", Durations.short(70))
        assertEquals("4:05", Durations.clock(245_000))
    }

    @Test
    fun pastedRecipe() {
        val text = """
            Tomato and basil pasta
            Serves 4 · Prep 10 min · Cook 15 min

            Ingredients
            400 g spaghetti
            500 g cherry tomatoes, halved
            3 cloves garlic, sliced
            3 tbsp olive oil
            1 bunch basil

            Method
            1. Cook the pasta in salted boiling water for 10 minutes.
            2. Meanwhile, fry the garlic in the oil, then add the tomatoes and cook
            until soft.
            3. Toss with the pasta and basil.
        """.trimIndent()
        val r = RecipeText.parse(text)
        assertNotNull(r)
        r!!
        assertEquals("Tomato and basil pasta", r.name)
        assertEquals(4, r.serves)
        assertEquals(10, r.prepMinutes)
        assertEquals(15, r.cookMinutes)
        assertEquals(5, r.ingredients.size)
        assertEquals(3, r.steps.size)
        assertTrue(r.steps[1].endsWith("until soft."))
    }

    @Test
    fun noHeadings() {
        val text = """
            Anzac biscuits
            1 cup rolled oats
            1 cup plain flour
            1 cup desiccated coconut
            125 g butter
            2 tbsp golden syrup
            Preheat the oven to 160°C and line two trays with baking paper before you start.
            Melt the butter and syrup, stir into the dry ingredients and roll into balls.
            Bake for 15 minutes.
        """.trimIndent()
        val r = RecipeText.parse(text)!!
        assertEquals("Anzac biscuits", r.name)
        assertEquals(5, r.ingredients.size)
        assertEquals(3, r.steps.size)
    }

    @Test
    fun plainTextRoundTrip() {
        val r = Recipe(
            name = "Gravy", serves = 6, prepMinutes = 5, cookMinutes = 20,
            ingredients = listOf(Ingredient("For the gravy", heading = true), Ingredient("2 tbsp flour"), Ingredient("1 L beef stock")),
            steps = listOf("Stir the flour into the pan juices.", "Whisk in the stock and simmer for 5 minutes."),
        )
        val back = RecipeText.parse(RecipeText.toText(r))!!
        assertEquals(r.name, back.name)
        assertEquals(r.serves, back.serves)
        assertEquals(r.prepMinutes, back.prepMinutes)
        assertEquals(r.cookMinutes, back.cookMinutes)
        assertEquals(r.ingredients, back.ingredients)
        assertEquals(r.steps, back.steps)
    }

    @Test
    fun cookbookPagesSplit() {
        val page1 = """
            Pumpkin soup
            Serves 4
            Ingredients
            1 kg pumpkin, chopped
            1 onion, diced
            1 L chicken stock
            Method
            1. Cook the onion until soft.
            2. Add pumpkin and stock and simmer for 20 minutes.
            3. Blend until smooth.

            Lemon delicious
            Serves 6
            Ingredients
            60 g butter
            1 cup caster sugar
        """.trimIndent()
        val page2 = """
            3 eggs, separated
            1 lemon, juiced
            Method
            1. Cream the butter and sugar.
            2. Fold in the beaten whites and bake for 40 minutes.
        """.trimIndent()
        val found = RecipeText.split(listOf(page1, page2))
        assertEquals(listOf("Pumpkin soup", "Lemon delicious"), found.map { it.first.name })
        assertEquals(listOf(0), found[0].second)
        assertEquals(listOf(0, 1), found[1].second)
        assertEquals(4, found[1].first.ingredients.size)
    }

    @Test
    fun converters() {
        assertEquals("Preheat to 180°C", Converter.fahrenheitToCelsius("Preheat to 350°F"))
        assertEquals("225 g plain flour", Converter.cupsToGrams("1½ cups plain flour"))
        assertEquals("250 ml milk", Converter.cupsToGrams("1 cup milk"))
        assertEquals("1 cup mystery", Converter.cupsToGrams("1 cup mystery"))
    }

    @Test
    fun suspiciousLines() {
        assertTrue(RecipeText.suspicious("2 cups f!our ##"))
        assertTrue(RecipeText.suspicious("l00 g butter"))
        assertFalse(RecipeText.suspicious("100 g butter, softened"))
    }

    @Test
    fun shoppingListAddsUp() {
        val a = Recipe(name = "A", ingredients = listOf(Ingredient("2 cups plain flour"), Ingredient("Salt")))
        val b = Recipe(name = "B", ingredients = listOf(Ingredient("1 cup plain flour"), Ingredient("Salt")))
        val lines = ShoppingList.lines(listOf(a, b))
        assertTrue(lines.contains("3 cups plain flour"))
        assertEquals(1, lines.count { it == "Salt" })
    }

    @Test
    fun recipeJsonRoundTrip() {
        val r = Recipe(name = "X", ingredients = listOf(Ingredient("Sauce", true), Ingredient("1 egg")), steps = listOf("Mix."), effort = Effort.EASY, books = listOf("Nan"), unsure = listOf(1))
        val back = Recipe.fromJson(r.toJson())
        assertEquals(r, back)
    }
}
