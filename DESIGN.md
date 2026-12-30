# Second Reality as a demo made of text

Second Reality showed what a PC could do with pixels. This version should show
what a terminal can do with characters. The music, the timing, the movement and
the shapes stay Future Crew's. What changes is what the picture is made of, and
every part has one technique, chosen because it suits what that part is about.

A technique earns its place by looking good in motion and staying readable, not
by being different. Where blocks are better, blocks stay.

## What BB and cacademo do

Both were studied by watching them run and reading how they work. No code was
taken: AAlib is under the LGPL, BB under the GPL and libcaca under the WTFPL.

**BB (AAlib, 1997)** has no colour. Everything is light and form.

- *Form.* A cell is seen as two by two quarters. A table built from the bitmap
  of the font tells which character has light in the same quarters, so an edge
  turns into `/`, `L` or `"` by itself.
- *Brightness.* Even places use a second table, characters by total weight.
  Dim, normal, bold and reverse multiply the number of steps.
- *Dithering.* Either none, or the error is passed on to the neighbours, with
  random noise on top if wanted. Brightness, contrast and gamma are moved live
  and are effects of their own: a fade, a flash, a picture out of noise.
- *Showing off.* It zooms letters until they fill the screen, runs plasma,
  fire, a tunnel and a torus, shows photographs beside typed life stories, and
  makes jokes about its "full SVGA text mode". You are never allowed to forget
  that this is text.

**cacademo (libcaca)** has sixteen colours and uses both of a cell.

- *Colour against character.* The nearest colour becomes the paper, the second
  nearest the ink, and the weight of the character mixes the two, on a ramp of
  about ten from blank to `@`. Where two colours meet there is a rim of
  letters, and that rim is the look of libcaca.
- *Dithering.* Floyd and Steinberg by default, ordered on request. Shades and
  blocks can take the place of the letters.
- *Showing off.* Plasma, blobs, moire, falling letters and a turning picture
  run into each other through masks: a circle, a star, squares.

What we take from them: characters are seen as characters; form and weight are
two different tools; ink and paper together make a colour; a part shows one
idea. What we do differently: full colour, dither that stands still, and
characters that stay until a change is worth it, because at 35 pictures a second
passed on errors make a calm picture boil.

## The tools

**Measured characters.** `tools/glyphs.py` measures how much of a cell each
character covers, in four by eight fields, as the mean of DejaVu Sans Mono,
Liberation Mono, Ubuntu Mono and Noto Mono. The result is a surprise: `@`, the
heaviest, covers only 28 percent of its cell, `M` 25 and `.` 3. A picture of
characters on black can never be brighter than about a quarter.

**Ink and paper.** So the paper helps. The ink is made lighter than the
picture and the paper darker, just so much that the two together have the
picture's colour. On white it is the other way round, like print.

**By weight.** Even places get the character of the right weight, with an
ordered dither of four by four cells between neighbours in the ramp.

**By form.** Cells with an edge get the character that covers the same fields.

**Mosaic.** Every cell gets the block, sextant or wedge that fits best.

**Calm.** A character stays while it is nearly as good as the best one, and a
colour stays until the difference can be seen.

**Without colour.** The same characters in dim, normal and bold. White paper
is reversed blanks. Pictures get more contrast first, or all of their middle
looks alike.

### Where the ideas come from

Several come from our own games and films. Only the method was used, unless it
says otherwise.

| Idea | Seen in |
| --- | --- |
| Mosaic: blocks, sextants and wedges by form | FreeFall, Beneath a Typographic Sky (slanted blocks, F2 switches), Another Rift, Halfball, Terminal Orbit; the idea goes back to viznut's Unscii |
| A picture to test the font, and a switch for smooth edges | nomnum |
| Mosaic on polygons in motion | Aftershock |
| Two by two blocks with two colours | 130R, used since the first version |
| Lines traced in Braille | Fantasmagorie |
| Matching a cell to the character of the same form | Terminal ASCII City, and AAlib |
| Switching the technique while it runs | Terminal ASCII City, Beneath a Typographic Sky |
| Octants, the finest blocks of all | cine; not used here, too few fonts have them |

