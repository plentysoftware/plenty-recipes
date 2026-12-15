#!/usr/bin/env python3
"""Made-up cookbook pages for the OCR compare (CI only): one recipe in one column with fractions, two recipes side
by side in two columns, and a page of small type with a slight tilt and a grey cast, as a phone photo of a book
looks. Each page's true words go beside it as <page>.truth.txt. Usage: cookbook_pages.py <folder>"""
import os, sys
from PIL import Image, ImageDraw, ImageFont, ImageFilter

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"
BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"

PIKELETS = """Pikelets
Makes 16
Ingredients
1 cup self-raising flour
¼ cup caster sugar
1 egg
¾ cup milk
20 g butter, melted
Method
Sift the flour into a bowl and stir in the sugar.
Whisk the egg and milk together, then pour into the flour and mix until smooth.
Heat a frying pan and brush with a little butter.
Drop tablespoons of batter into the pan and cook for 1 minute, until bubbles appear.
Turn and cook for 30 seconds more."""

SCONES = """Lemonade scones
Serves 8
Ingredients
3 cups self-raising flour
1 cup cream
1 cup lemonade
½ teaspoon salt
Method
Heat the oven to 220°C.
Mix everything into a soft dough.
Pat out 3 cm thick and cut into rounds.
Bake for 12 to 15 minutes."""

SOUP = """Pumpkin soup
Serves 4
Ingredients
1 kg pumpkin, peeled
1 brown onion
⅓ cup cream
2 cups chicken stock
1½ teaspoons ground cumin
Method
Chop the pumpkin and onion.
Simmer in the stock for 20 minutes.
Blend until smooth and stir through the cream."""

SLICE = """Caramel slice
Makes 24
Base
1 cup plain flour
½ cup brown sugar
⅔ cup desiccated coconut
125 g butter, melted
Filling
395 g sweetened condensed milk
2 tablespoons golden syrup
60 g butter
Topping
200 g dark chocolate
1 tablespoon vegetable oil
Method
Heat the oven to 180°C and line a 20 cm by 30 cm tin.
Mix the base ingredients, press into the tin and bake for 15 minutes.
Stir the filling in a pan over low heat for 10 minutes until golden.
Pour over the base and bake for 12 minutes more.
Melt the chocolate with the oil and spread over the cooled caramel.
Chill for 2 hours, then cut into squares."""


def draw_block(d, text, x, y, size, width):
    font = ImageFont.truetype(FONT, size)
    bold = ImageFont.truetype(BOLD, int(size * 1.4))
    lines = text.split("\n")
    first = True
    for line in lines:
        f = bold if first else font
        first = False
        words = line.split(" ")
        cur = ""
        for w in words:
            t = (cur + " " + w).strip()
            if d.textlength(t, font=f) > width and cur:
                d.text((x, y), cur, fill=(25, 25, 25), font=f)
                y += int(f.size * 1.35)
                cur = w
            else:
                cur = t
        d.text((x, y), cur, fill=(25, 25, 25), font=f)
        y += int(f.size * 1.35)
        if line in ("Ingredients", "Method", "Base", "Filling", "Topping") or line.startswith(("Serves", "Makes")):
            y += int(size * 0.3)
    return y


def page(name, blocks, size, tilt=0.0, grey=False):
    img = Image.new("RGB", (1650, 2330), (250, 247, 238))
    d = ImageDraw.Draw(img)
    for text, x, y, w in blocks:
        draw_block(d, text, x, y, size, w)
    if tilt:
        img = img.rotate(tilt, resample=Image.BICUBIC, fillcolor=(250, 247, 238))
    if grey:
        img = Image.blend(img, Image.new("RGB", img.size, (205, 200, 190)), 0.25).filter(ImageFilter.GaussianBlur(0.6))
    img.save(os.path.join(out, name + ".png"))
    with open(os.path.join(out, name + ".truth.txt"), "w") as f:
        f.write("\n\n".join(t for t, *_ in blocks) + "\n")


page("1-one-column", [(PIKELETS, 140, 160, 1370)], 40)
page("2-two-columns", [(SCONES, 110, 160, 660), (SOUP, 880, 160, 660)], 36)
page("3-small-type", [(SLICE, 160, 200, 1300)], 26, tilt=1.2, grey=True)
print("3 pages in", out)
