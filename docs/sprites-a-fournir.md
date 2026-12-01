# Sprites à fournir par l'utilisateur

L'utilisateur crée lui-même les images. Tout est fourni: atlas `reference/Santa and Reindeer Sprite Atlas.png`
(hors dépôt), découpé par `tools/atlas` (`cd tools/atlas && cargo run --release -- <atlas> ../../assets ../../src/atlas_meta.rs <dossier d'aperçus>`)
en `assets/deer_*`, `assets/santa_*` et `src/atlas_meta.rs`.

| Activité | Sprites | État |
|---|---|---|
| Chasse-neige | `santa_push_*` (10 images): le père Noël ET le chasse-neige sont dans la même image, pas de sprite séparé | fourni: atlas reference/ |
| Renne | `deer_emerge_*`, `deer_idle_*`, `deer_play_*`, `deer_leave_*` | fourni: atlas reference/ |
| Cheminée | `ico_39` pour la cheminée; `santa_chimney_out_*` et `santa_land_*` pour le père Noël | fourni: atlas reference/ |
| Père Noël surpris / interaction | `santa_surprised_*` | fourni: atlas reference/ |