### Which characters

ASCII, the box, block and Braille characters are in every usual font. Sextants
and wedges (U+1FB00 and on) are not. They are used when the terminal is known
to draw them by itself (kitty, Ghostty, foot, WezTerm, Contour, newer GNOME
terminals, Windows Terminal). Everywhere else Mosaic uses quarter blocks, with
steps in the slopes and nothing missing. `--font-test` shows a hill that is
smooth if the font has them, and `--mosaic on` or `off` decides.

## The parts

`t` turns through the techniques of a part, `i` tells in one line what is seen
and why. The first technique is the one the demo runs with.

### Titles (Skaven's opening; names over a horizon)

- **In 1993:** quiet. Names come and go, a moonlit land slides by.
- **Now:** every big name is built of its own letters, a P of P's. The land is
  Mosaic, every star a character placed high or low in its cell.
- **Why:** this part is letters, and letters are what a terminal has.
- **Lost and gained:** the soft edges of the original type are gone. The part
  now says from the first minute what this demo is made of.
- **80x24:** letters need six rows to be read. Wide names do not get them here
  and stand in plain type. **Large:** the names become solid and very clear.
- **Others on t:** plain type only, the most beautiful at any size and the more
  modest; blocks.
- The land was characters by weight at first. The picture is dark and soft, and
  the characters were louder than its hills: it looked like noise. Mosaic
  follows the slopes. The picture's grain is taken out, and its light and
  shadow are set further apart, or the terminal would lose them. Without colour
  the land is still characters.
- The land scrolls by whole cells, as text scrolls, so its slopes keep their
  form.

### Ships

- **In 1993:** polygons, lit and fast, over the same land.
- **Now:** wedges cut the ships out of the sky, characters by weight give the
  hull its light.
- **Why:** a ship is an edge first. A ship is thirty cells wide, and a contour
  of letters is too rough at that size.
- **Lost and gained:** less smooth than blocks inside the hull. The ships and
  the land are now clearly two materials.
- **80x24:** the hull keeps only a few characters. **Large:** very good.
- **Others on t:** characters only, by form, which is what we tried first: nice
  as a still, muddled in motion. Mosaic alone, the sharpest ship of all.
  Blocks.

### Explosion and title picture

- **In 1993:** a film of a blast that ends in white, and the demon logo.
- **Now:** the film is characters by weight with dither, the way of AAlib.
  The title picture is Mosaic.
- **Why:** fire is light without edges, and that is what a ramp of characters
  does best. The logo is the opposite: thin slopes and small letters. In
  characters nobody could read its name at 100x30, so it stays in blocks, with
  wedges on the slopes. Here blocks were clearly better.
- **Lost and gained:** the blast has fewer shades and more grit.
- **80x24:** both work. **Large:** the logo is nearly the original.
- **Others on t:** no colour at all, the way BB did it, the title as black on
  white print; Mosaic; blocks.
- The film shows the land as well. Where it is only land it stays Mosaic, as in
  the parts before; only fire and smoke are characters, so the blast breaks
  into the picture.

### Glass bodies

- **In 1993:** solids you can see through, first bouncing, then one inside the
  other.
- **Now:** a cell has two layers, so has glass. The front pane is the letter,
  what lies behind is the paper, and both keep their own colour. The edges are
  lines of Braille dots. A letter covers little of its cell, so the paper gets
  a tint of the front too, or a clear body would vanish before a red one.
- **Why:** the original mixed the colours of front and back into one. Ink and
  paper mix in the eye.
- **Lost and gained:** the blocks show the mixed colours more richly. The
  letters show better which pane is in front.
- **80x24:** good. **Large:** very good, the lines get fine.
- **Others on t:** only the edges, front and back, in Braille; Mosaic; blocks.

### Dot tunnel

- **In 1993:** rings of dots along a curve.
- **Now:** Braille, as before.
- **Why:** the dot is the subject, and Braille is made of dots.
- **Lost and gained:** nothing changed. It was right.
- **80x24:** the middle fills up. **Large:** excellent.
- **Others on t:** one character for each dot, from `.` far away to `O` up
  close. It shows the depth and loses the density.

