# Prompts ChatGPT (autonomes) pour générer les sprites

Les prompts ci-dessous ne référencent aucun fichier: ils se collent tels quels dans ChatGPT. Les images de référence doivent être **téléversées à la main** dans la conversation.

## Méthode
1. **Une seule conversation** pour tout (ChatGPT garde ainsi les personnages en mémoire). Téléverser d'abord les 2 images de référence du dépôt (`reference/Santa and Reindeer Sprite Atlas.png`, `reference/Cheerful Winter Character Parade-1.png`), puis coller le **prompt 0**.
2. Une **planche par prompt**, 4 à 8 images maximum (ChatGPT ne sort que ~1536×1024: au-delà, les images deviennent minuscules et incohérentes).
3. Si une planche dérive: « Regenerate keeping the EXACT same Santa/reindeer design as the first reference sheet » + joindre la meilleure planche obtenue.
4. Récupérer les planches et les déposer dans `reference/`; `tools/atlas` les découpe.

## Prompt 0 — style (à envoyer une fois, avec les 2 images jointes)
```
These attached images define the art direction for a set of Christmas game sprites. Study them and
remember the style for every image I ask for next, in this conversation:
- Cute chibi sticker style, soft 3D-like vector rendering, chubby rounded shapes, big heads.
- NO dark outlines: shapes are defined by soft gradient shading only; soft light from the top left.
- Happy closed-eye "^ ^" smiles, small pink blush on the cheeks.
- Warm saturated palette: Christmas red, pine green, gold, caramel brown, fluffy snow white with
  faint blue-grey shadows.
- Santa: chubby, fluffy white beard, red hat with white pompom, black belt with gold buckle, dark
  brown boots. Reindeer: young caramel fawn, cream muzzle, white spots, small antlers, shiny red
  nose, red collar with three golden bells.
Do not generate anything yet. Reply only "style memorized".
```

## Règles communes (à ajouter à la fin de CHAQUE prompt de planche)
```
Rules: ONE image, landscape, frames in a single row left to right, each frame in its own invisible
cell of equal size with a wide empty gap between frames (nothing touches or overlaps). Flat solid
pure magenta #FF00FF background with no shadow, gradient, floor line or texture, and no magenta on
the subjects. No text, no labels, no numbers, no borders. Same character design, same scale, pure
side view (no perspective), same ground line for every frame (feet at the same height except
during jumps), characters face RIGHT. Clean crisp edges, no glow or halo around the silhouette.
```

## Planches d'animation (copier un bloc puis ajouter les règles communes)

**deer_emerge** (7 images)
```
Sprite sheet "reindeer emerging from the snow", 7 frames, same reindeer as the reference: 1) only a
small snow mound with the tips of two antlers, 2) antlers fully visible above the mound, 3) head
with eyes closed popping out, 4) head with red nose and shoulders, snow flying off, 5) chest out,
6) almost out, shaking snow off, 7) standing fully, smiling. A small snow mound stays at the
reindeer's feet in frames 1 to 6.
```
**deer_idle** (6 images, boucle)
```
Sprite sheet "reindeer idle loop", 6 frames, same reindeer standing in side view: tiny smooth
variations: breathing, one ear flicking, head turning slightly, tail wagging, bells swinging. First
and last frames identical so it loops.
```
**deer_play** (6 images)
```
Sprite sheet "reindeer playing", 6 frames, same reindeer in side view: crouch, push-off, mid-air
leap with legs tucked, landing, tapping a hoof, small happy hop in place.
```
**deer_leave** (6 images)
```
Sprite sheet "reindeer sinking into the snow", 6 frames, same reindeer: standing, crouching, head
dipping into a snow mound, only the antlers visible, antlers disappearing, empty snow mound.
```
**santa_chimney_out** (7 images)
```
Sprite sheet "Santa climbing out of a chimney", 7 frames, same Santa, side view. The chimney is NOT
drawn: the lower body is cut off by a perfectly straight horizontal line as if hidden behind a
wall. 1) only the hat pompom and hat, 2) head, 3) hands gripping the edge, 4) torso, 5) pulling
himself up, 6) one leg stepping over, 7) standing proudly at the edge.
```
**santa_land + surprised** (9 images, deux rangées)
```
Sprite sheet in two rows, same Santa, side view. Row 1, "landing" (4 frames): jumping down, crouched
on impact with a small puff of snow, rising, standing smiling. Row 2, "surprised" (5 frames): startled
jump, hands on cheeks mouth in an "o" with a small exclamation mark, laughing, petting the nose of a
reindeer standing at his right (reindeer only in this frame), a small heart above his head.
```
**santa_push** (10 images, deux rangées de 5)
```
Sprite sheet "Santa pushing a small snow plow", 10 frames in two rows of 5, same Santa walking left
to right, leaning forward, arms stretched on the handle of a small yellow-orange snow plow with a wide
blade, a little snow pushed in front of the blade. Smooth 10-frame walk cycle, the plow stays at the
same distance from Santa in every frame, same ground line.
```

## Planches de décoration (pour harmoniser; copier un bloc puis ajouter les règles communes)
```
Sheet of 8 separate objects, front view, same chibi sticker style as the reference, each object
isolated: 3 Christmas trees (decorated with star, lights and red/gold baubles; plain snowy; tall snowy,
brown trunk visible), 3 gift boxes (red/gold, green/red, white/red), candy cane, red stocking.
```
```
Sheet of 8 separate snowy objects, front view, each standing on its own small snow mound: lit lantern,
wooden sign, wooden fence, red brick chimney with snow on top (straight horizontal top edge), glowing
window, gingerbread house, gingerbread man, holly with berries.
```
```
Sheet of 6 standing characters like the reference parade: snowman with top hat, snowman with red beanie
holding a gift, snowman with earmuffs, penguin with Santa hat, sitting polar bear with snowflake scarf,
reindeer.
```
Pour ces planches de décoration (vue de face, 6 à 8 objets), les « règles communes » restent valables sauf «pure side view» et «characters face RIGHT».
