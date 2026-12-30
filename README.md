# Second Reality

Future Crew's PC demo from 1993, played in the terminal: ships over a moonlit
horizon, an explosion, glass bodies, a tunnel of dots, crossing circles, a text
that climbs a hill, a lens, plasma and a flight through a city, in time with
the original music.

All of it is drawn live from the original's formulas, data and timing, in the
original's order. The table below says which parts are in.

This is the version made of text: every part has a way of its own to be made
of characters, in the spirit of BB and cacademo. DESIGN.md says which and why.
Press `t` to see a part in another technique and `i` to read what you see.

![City, the first version and this one](screenshots/8-city.png)

![Lens in its four techniques](screenshots/techniques-lens.png)

## The demo

It was first called *Unreal ][ - The 2nd Reality*, after Future Crew's own
*Unreal*. The Finnish group showed it at the Assembly party on 30 July 1993,
where it won the PC demo competition, and released it to everyone that October.
It became one of the best-loved PC demos of its time: in 1999 the readers of
Slashdot put it among their top 10 hacks of all time. For its 20th birthday, in
August 2013, Future Crew gave its source and data to the public domain.

## Start

    ./play.sh

It needs Rust and a terminal of at least 80 by 24 characters; a larger window
shows more detail. Full colour is used when the terminal reports it, otherwise
256 colours; `--colours none` or `NO_COLOR` plays it in dim, normal and bold.
`--help` lists the options.

Some edges use wedges and sextants, which not every font has. They are used
when the terminal is known to draw them; `--font-test` shows a hill that is
smooth if yours does, and `--mosaic on` or `--mosaic off` decides. Without
them quarter blocks take their place.

| Key | |
| --- | --- |
| space | pause |
| left, right | other part |
| Tab | list of parts |
| a number | start the part with that number in the list; `1` waits a moment for a second digit, Enter saves the wait |
| t | the next technique for this part |
| i | one line on what it is made of, and why; again to hide it |
| m | sound on or off |
| q | quit |

`RUST_LOG=debug` writes a log to standard error, or to `second-reality.log` in
the folder for temporary files.

## All parts of the original

In the order of the demo, with roughly the length each has there. Names in bold
are in. The last column is an estimate, and for the parts that are in, what the
pictures show.

| Part | Length | What it is | In blocks, the first version | Work | Look |
| --- | --- | --- | --- | --- | --- |
| **Titles** | 94 s | Names over a scrolling horizon | Blocks, every star one block | in | good, text large in small windows |
| **Ships** | 10 s | Polygon ships fly over | Blocks | in | good |
| **Explosion and title** | 11 s | A film of a blast, then the logo | Blocks | in | very good |
| **Glass bodies** | 37 s | See-through solids bounce and grow | Blocks | in | very good |
| **Dot tunnel** | 15 s | Rings of dots along a curve | Braille | in | very good |
| **Circles** | 19 s | Two sets of rings make patterns | not in it | in | very good, wider rings in small windows |
| **Bars and troll** | 44 s | Turning bars to the beat, then a picture | not in it | in | bars very good, picture good |
| **Forest scroller** | 29 s | A text bends over leafy hills | not in it | in | good, letters easier to read in large windows |
| **Lens** | 17 s | A glass ball bounces over a picture | not in it | in | very good, few letters in the glass at 80x24 |
| **Rotozoomer** | 30 s | The picture turns and zooms | not in it | in | very good |
| **Plasma** | 37 s | Flowing colours that drop away | Blocks | in | very good, bands in 256 colours |
| **Plasma cube** | 29 s | A cube with plasma on its sides | Blocks | in | very good |
| Vector balls | 37 s | 512 dots fall, dance and form shapes | Braille with blocks for shadows | medium | good |
| Mirror balls | 30 s | A text mirrored in balls over water | Blocks | medium | needs a large window |
| Sine field | 30 s | A landscape of waves | Blocks | medium | very good |
| **Jumping picture** | 11 s | A picture bounces like jelly | not in it | in | very good |
| **City** | 56 s | A ship flies through a city | Blocks | in | very good |
| End logo | 8 s | The Future Crew logo | Blocks | easy | good |
| Credits | 100 s | 21 small pictures with names | Blocks and plain text | medium | good |
| End scroller | 3 min | Greetings and thanks | Plain text | easy | good |
| Hidden part | open | Stars and a text | Braille and plain text | easy | good |

What differs from the original: a title card with a company's logo is left out
and the screen stays black there; long lines of the titles are broken, and
their letters are larger, in small windows; the plasma shows three of its four
colour sets, because the fourth has no time before the cube's music; the rings
of the circles are wider in small windows; the music of the jumping picture
ends a little before the picture does; a card with name and year ends the show.

## Credits

Second Reality by Future Crew, 1993. Code: Psi, Trug and Wildfire. Music:
Purple Motion and Skaven. Graphics: Marvel and Pixel. Additional design: Abyss
and Gore.

Future Crew dedicated the demo's source and data to the public domain in 2013
(https://github.com/mtuomi/SecondReality). Everything in `data` comes from
there; its text is in `data/UNLICENSE`. The program in `src` is new, and it is
given to the public domain in the same way: see `LICENSE`.

`tools/convert.py <original's folder> data` makes the data files from the
original's source. `tools/try.py` runs the program in a pseudo terminal and
checks it without sound. `tools/glyphs.py` measures the characters in usual
fonts, and `tools/screenshots.py` draws the comparisons.