### Circles

- **In 1993:** one set of rings, then two that lie over each other and make
  patterns.
- **Now:** one set of rings is the paper, in blue. The other is the ink on it,
  in characters by form: `( ) - / \`. Where the second set lies, the paper
  turns warm too.
- **Why:** the pattern comes from two layers, and a cell has two.
- **Lost and gained:** the grey steps inside a ring are few. Both sets can be
  followed by eye while they cross, which the original's sum does not allow.
- **80x24:** the rings are drawn up to 1.4 times as wide, or cells would be
  too few for them. **Large:** the original's size, and the patterns appear as
  they should.
- **Others on t:** the sum of both in five characters by weight, which looks
  printed; Mosaic, the sharpest rings; blocks.
- Ink alone was not enough: a letter covers too little of its cell to show a
  ring. The warm paper was added after looking at it.
- Movement, colours, the flash and the swing of the second set are the
  original's. The rings are not its two pictures but the formula they follow,
  found by measuring.

### Bars and troll

- **In 1993:** white falls away in four columns on the beat, bars turn and
  leave echoes, and a picture of a troll slides in, shakes and is switched off
  like a television.
- **Now:** the bars are `│ ─ ╱ ╲` by their direction, crossings are `█`. The
  troll is AAlib, by form and weight, and comes out of noise. The line that is
  left of it is `─`, the dot `*`, then `+`, then `·`.
- **Why:** a bar is a line, and the terminal has line characters. A picture
  shown for its own sake is what AAlib was made for.
- **Lost and gained:** there are only four directions of line, so slopes jump
  from one to the next; the paper keeps the true edge. The beat got sharper.
- **80x24:** bars very good, the troll coarse but clear. **Large:** both very
  good.
- **Others on t:** the four shades; Mosaic, the troll at its finest; blocks.
- The noise is ours. The original slides the picture in and nothing more.

### Forest scroller

- **In 1993:** a text bends over a hill behind leaves.
- **Now:** every letter is built of itself, an A of A's, and bends over the
  hill exactly as in 1993, behind the leaves. The hill is `. - ~ : = +` by
  weight, the leaves are `% & * "` in greens.
- **Why:** the text is text, and this way it can be read twice.
- **What changed from the plan:** the letters were to climb by rows and not to
  bend. But on this hill a letter is a third of the screen high, so even at
  80x24 it has cells enough to be built, and the bend is the whole effect.
- **Lost and gained:** letters behind much foliage lose more than in blocks.
  The rest names itself.
- **80x24:** two or three letters at a time, readable once one knows the text.
  **Large:** clear.
- **Others on t:** the plan, a line of plain type with one cell for a letter
  that climbs the ridge by rows, again and again because it is so short:
  charming and quiet; Mosaic, nearest to the original; blocks.

### Lens

- **In 1993:** a glass ball bounces over a picture and enlarges it.
- **Now:** the picture is characters by weight. In the ball the same
  characters are large, drawn in Mosaic and bent by the glass.
- **Why:** a lens shows what a picture is made of, here characters.
- **Lost and gained:** the face cannot be recognized through the glass any
  more. In exchange the joke explains itself at first sight.
- **80x24:** three by two whole letters in the ball, just enough. **Large:**
  very good, the letters bend visibly.
- **Others on t:** characters only, the glass as a change of colour; Mosaic,
  where the face does grow in the glass; blocks.
- The path of the ball, its shape and its colours are the original's data. The
  letters fade out towards the rim, where they would be too narrow to read.

### Rotozoomer

- **In 1993:** the same picture turns and zooms.
- **Now:** Mosaic from afar. As it comes close, the dots of the picture turn
  into letters, which grow and turn with it until one fills many cells.
- **Why:** BB zooms into letters too; here the zoom is the effect itself. It
  also takes up what the lens has just said.
- **Lost and gained:** close up the picture gets darker between its letters.
  The original shows square dots there.
- **80x24:** very good. **Large:** very good. Smaller pieces of the picture
  become letters there, so that they come out at the same distance.
