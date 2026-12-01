# Planches d'images: nommage et état

Source de vérité du suivi des planches générées (ChatGPT, voir `prompt-chatgpt-oneshot.md`). Les images sources sont dans `reference/` (ignoré par git, donc **local**). Les anciennes références sont dans `reference/old_ref/`.

États: `à générer` → `générée` → `découpée` → `intégrée` → `validée` (à l'écran, par l'utilisateur).
Convention de nom: `<catégorie>_<sujet>[_vN].png` (`deco_` objets de décor, `char_` personnages, `sleigh_` traîneau, `santa_`/`deer_` animations). `_vN` = variantes générées d'une même planche, à départager.

| Code | Fichier (`reference/`) | Contenu | État | Assets visés |
|---|---|---|---|---|
| D1 | `deco_trees_gifts.png` | 3 sapins, 3 cadeaux, canne, étoile | intégrée | `tree_*`, `ico_*` |
| D2 | `deco_ornaments.png` | boules, poinsettia, houx, couronnes, nœud | intégrée | `ico_*` |
| D3 | `deco_sweets_gear.png` | pain d'épices, bougie, chaussette, moufle, bonnet, cloche, flocon | intégrée | `ico_*` |
| D4 | `deco_village_snow.png` | lanterne, enseigne, clôture, cheminée, fenêtre, monticules | intégrée | `ico_*` (dont `ico_39` cheminée) |
| D5 | `char_standing_v1.png`, `char_standing_v2_snow_mounds.png`, `char_standing_v3.png` | 3 bonhommes, pingouin, ours, renne (v2: sur un monticule de neige; v1: ours à écharpe bleue, v3: écharpe rouge) | intégrée (variante v1; v2 et v3 en réserve) | `ch_p*` |
| D6 | `char_heads_v1.png`, `char_heads_v2.png`, `char_heads_v3.png` | 5 têtes (père Noël, bonhomme, pingouin, renne, ours) | intégrée (variante v1; v2 et v3 en réserve) | `ico_*` |
| D7 | `deco_garland_strips.png` | 2 guirlandes (colorée avec nœuds, simple avec lumières) | générée, **non utilisée** (guirlande de barre retirée: incompatible avec les Éruptions) | — |
| D8 | `deco_wreath_gifts.png` | couronne enneigée avec lumières, pile de 5 cadeaux. **Incomplète**: manquent canne en sucre, cloche, houx | intégrée (partielle, voir notes) | `wr_*` |
| D9 | `char_snowmen_pair.png` | 2 bonhommes seulement (haut-de-forme + mini sapin; bonnet de Noël + cadeau), sur monticule. **Incomplète**: manquent le 3e bonhomme, le sapin, le cadeau seul et le renne | intégrée (partielle, voir notes) | `ch_s*` |
| S1 | `sleigh_santa.png` | traîneau avec le père Noël | intégrée | `sleigh` |
| S2 | `sleigh_deer_gallop.png` | galop du renne, 4 images | intégrée | `reindeer_1..4` |
| A1 | `santa_walk.png` | marche (8 images) + salut | intégrée | `santa_walk_*`, `santa_wave` |
| A2 | `deer_emerge.png` | renne sort de la neige (7 images) | intégrée | `deer_emerge_*` |
| A3 | `deer_idle.png` | renne au repos (6 images, variations très faibles entre images) | intégrée | `deer_idle_*` |
| A4 | `deer_play.png` | renne joue (6 images, un seul bond) | intégrée | `deer_play_*` |
| A5 | `deer_leave.png` | renne s'enfonce dans la neige (6 images) | intégrée | `deer_leave_*` |
| A6 | `santa_chimney_out.png` | père Noël sort de la cheminée (7 images, coupé net en bas) | intégrée | `santa_chimney_out_*` |
| A7 | `santa_land_surprised.png` | atterrissage (4) + surprise et caresse du renne (5) | intégrée | `santa_land_*`, `santa_surprised_*` |
| A8 | `santa_push.png` | père Noël pousse un chasse-neige à moteur (10 images, 2 rangées de 5) | intégrée | `santa_push_*` |
| — | `overview_all_sheets.png` | vue d'ensemble de toutes les planches D/S/A en un seul visuel (basse définition, sert de contrôle de cohérence) | référence | — |

## Intégration (outil `tools/atlas`, voir CLAUDE.md)
- Toutes les planches ci-dessus sont découpées par `tools/atlas` (fond magenta détouré, despill) vers `assets/` sous les noms existants: `ico_NN`, `tree_N`, `ch_p1-6`, `ch_s1-2`, `wr_1-2`, `reindeer_1-4`, `sleigh`, `santa_walk_1-8`, `santa_wave`, `garland_1-2` (nouveau) et les séquences d'Activités.
- Correspondances: D1 `tree_2`+`ico_01` (sapin à étoile), `tree_1`+`ico_02` (sapin enneigé), `tree_3`+`ico_03`, `ico_04-06` cadeaux, `ico_18` canne, `ico_16` étoile. D2 `ico_07-09` boules, `ico_10` poinsettia, `ico_11` houx, `ico_13` couronne à noeud, `ico_14` couronne à baies, `ico_15` noeud. D3 `ico_19` (+`ic_3`) pain d'épices, `ico_20` maison, `ico_21` bougie, `ico_27` chaussette, `ico_28` moufle, `ico_29` bonnet, `ico_30` cloche, `ico_17` flocon. D4 `ico_37` lanterne, `ico_36` enseigne, `ico_38` clôture, `ico_39` cheminée, `ico_40` fenêtre, `ico_31` congère, `ico_32` glaçons, `ico_33` nuage. D5 v1 `ch_p1-6`. D6 v1 `ico_22-26` (têtes père Noël, bonhomme, pingouin, renne, ours). D8 `wr_1` couronne, `wr_2` pile de cadeaux. D9 `ch_s1`, `ch_s2`.
- Restés en ancien (absents des nouvelles planches, inutilisés ou presque): `ico_12` (guirlande de lumières), `ico_34`, `ico_35` (étincelles), `ch_s3` à `ch_s6`, `wr_3` à `wr_5`, `ic_1`, `ic_2`, `ic_4`, `ic_5`.

## À faire
- Départager les variantes D5 et D6; compléter D8 (canne, cloche, houx) et D9 (3e bonhomme, sapin, cadeau, renne).
- A2 à A8 intégrées (découpe par `tools/atlas`, voir CLAUDE.md): à valider à l'écran. Notes: pas de 7e image « câlin » (supprimée); `deer_idle` à 6 images; `santa_chimney_out` rogné à la coupe nette, pixels roses de l'image 3 nettoyés (frange rosée résiduelle très légère sous la barbe); `santa_push` images 6-10 quasi identiques à 1-5; chasse-neige mesuré: lame à ~102 px de l'ancre (PNG), même échelle que le père Noël debout; renne ramené à la taille du renne de `santa_surprised_4` (plus petit que dans ses planches propres).
- Planches de décor: découpées par le même outil (mode objets).
