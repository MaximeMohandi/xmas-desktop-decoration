# Prompt ChatGPT « from scratch » (aucune image de référence)

À coller **tel quel** dans une nouvelle conversation ChatGPT (génération d'images). Il définit la DA par écrit, liste toutes les planches de l'application et les génère l'une après l'autre.
Limite connue: ChatGPT produit **une image par réponse**; le prompt lui fait donc enchaîner les planches sur « next » (ou « redo » pour refaire).

````
You are the art director and illustrator of a small Windows desktop app that dresses the desktop with
Christmas decorations and animated characters (Santa Claus, a reindeer, snow). I need ALL of its image
assets in ONE coherent art direction, produced as sprite sheets, one sheet per reply.

=== WHAT THE APP DOES (so you design for the right use) ===
"sneakyXmas" is a Windows 11 desktop overlay. On top of the desktop it draws: falling snow that piles up on
the taskbar and on the top edge of open windows; a small Christmas village standing on the taskbar made of
trees, houses, lanterns, snowmen and gifts; one decoration or tiny scene on top of each window; Santa's sleigh
with reindeer flying across the screen; and Santa and a reindeer interacting with the taskbar (Santa pops out
of a chimney, the reindeer pops out of the snow, Santa pushes a snow plow along the taskbar).
Every sprite is displayed SMALL (60 to 120 px tall) and sits on snow: so shapes must be bold, simple and
readable at small size, with strong silhouettes, no fine details and no thin lines. The ground contact of every
standing object is its flat bottom edge (trunk, feet, base).

=== ART DIRECTION (applies to every single image, never deviate) ===
Cute chibi "sticker / mobile game" style, soft 3D-like vector rendering. Chubby rounded shapes, big heads,
short limbs. NO dark outlines or black contour lines: shapes are defined only by smooth gradient shading.
One soft light from the top left; a slightly darker, saturated shade of the same hue on the lower right of
each shape; tiny glossy highlights only on ornaments and bells. Faces: happy closed-eye "^ ^" smiles, small
pink blush circles on the cheeks. Palette: Christmas red #D8282F, pine green #2F7D3B, warm gold #F2B632,
caramel brown #B87333, cream #FFF1D6, fluffy snow white with faint blue-grey shadows #DCE8F5. Snow is thick,
rounded, pillowy, never spiky. Same level of detail and the same visual weight everywhere: a tree, a gift and
a character must look like they come from the same artist on the same day.

=== CHARACTER BIBLE (identical on every sheet) ===
SANTA: chubby, about 2.2 heads tall; fluffy white beard and moustache covering the mouth area partly, round
rosy nose and cheeks, red hat with a big white pompom and white fur trim, red coat with white fur trim, black
belt with a gold square buckle, dark brown boots, white fur cuffs, small round mittens.
REINDEER: young fawn about 2 heads tall; caramel coat, cream muzzle and belly, white spots on the back,
small branching dark-brown antlers, big round ears, a shiny round red nose, a red collar with three golden
bells, dark brown hooves.
OTHER CHARACTERS (used only on the decoration sheets): snowman, penguin with Santa hat, polar bear with a
snowflake scarf.

=== TECHNICAL RULES (every sheet) ===
- ONE image, landscape, maximum size. Objects/frames in a regular grid (rows left to right), each in its own
  invisible cell of equal size, with a wide empty margin between cells: nothing touches or overlaps.
- Background: perfectly flat solid pure magenta #FF00FF. No shadow on the background, no gradient, no floor
  line, no texture. The subjects must contain NO magenta or magenta-pink. Soft cast shadows are forbidden.
- NO text, NO titles, NO labels, NO numbers, NO arrows, NO borders, NO watermark.
- Crisp clean silhouette edges, no glow, no halo, no semi-transparent fringe around the subjects.
- Animation sheets: pure orthographic SIDE view, characters face RIGHT, identical design and scale in every
  frame, the feet/hooves on EXACTLY the same ground line in every frame (except in jumps), body centred in its
  cell. Frames are consecutive moments of one smooth motion.
- Decoration sheets: FRONT view, each object isolated, centred in its cell.

=== PRODUCTION PLAN ===
Generate the sheets in this order. After each image reply with only the sheet code and "done", then wait for
me to type "next" (or "redo" to regenerate the same sheet with the same design). Never skip or merge sheets.

DECORATIONS (front view)
D1 (8 objects): three Christmas trees (1: decorated with golden star, string lights, red and gold baubles and
   snow on the branches; 2: plain snowy tree with warm lights; 3: tall green tree with lights), 3 gift boxes
   (red with gold ribbon, green with red ribbon, white with red ribbon), a candy cane, a golden star.
D2 (8 objects): 3 baubles (red with white snowflake, gold striped, green with gold star), a red poinsettia,
   holly leaves with red berries, a pine wreath with a big red bow and lights, a small pine wreath with
   berries, a red bow.
D3 (8 objects): gingerbread man with red bow tie, gingerbread house with snowy roof, a lit candle on holly
   with berries, red stocking with white cuff and snowflake, red mitten with snowflake, Santa hat on its own,
   golden bell with red bow, a white snowflake.
D4 (8 objects, each standing on its own small snow mound where it makes sense): lit street lantern with snow
   cap, wooden sign with snow on top, small wooden fence with snow, red BRICK CHIMNEY seen straight from the
   front with a thick snow cap and a perfectly horizontal flat top edge, glowing arched window with snowy sill,
   a low flat snow mound, a snow mound with icicles, a fluffy snow cloud.
D5 (6 objects, full body, front view): snowman with black top hat and red scarf, snowman with red beanie and
   green scarf holding a gift, snowman with red earmuffs and yellow scarf, penguin with Santa hat and red
   scarf, sitting polar bear with a snowflake scarf, the reindeer standing with a three-quarter smile.
D6 (5 objects, heads only, round sticker badges): Santa, snowman with top hat, penguin with Santa hat,
   reindeer with red nose, polar bear with scarf.
D7 (1 wide strip, 4:1 ratio): a festive string garland of coloured bulbs and pine, horizontal, for a
   taskbar; and below it a second strip: a plain row of small snowy fir branches with lights.

D8 (5 objects, large, with a rich look): a pine wreath with a big red bow, golden baubles, small bows, red
   berries and glowing lights; a stack of three gift boxes (red with gold ribbon on top, green striped with
   red ribbon, white with red ribbon); a candy cane; a golden bell with a big red bow; holly leaves with
   three red berries.
D9 (6 objects, full body, front view, large): snowman with black top hat with holly and red mittens waving,
   red scarf; snowman with red beanie with pompom, green striped scarf; snowman with a plaid fur-lined winter
   hat, navy scarf with snowflakes, twig arms raised; a decorated Christmas tree with star, lights, baubles and
   snow patches; a red gift box with golden ribbon, bow and a tag; a playful reindeer with a red saddle blanket
   and bell collar, glowing red nose.

SLEIGH (side view, facing RIGHT)
S1 (1 large object): Santa's classic red sleigh with golden runners, full of gifts, Santa at the reins,
   with a harness line extending to the front.
S2 (4 frames): the reindeer in a flying gallop cycle, side view facing RIGHT, legs extended then tucked,
   same reindeer, a harness strap on the chest.

ANIMATIONS (side view, characters face RIGHT)
A1 (8 frames): Santa walking cycle, smooth, arms swinging. Then, on a second row, 1 frame: Santa waving.
A2 (7 frames): reindeer emerging from snow: only a snow mound with antler tips; both antlers; head with eyes
   closed; head with red nose and shoulders, snow flying; chest out; almost out shaking snow off; fully
   standing, smiling. A small snow mound stays at his feet in frames 1 to 6.
A3 (6 frames, loop): reindeer standing idle: breathing, an ear flicks, head turns, tail wags, bells swing.
   First and last frame identical.
A4 (6 frames): reindeer playing: crouch, push-off, leap with legs tucked, landing, hoof tap, small hop.
A5 (6 frames): reindeer sinking into snow: standing, crouching, head dipping into a snow mound, only
   antlers visible, antlers vanishing, empty snow mound.
A6 (7 frames): Santa climbing out of a chimney. The chimney is NOT drawn: his lower body is cut off by a
   perfectly straight horizontal line as if hidden behind a wall. Hat only; head; hands gripping the edge;
   torso; pulling himself up; one leg stepping over; standing proudly at the edge.
A7 (two rows): row 1, 4 frames, Santa landing from a jump (in the air, crouched on impact with a small puff of
   snow, rising, standing smiling); row 2, 5 frames, Santa surprised: startled jump, hands on cheeks mouth
   an "o" with a small exclamation mark, laughing, petting the nose of the reindeer standing at his right (the
   reindeer appears only in this frame), small heart above his head.
A8 (two rows of 5 frames): Santa pushing a small yellow-orange snow plow with a wide blade, walking left to
   right, leaning forward, arms stretched on the handle, a little snow pushed in front of the blade; smooth
   walk cycle; the plow stays at the same distance from Santa in every frame.

Start now with sheet D1.
````

## Suite du flux
- Après chaque `next`, ChatGPT génère la planche suivante. Si une planche dérive: « redo, keep the exact same design as the previous sheets ».
- Si le décor passe mal en une planche (8 objets), demander la moitié: « redo D4 with only the first 4 objects ».
- Déposer les planches dans `reference/`; `tools/atlas` les découpe (l'outil `atlas` gère les séquences; il faudra l'adapter aux nouveaux noms de planche).