- **Others on t:** characters by weight that stand while the picture turns
  below them; Mosaic alone; blocks.

### Plasma

- **In 1993:** two plasmas, on alternate pixels, 80 columns wide, so that the
  eye adds them up. New colours with the music.
- **Now:** one plasma is the paper, the other is the letters that flow over it.
  Each set of colours has its own set of characters.
- **Why:** it is the same trick. Two pictures in one place, and the eye adds.
  And 80 columns is what the original had.
- **Lost and gained:** darker than blocks, and richer: both waves can be
  followed.
- **80x24:** good. **Large:** very good.
- **Others on t:** the sum of both in the four shades `░▒▓█` with ordered
  dither; blocks.

### Plasma cube

- **In 1993:** a cube that turns, with plasma on its sides.
- **Now:** every side has an alphabet: digits, signs, small letters, brackets,
  line characters or capitals, ordered by weight.
- **Why:** as the cube turns you can tell the sides apart, even without colour.
- **Lost and gained:** the light of the plasma is a little lower. The cube is
  now an object made of type.
- **80x24:** good. **Large:** very good.
- **Others on t:** the four shades; Mosaic; blocks.

### Vector balls

- **In 1993:** 512 dots fall, dance and form shapes over a floor, with
  shadows.
- **Now:** every ball is a few Braille dots, light when near. The shadows are
  dim shades `░` on the paper of the floor. The dance is worked out step by
  step from the original's own random numbers and tables.
- **Why:** the dot is the subject, as in the tunnel. A shadow must be another
  material to be seen as one.
- **Lost and gained:** shadows are as coarse as a cell, and the floor is a
  little lighter than it was, or they would not show. The dance is complete.
- **80x24:** good, a ball is one dot. **Large:** very good, balls get a body.
- **Others on t:** a character for each ball, from `.` far away to `o` up
  close; blocks, with the sharpest shadows.
- One step of the dance for each picture of the PC's screen is a guess: the
  original went as fast as the PC could, up to that.

### Mirror balls

- **In 1993:** a burning sword flies over water, and two glass balls mirror
  it. We first took it for a text; the data shows a picture. Every pixel's ray
  was traced beforehand, and those tables are used here.
- **Now:** each material has its own characters by weight: waves are `- ~ =`,
  glass is `c o 0`, fire is `^ * %` and steel is `| ! H #`.
- **Why:** a mirror shows what it mirrors. The sword keeps its characters in
  the balls, so its image there is known at once, even without colour.
- **Lost and gained:** fine drawing on the sword is gone. Water, glass, fire
  and steel can be told apart.
- **80x24:** the upper ball's image is only a few cells. **Large:** very good.
- **Others on t:** the sword and its images built of the word SWORD, the rest
  only paper; Mosaic, the closest to the ray tracing; blocks.
- The characters belong to the screen, so still water stands still.

### Sine field

- **In 1993:** a flight over a land of waves, drawn in columns.
- **Now:** every row of the land is a line of `_ . - ' / \`: the first four are
  one flat stroke at four heights. Near lines hide far ones, and crests are
  lines too. The land's own colour lies under them as dim paper.
- **Why:** waves are lines, and a line shows the form that even blue hides.
- **Lost and gained:** darker than the filled land; hills and valleys are
  clearer.
- **80x24:** about ten lines, good. **Large:** very good.
- **Others on t:** the land filled with characters by weight; Mosaic, the most
  beautiful still; blocks.
- Characters matched by their form gave slashes in flat places. Slope and
  height, measured in the cell, gave clean strokes.
- One step of the flight for two pictures of the PC's screen is a guess: the
  original went as fast as the PC could. The land fills wide windows.

### Jumping picture

- **In 1993:** a picture comes down, falls and bounces like jelly.
- **Now:** Mosaic. Wedges follow the bent edge.
- **Why:** the joke is in the shape of the picture. Letters hide it, which the
  other technique shows well.
- **Lost and gained:** little either way.
- **80x24:** good. **Large:** very good.
- **Others on t:** characters by form and weight, the way of AAlib; blocks.
  Without colour it is AAlib as well.

### City

- **In 1993:** a flight between houses, flat surfaces, no textures.
- **Now:** every surface is built of one character, chosen by the way it faces
  and its colour, as a wall has one kind of brick. Trees are leaves by weight.
  Wedges make the edges.
- **Why:** the surfaces are large and even, so there is room for a brick, and
  it helps to tell the walls apart in fast turns.
- **Lost and gained:** a bit darker. Walls now have a material.
- **80x24:** good, small things are blocks. **Large:** excellent.
- **Others on t:** the edges in characters too, rough and lively; Mosaic, which
  is clean and the best drawing of the ship; blocks.
- The bricks belong to the screen, not to the wall: they do not slide along
  with it. If they did, every character would change in every picture.

### End logo

- **In 1993:** the Future Crew logo, two rings, out of white and into black.
- **Now:** Mosaic. As it fades, cell after cell turns into a character.
- **Why:** a logo must be exact, as the title showed. In characters its name
  cannot be read at 100x30.
- **Lost and gained:** little either way.
- **80x24:** readable. **Large:** nearly the original.
- **Others on t:** characters by form and weight all the way; blocks.

### Credits

- **In 1993:** 21 small pictures of the parts, each over the names of those who
  made it. The pictures slide in from the right, the text comes from below.
- **Now:** a portrait in characters by weight, and beside it the jobs and names
  in plain type, typed out. A drawing on white paper is printed on it.
- **Why:** that is a bow to the life stories in BB.
- **Lost and gained:** the pictures get coarse; the names get clear. The
  portraits slide by whole cells and keep their characters.
- **80x24:** pictures of 50 by 19 cells, coarse. **Large:** good.
- **Others on t:** Mosaic pictures over the names, placed as in 1993. In
  windows too narrow for both, the names are below as well.
- By form as well as weight was tried first: in pictures this small every cell
  has an edge, and faces turned into heaps of letters.
- Pictures and names are those of the released program. The ones beside the
  source are older, with a placeholder for a missing picture.

### End scroller

- **In 1993:** thanks and greetings roll up for three minutes.
- **Now:** plain type, two rows for a line, headings brighter.
- **Why:** the terminal's own way to scroll, after all the tricks.
- **Lost and gained:** the original's type is gone, and it moves by rows, not
  by pixels; reading is better.
- **80x24:** perfect. **Large:** a narrow column in the middle.
- **Others on t:** the name of the demo and of each greeter built of its own
  letters, as in the titles.
- The source moves the text every second picture, which takes over six minutes,
  twice as long as the music. Every picture, it ends with the music, so
  that is what we do.

### Hidden part

- **In 1993:** stars and a text for those who find it. The sky is 64 pictures
  in a ring, to which stars are only ever added; the lower half is the upper
  one, later and upside down.
- **Now:** the same ring in Braille, with `+` and `*` for the closest stars. The
  words are plain type in a dark place among the stars, and come up from below
  line by line.
- **Why:** as in the titles, so that the end meets the beginning.
- **Lost and gained:** the stars no longer shine through the words, which can be
  read for it. Small windows get fewer stars, so that the late sky does not
  fill every dot.
- **80x24:** good. **Large:** good.
- **Others on t:** far fewer stars and a character for each.
- It is hidden no more: it plays by itself after the scroller, with its own
  music, before the end card.

### End card (ours, not in the original)

- **Now:** as the titles. **80x24:** plain type.

## The palette at a glance

| Technique | Parts |
| --- | --- |
| Letters built of letters, plain type | Titles, End, Forest scroller, End scroller, Credits |
| Characters drawn large | Lens, Rotozoomer |
| Characters by weight | Lens, Explosion, trees, Bars and troll, Credits |
| Two layers, ink and paper | Glass bodies, Plasma, Circles |
| Sets of characters as material | Plasma cube, City, Plasma, Forest scroller, Mirror balls |
| Braille | Dot tunnel, glass edges, Vector balls, Hidden part |
| Line characters | Bars, Sine field |
| Mosaic | title picture, the land in Titles and Ships, edges of Ships and City, Jumping picture, End logo, Rotozoomer |
