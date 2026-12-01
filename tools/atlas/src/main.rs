//! Découpe les planches d'Activités (`reference/*.png`, une planche = une séquence, fond magenta uni #FF00FF,
//! sans étiquettes) en PNG individuels `assets/<séquence>_<n>.png` et génère `src/atlas_meta.rs`.
//!
//! - détourage du fond magenta par clé chromatique (alpha progressif sur les bords) et suppression de la
//!   contamination rose/magenta des contours (despill); halos du fond (ombres, lueurs) supprimés, neige blanche translucide conservée;
//!   zones intérieures rosâtres parasites (planche de la cheminée) recolorées en rouge costume;
//! - détection des images par composantes connexes, ordonnées gauche->droite puis haut->bas; les petits débris
//!   (flocons, étincelles, cœur) sont rattachés à l'image la plus proche; nombre d'images vérifié par séquence;
//! - cadre commun par séquence (positions verticales conservées: le bas du cadre est le sol), ancre horizontale par
//!   séquence (centroïde du pelage / du costume, ou centre de la case de la planche pour les monticules et la cheminée);
//! - normalisation des échelles entre planches (le père Noël de la cheminée et le renne sont redimensionnés pour
//!   avoir la taille qu'ils ont dans les images composites père Noël + renne), puis réduction globale `BAKE` (Lanczos
//!   en alpha prémultiplié);
//! - écrit les aperçus (fond blanc en haut, fond sombre en bas, ×2) pour contrôle à l'oeil.
//!
//! Usage (depuis tools/atlas): cargo run --release -- <dossier planches> <dossier assets> <src/atlas_meta.rs> <dossier aperçus>
use image::{Rgba, RgbaImage};
use std::path::Path;

/// Réduction globale appliquée aux images écrites (les planches sont en grande définition: ~290 px pour un père Noël debout).
const BAKE: f32 = 0.5;
/// Traîneau et rennes de galop (le traîneau est dessiné à SLEIGH_K ≈ 0,42 de cette taille).
const SLEIGH_BAKE: f32 = 0.42;
const GARLAND_BAKE: f32 = 0.25;
/// Séparation père Noël / renne dans santa_surprised_4 (colonne de la planche `santa_land_surprised.png`).
const COMPOSITE_SPLIT: i32 = 1440;

#[derive(Clone, Copy, PartialEq)]
enum Anchor {
    Fur,
    Suit,
    /// Centre de la case de la planche (monticules, cheminée: l'élément ne bouge pas d'une image à l'autre).
    Slot,
    /// Comme `Slot`, mais la dernière image est ancrée sur son pelage (décalage réparti progressivement, pour que le monticule ne saute pas).
    SlotLastFur,
    /// Idem, pour la première image.
    SlotFirstFur,
    /// Bord gauche de l'image (traîneau).
    Left,
}
#[derive(Clone, Copy, PartialEq)]
enum Scale {
    Base,
    /// Père Noël de la cheminée ramené à la taille du père Noël debout de santa_land_4.
    ToSanta,
    /// Renne ramené à la taille du renne de santa_surprised_4.
    ToDeer,
}
struct SeqDef {
    name: &'static str,
    n: usize,
    anchor: Anchor,
    scale: Scale,
    /// Le bas des images est une coupe nette (cheminée): le sol est la coupe, ce qui dépasse dessous est rogné.
    clip: bool,
}
struct SheetDef {
    file: &'static str,
    rows: usize,
    /// Séquences (cadre commun, ancre) ...
    seqs: &'static [SeqDef],
    /// ... ou objets isolés (grille): pour chaque objet, les noms de fichiers (sans .png) à écrire.
    objs: &'static [&'static [&'static str]],
    /// Facteur de réduction appliqué aux images écrites.
    bake: f32,
}
const fn sheet(file: &'static str, rows: usize, seqs: &'static [SeqDef]) -> SheetDef {
    SheetDef { file, rows, seqs, objs: &[], bake: BAKE }
}
const fn objects(file: &'static str, rows: usize, objs: &'static [&'static [&'static str]], bake: f32) -> SheetDef {
    SheetDef { file, rows, seqs: &[], objs, bake }
}
const fn sq(name: &'static str, n: usize, anchor: Anchor, scale: Scale, clip: bool) -> SeqDef {
    SeqDef { name, n, anchor, scale, clip }
}
const SHEETS: [SheetDef; 19] = [
    sheet("deer_emerge.png", 1, &[sq("deer_emerge", 7, Anchor::SlotLastFur, Scale::ToDeer, false)]),
    sheet("deer_idle.png", 1, &[sq("deer_idle", 6, Anchor::Fur, Scale::ToDeer, false)]),
    sheet("deer_play.png", 1, &[sq("deer_play", 6, Anchor::Fur, Scale::ToDeer, false)]),
    sheet("deer_leave.png", 1, &[sq("deer_leave", 6, Anchor::SlotFirstFur, Scale::ToDeer, false)]),
    sheet("santa_chimney_out.png", 1, &[sq("santa_chimney_out", 7, Anchor::Slot, Scale::ToSanta, true)]),
    sheet("santa_land_surprised.png", 2, &[sq("santa_land", 4, Anchor::Suit, Scale::Base, false), sq("santa_surprised", 5, Anchor::Suit, Scale::Base, false)]),
    sheet("santa_push.png", 2, &[sq("santa_push", 10, Anchor::Suit, Scale::Base, false)]),
    // Marche (8 images + salut): ancre au centre du costume, dessin posé sur le bord bas.
    sheet("santa_walk.png", 2, &[sq("santa_walk", 8, Anchor::Suit, Scale::Base, false), sq("santa_wave", 1, Anchor::Suit, Scale::Base, false)]),
    // Traîneau (père Noël inclus) et galop du renne: même réduction pour garder leurs proportions.
    SheetDef { file: "sleigh_santa.png", rows: 1, seqs: &[sq("sleigh", 1, Anchor::Left, Scale::Base, false)], objs: &[], bake: SLEIGH_BAKE },
    SheetDef { file: "sleigh_deer_gallop.png", rows: 1, seqs: &[sq("reindeer", 4, Anchor::Fur, Scale::Base, false)], objs: &[], bake: SLEIGH_BAKE },
    // Décor: indices d'assets existants (ico_NN, tree_N, ch_*, wr_*), dans l'ordre de lecture de la planche.
    objects("deco_trees_gifts.png", 2, &[&["tree_2", "ico_01"], &["tree_1", "ico_02"], &["tree_3", "ico_03"], &["ico_04"], &["ico_05"], &["ico_06"], &["ico_18"], &["ico_16"]], BAKE),
    objects("deco_ornaments.png", 2, &[&["ico_07"], &["ico_08"], &["ico_09"], &["ico_10"], &["ico_11"], &["ico_13"], &["ico_14"], &["ico_15"]], BAKE),
    objects("deco_sweets_gear.png", 2, &[&["ico_19", "ic_3"], &["ico_20"], &["ico_21"], &["ico_27"], &["ico_28"], &["ico_29"], &["ico_30"], &["ico_17"]], BAKE),
    objects("deco_village_snow.png", 2, &[&["ico_37"], &["ico_36"], &["ico_38"], &["ico_39"], &["ico_40"], &["ico_31"], &["ico_32"], &["ico_33"]], BAKE),
    objects("deco_wreath_gifts.png", 1, &[&["wr_1"], &["wr_2"]], BAKE),
    objects("char_standing_v1.png", 2, &[&["ch_p1"], &["ch_p2"], &["ch_p3"], &["ch_p4"], &["ch_p5"], &["ch_p6"]], BAKE),
    objects("char_snowmen_pair.png", 1, &[&["ch_s1"], &["ch_s2"]], BAKE),
    objects("char_heads_v1.png", 1, &[&["ico_22"], &["ico_23"], &["ico_24"], &["ico_25"], &["ico_26"]], BAKE),
    // Guirlandes (bandes larges): réduction plus forte, elles sont dessinées à ~30 px de haut.
    objects("deco_garland_strips.png", 2, &[&["garland_1"], &["garland_2"]], GARLAND_BAKE),
];

// ---------------------------------------------------------------- utilitaires

/// Dilatation carrée (rayon `r`) d'un masque.
fn dilate(mask: &[bool], w: i32, h: i32, r: i32) -> Vec<bool> {
    let mut tmp = vec![false; mask.len()];
    for y in 0..h {
        let row = (y * w) as usize;
        let mut last = i32::MIN / 2;
        for x in 0..w {
            if mask[row + x as usize] {
                last = x;
            }
            if x - last <= r {
                tmp[row + x as usize] = true;
            }
        }
        last = i32::MAX / 2;
        for x in (0..w).rev() {
            if mask[row + x as usize] {
                last = x;
            }
            if last - x <= r {
                tmp[row + x as usize] = true;
            }
        }
    }
    let mut out = vec![false; mask.len()];
    for x in 0..w {
        let mut last = i32::MIN / 2;
        for y in 0..h {
            if tmp[(y * w + x) as usize] {
                last = y;
            }
            if y - last <= r {
                out[(y * w + x) as usize] = true;
            }
        }
        last = i32::MAX / 2;
        for y in (0..h).rev() {
            if tmp[(y * w + x) as usize] {
                last = y;
            }
            if last - y <= r {
                out[(y * w + x) as usize] = true;
            }
        }
    }
    out
}

/// Blanc/neige (couleur de premier plan estimée): translucide autorisé.
fn whitish(c: [f32; 3]) -> bool {
    let mn = c[0].min(c[1]).min(c[2]);
    let mx = c[0].max(c[1]).max(c[2]);
    mn >= 190.0 && mx - mn <= 40.0
}

// ---------------------------------------------------------------- détourage

/// Clé chromatique sur le magenta #FF00FF: alpha = 1 - (min(r,b) - g)/255 (mélange premier plan/magenta), despill,
/// puis nettoyage des halos et des zones intérieures contaminées. Retourne aussi des statistiques pour contrôle.
fn key(img: &mut RgbaImage) -> (usize, usize) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    // Couleur du fond de la planche: médiane des 30 premières lignes (le magenta varie un peu d'une planche à l'autre).
    let mut bg = [0.0f32; 3];
    for c in 0..3 {
        let mut v: Vec<u8> = img.enumerate_pixels().filter(|(_, y, _)| *y < 30).map(|(_, _, p)| p[c]).collect();
        v.sort();
        bg[c] = v[v.len() / 2] as f32;
    }
    let m_bg = bg[0].min(bg[2]) - bg[1];
    println!("  fond estimé {bg:?}");
    let n = (w * h) as usize;
    let mut alpha = vec![0.0f32; n];
    let mut fg = vec![[0.0f32; 3]; n];
    for (i, p) in img.pixels().enumerate() {
        let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
        let m = r.min(b) - g;
        let a = (1.0 - m / m_bg).clamp(0.0, 1.0);
        alpha[i] = a;
        fg[i] = if a >= 0.97 {
            [r, g, b]
        } else if a < 0.06 {
            [0.0; 3]
        } else {
            [(r - (1.0 - a) * bg[0]) / a, (g - (1.0 - a) * bg[1]) / a, (b - (1.0 - a) * bg[2]) / a].map(|v| v.clamp(0.0, 255.0))
        };
    }
    // Halos: pixels peu opaques éloignés du coeur opaque (ombres, lueurs du fond), sauf neige blanche.
    let core: Vec<bool> = alpha.iter().map(|&a| a >= 0.97).collect();
    let near = dilate(&core, w, h, 2);
    for i in 0..n {
        if alpha[i] < 0.97 && !near[i] && !whitish(fg[i]) {
            alpha[i] = 0.0;
        }
        // Frange rose clair (reste de la lueur rosée de la planche de la cheminée): rejetée.
        let f = fg[i];
        if alpha[i] < 0.97 && f[0] >= 220.0 && f[1] >= 130.0 && f[1] < 215.0 && (f[1] - f[2]).abs() < 25.0 && f[0] - f[1] > 30.0 {
            alpha[i] = 0.0;
        }
        if alpha[i] < 0.06 {
            alpha[i] = 0.0;
        }
    }
    // Zones intérieures rosâtres parasites (à plus de 3 px du fond): recolorées en rouge costume si très magenta,
    // sinon simplement rendues opaques avec leur couleur d'origine.
    let bgm: Vec<bool> = alpha.iter().map(|&a| a == 0.0).collect();
    let far_bg = dilate(&bgm, w, h, 3);
    let (mut recolored, mut hardened) = (0, 0);
    let orig: Vec<Rgba<u8>> = img.pixels().cloned().collect();
    for i in 0..n {
        if alpha[i] > 0.0 && alpha[i] < 0.97 && !far_bg[i] && !whitish(fg[i]) {
            if alpha[i] < 0.8 {
                fg[i] = [205.0, 48.0, 44.0];
                recolored += 1;
            } else {
                fg[i] = [orig[i][0] as f32, orig[i][1] as f32, orig[i][2] as f32];
                hardened += 1;
            }
            alpha[i] = 1.0;
        }
    }
    for (i, p) in img.pixels_mut().enumerate() {
        *p = if alpha[i] == 0.0 {
            Rgba([0, 0, 0, 0])
        } else {
            Rgba([fg[i][0].round() as u8, fg[i][1].round() as u8, fg[i][2].round() as u8, (alpha[i] * 255.0).round() as u8])
        };
    }
    (recolored, hardened)
}

// ---------------------------------------------------------------- segmentation

struct Comp {
    bb: (i32, i32, i32, i32), // x0, y0, x1, y1 (exclus), pixels visibles
}

fn components(img: &RgbaImage, r: i32) -> (Vec<u32>, Vec<Comp>) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    let vis: Vec<bool> = img.pixels().map(|p| p[3] > 16).collect();
    let dil = dilate(&vis, w, h, r);
    let mut label = vec![0u32; vis.len()];
    let mut comps = Vec::new();
    for sy in 0..h {
        for sx in 0..w {
            let si = (sy * w + sx) as usize;
            if !dil[si] || label[si] != 0 {
                continue;
            }
            let id = comps.len() as u32 + 1;
            label[si] = id;
            let mut st = vec![(sx, sy)];
            let mut bb = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            while let Some((x, y)) = st.pop() {
                if vis[(y * w + x) as usize] {
                    bb = (bb.0.min(x), bb.1.min(y), bb.2.max(x + 1), bb.3.max(y + 1));
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < w && ny < h {
                        let ni = (ny * w + nx) as usize;
                        if dil[ni] && label[ni] == 0 {
                            label[ni] = id;
                            st.push((nx, ny));
                        }
                    }
                }
            }
            comps.push(Comp { bb });
        }
    }
    (label, comps)
}

/// Image isolée d'une planche (recadrée sur ses pixels visibles).
struct Raw {
    img: RgbaImage,
    /// Position du coin haut-gauche dans la planche.
    x0: i32,
    y0: i32,
}

fn gap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> i32 {
    let dx = (b.0 - a.2).max(a.0 - b.2).max(0);
    let dy = (b.1 - a.3).max(a.1 - b.3).max(0);
    dx.max(dy)
}

/// Découpe une planche en `expect` images ordonnées (rangées de haut en bas, puis de gauche à droite).
fn segment(sheet: &RgbaImage, rows: usize, expect: usize, name: &str) -> Vec<Raw> {
    let wi = sheet.width() as i32;
    let (lab, comps) = components(sheet, 6);
    let big: Vec<usize> = (0..comps.len()).filter(|&i| (comps[i].bb.2 - comps[i].bb.0) * (comps[i].bb.3 - comps[i].bb.1) >= 4000).collect();
    // Débris -> image la plus proche.
    let mut owner: Vec<usize> = vec![usize::MAX; comps.len()];
    for &b in &big {
        owner[b] = b;
    }
    for i in 0..comps.len() {
        if owner[i] != usize::MAX {
            continue;
        }
        let area = (comps[i].bb.2 - comps[i].bb.0) * (comps[i].bb.3 - comps[i].bb.1);
        if area < 12 {
            continue; // poussière
        }
        match big.iter().map(|&b| (gap(comps[i].bb, comps[b].bb), b)).min() {
            Some((d, b)) if d <= 120 => owner[i] = b,
            _ => println!("  {name}: débris ignoré {:?}", comps[i].bb),
        }
    }
    // Groupes -> bbox fusionnée.
    let mut groups: Vec<(usize, (i32, i32, i32, i32))> = Vec::new();
    for &b in &big {
        let mut bb = comps[b].bb;
        for i in 0..comps.len() {
            if owner[i] == b && i != b {
                let c = comps[i].bb;
                bb = (bb.0.min(c.0), bb.1.min(c.1), bb.2.max(c.2), bb.3.max(c.3));
            }
        }
        groups.push((b, bb));
    }
    assert_eq!(groups.len(), expect, "{name}: {} images détectées au lieu de {expect}", groups.len());
    // Ordre: rangée (moitié de la planche pour 2 rangées), puis x.
    let hh = sheet.height() as i32;
    let row_of = |bb: &(i32, i32, i32, i32)| (((bb.1 + bb.3) / 2) * rows as i32 / hh) as usize;
    groups.sort_by_key(|(_, bb)| (row_of(bb), bb.0));
    let mut per_row = vec![0; rows];
    for (_, bb) in &groups {
        per_row[row_of(bb)] += 1;
    }
    println!("{name}: {} images, par rangée {per_row:?}", groups.len());
    groups
        .iter()
        .map(|(b, bb)| {
            let mut f = RgbaImage::new((bb.2 - bb.0) as u32, (bb.3 - bb.1) as u32);
            for y in bb.1..bb.3 {
                for x in bb.0..bb.2 {
                    let l = lab[(y * wi + x) as usize] as usize;
                    if l != 0 && owner[l - 1] == *b {
                        let p = *sheet.get_pixel(x as u32, y as u32);
                        if p[3] > 16 {
                            f.put_pixel((x - bb.0) as u32, (y - bb.1) as u32, p);
                        }
                    }
                }
            }
            // Recadrage serré sur les pixels visibles.
            let mut t = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            for (x, y, p) in f.enumerate_pixels() {
                if p[3] > 16 {
                    t = (t.0.min(x as i32), t.1.min(y as i32), t.2.max(x as i32 + 1), t.3.max(y as i32 + 1));
                }
            }
            let c = image::imageops::crop_imm(&f, t.0 as u32, t.1 as u32, (t.2 - t.0) as u32, (t.3 - t.1) as u32).to_image();
            // y0 relatif à la rangée (les rangées d'une même séquence ont le même sol).
            let row = row_of(bb) as i32;
            Raw { img: c, x0: bb.0 + t.0, y0: bb.1 + t.1 - row * hh / rows as i32 }
        })
        .collect()
}

// ---------------------------------------------------------------- masses colorées (ancres)

#[derive(Clone, Copy)]
enum Mass {
    Suit, // costume rouge du père Noël
    Fur,  // pelage du renne
}

fn in_mass(p: &Rgba<u8>, m: Mass) -> bool {
    let c = [p[0] as f32, p[1] as f32, p[2] as f32];
    p[3] >= 200
        && match m {
            Mass::Suit => p[0] > 150 && p[1] < 100 && p[2] < 100,
            Mass::Fur => p[0] > 150 && p[1] > 90 && p[2] < 130 && !whitish(c),
        }
}

/// Centroïde horizontal d'une masse colorée sur les colonnes [x_from, x_to); None si trop petite.
fn centroid_x(img: &RgbaImage, m: Mass, x_from: i32, x_to: i32) -> Option<f32> {
    let (mut sx, mut n) = (0.0f64, 0.0f64);
    for (x, _, p) in img.enumerate_pixels() {
        if (x as i32) >= x_from && (x as i32) < x_to && in_mass(p, m) {
            sx += x as f64;
            n += 1.0;
        }
    }
    (n >= 30.0).then(|| (sx / n) as f32)
}

/// Bord droit de la lame du chasse-neige (pixels orange vif).
fn blade_right(img: &RgbaImage) -> Option<f32> {
    img.enumerate_pixels()
        .filter(|(_, _, p)| p[3] >= 200 && p[0] > 220 && p[1] > 100 && p[1] < 185 && p[2] < 90)
        .map(|(x, _, _)| x as f32 + 1.0)
        .fold(None, |m: Option<f32>, x| Some(m.map_or(x, |v| v.max(x))))
}

/// Hauteur visible (lignes) des colonnes [x_from, ...).
fn height_from(img: &RgbaImage, x_from: i32) -> i32 {
    let (mut t, mut b) = (i32::MAX, i32::MIN);
    for (x, y, p) in img.enumerate_pixels() {
        if (x as i32) >= x_from && p[3] > 16 {
            t = t.min(y as i32);
            b = b.max(y as i32 + 1);
        }
    }
    b - t
}

// ---------------------------------------------------------------- réduction (Lanczos, alpha prémultiplié)

fn lanczos(x: f32) -> f32 {
    if x.abs() < 1e-6 {
        1.0
    } else if x.abs() >= 3.0 {
        0.0
    } else {
        let px = std::f32::consts::PI * x;
        3.0 * px.sin() * (px / 3.0).sin() / (px * px)
    }
}

fn resize(img: &RgbaImage, nw: u32, nh: u32) -> RgbaImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut src = vec![[0.0f32; 4]; w * h];
    for (i, p) in img.pixels().enumerate() {
        let a = p[3] as f32 / 255.0;
        src[i] = [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32];
    }
    let pass = |src: &[[f32; 4]], sw: usize, sh: usize, nw: usize, horiz: bool| -> Vec<[f32; 4]> {
        let (ow, oh) = if horiz { (nw, sh) } else { (sw, nw) };
        let (slen, olen) = if horiz { (sw, nw) } else { (sh, nw) };
        let scale = slen as f32 / olen as f32;
        let sup = scale.max(1.0);
        let mut out = vec![[0.0f32; 4]; ow * oh];
        for o in 0..olen {
            let c = (o as f32 + 0.5) * scale - 0.5;
            let lo = (c - 3.0 * sup).floor() as i32;
            let hi = (c + 3.0 * sup).ceil() as i32;
            let mut ws: Vec<(usize, f32)> = Vec::new();
            for s in lo..=hi {
                let sc = s.clamp(0, slen as i32 - 1) as usize;
                ws.push((sc, lanczos((s as f32 - c) / sup)));
            }
            let tot: f32 = ws.iter().map(|(_, w)| w).sum();
            let other = if horiz { sh } else { sw };
            for t in 0..other {
                let mut acc = [0.0f32; 4];
                for &(s, wgt) in &ws {
                    let p = if horiz { src[t * sw + s] } else { src[s * sw + t] };
                    for k in 0..4 {
                        acc[k] += p[k] * wgt / tot;
                    }
                }
                let idx = if horiz { t * ow + o } else { o * ow + t };
                out[idx] = acc;
            }
        }
        out
    };
    let tmp = pass(&src, w, h, nw as usize, true);
    let res = pass(&tmp, nw as usize, h, nh as usize, false);
    let mut out = RgbaImage::new(nw, nh);
    for (i, p) in out.pixels_mut().enumerate() {
        let a = res[i][3].clamp(0.0, 255.0);
        if a < 1.0 {
            *p = Rgba([0, 0, 0, 0]);
            continue;
        }
        let k = 255.0 / a;
        let c = |v: f32| (v.clamp(0.0, a) * k).round() as u8;
        *p = Rgba([c(res[i][0]), c(res[i][1]), c(res[i][2]), a.round() as u8]);
    }
    out
}

// ---------------------------------------------------------------- principal

fn composite_on(frames: &[RgbaImage], bg: [u8; 3], zoom: u32) -> RgbaImage {
    let hmax = frames.iter().map(|f| f.height()).max().unwrap_or(0);
    let wtot: u32 = frames.iter().map(|f| f.width() + 6).sum();
    let mut sheet = RgbaImage::from_pixel(wtot * zoom, (hmax + 6) * zoom, Rgba([bg[0], bg[1], bg[2], 255]));
    let mut x0 = 0;
    for f in frames {
        for (x, y, p) in f.enumerate_pixels() {
            let al = p[3] as f32 / 255.0;
            for (dx, dy) in (0..zoom).flat_map(|a| (0..zoom).map(move |b| (a, b))) {
                let q = sheet.get_pixel_mut((x0 + x) * zoom + dx, (y + 3) * zoom + dy);
                for c in 0..3 {
                    q[c] = (p[c] as f32 * al + q[c] as f32 * (1.0 - al)) as u8;
                }
            }
        }
        x0 += f.width() + 6;
    }
    sheet
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        eprintln!("usage: atlas <dossier planches> <dossier assets> <src/atlas_meta.rs> <dossier aperçus>");
        std::process::exit(2);
    }
    let (refs, assets, prev) = (Path::new(&a[1]), Path::new(&a[2]), Path::new(&a[4]));
    // 1) Détourage et découpe de chaque planche.
    let mut seqs: Vec<(&SeqDef, Vec<Raw>, f32, f32)> = Vec::new(); // (définition, images, largeur de la planche, réduction)
    for s in &SHEETS {
        let mut img = image::open(refs.join(s.file)).unwrap().to_rgba8();
        let (rc, hd) = key(&mut img);
        println!("{}: pixels intérieurs recolorés {rc}, durcis {hd}", s.file);
        if !s.objs.is_empty() {
            // Objets isolés: recadrés sur leurs pixels, réduits, écrits sous chaque nom.
            let objs = segment(&img, s.rows, s.objs.len(), s.file);
            let mut shown = Vec::new();
            for (o, names) in objs.iter().zip(s.objs) {
                let (ow, oh) = ((o.img.width() as f32 * s.bake).round().max(1.0) as u32, (o.img.height() as f32 * s.bake).round().max(1.0) as u32);
                let small = resize(&o.img, ow, oh);
                for n in *names {
                    small.save(assets.join(format!("{n}.png"))).unwrap();
                }
                println!("  {} -> {}x{}", names.join("+"), ow, oh);
                shown.push(small);
            }
            let (wh, dk) = (composite_on(&shown, [255, 255, 255], 1), composite_on(&shown, [30, 34, 48], 1));
            let mut both = RgbaImage::new(wh.width(), wh.height() * 2);
            image::imageops::replace(&mut both, &wh, 0, 0);
            image::imageops::replace(&mut both, &dk, 0, wh.height() as i64);
            both.save(prev.join(format!("apercu_{}", s.file))).unwrap();
            continue;
        }
        let total: usize = s.seqs.iter().map(|q| q.n).sum();
        let mut all = segment(&img, s.rows, total, s.file).into_iter();
        for q in s.seqs {
            let v: Vec<Raw> = all.by_ref().take(q.n).collect();
            seqs.push((q, v, img.width() as f32, s.bake));
        }
    }
    let find = |name: &str| seqs.iter().find(|(q, _, _, _)| q.name == name).unwrap();
    // 2) Références d'échelle.
    let land4 = &find("santa_land").1[3].img;
    let santa_h = land4.height() as f32;
    let chim7 = &find("santa_chimney_out").1[6].img;
    let rel_santa = santa_h / chim7.height() as f32;
    let comp = &find("santa_surprised").1[3];
    let split = COMPOSITE_SPLIT - comp.x0;
    let deer_comp_h = height_from(&comp.img, split) as f32;
    let idle_h = find("deer_idle").1.iter().map(|r| r.img.height() as f32).sum::<f32>() / 6.0;
    let rel_deer = deer_comp_h / idle_h;
    println!("père Noël debout (santa_land_4): {santa_h} px de planche; cheminée x{rel_santa:.3}");
    println!("renne composite: {deer_comp_h} px, renne idle moyen {idle_h:.0} px: x{rel_deer:.3}");
    // Décalage du renne dans santa_surprised_4 (centroïdes, px de la planche).
    let suit_c = centroid_x(&comp.img, Mass::Suit, 0, split).expect("costume dans santa_surprised_4");
    let fur_c = centroid_x(&comp.img, Mass::Fur, split, comp.img.width() as i32).expect("pelage dans santa_surprised_4");
    let deer_off = (fur_c - suit_c) * BAKE;
    println!("décalage du renne dans santa_surprised_4: {deer_off:.1} px (sortie)");

    // 3) Composition, réduction, écriture.
    let mut meta = String::from("//! Généré par tools/atlas: tailles des cadres et ancrages des séquences. Ne pas éditer à la main.\n\n/// Cadre commun d'une séquence: nombre d'images, taille et ancre horizontale (px des PNG de `assets/`); le sol est le bas du cadre.\n#[allow(dead_code)]\npub(crate) struct SeqMeta { pub(crate) frames: usize, pub(crate) w: f32, pub(crate) h: f32, pub(crate) ax: f32 }\n");
    let mut blades: Vec<f32> = Vec::new();
    for (q, frames, sheet_w, bake) in &seqs {
        let scale = *bake
            * match q.scale {
                Scale::Base => 1.0,
                Scale::ToSanta => rel_santa,
                Scale::ToDeer => rel_deer,
            };
        // Ancres (px de la planche, relatives à l'image recadrée).
        let slot_w = sheet_w / q.n as f32;
        let mut axs: Vec<f32> = Vec::new();
        for (i, f) in frames.iter().enumerate() {
            let w = f.img.width() as f32;
            let fur = centroid_x(&f.img, Mass::Fur, 0, i32::MAX);
            let suit = centroid_x(&f.img, Mass::Suit, 0, if q.name == "santa_surprised" && i == 3 { split } else { i32::MAX });
            let slot = (i as f32 + 0.5) * slot_w - f.x0 as f32;
            let ax = match q.anchor {
                Anchor::Fur => fur.unwrap_or(w / 2.0),
                Anchor::Suit => suit.unwrap_or(w / 2.0),
                Anchor::Slot => slot,
                Anchor::Left => 0.0,
                Anchor::SlotLastFur => {
                    let last = frames.last().unwrap();
                    let fl = centroid_x(&last.img, Mass::Fur, 0, i32::MAX).unwrap() + last.x0 as f32 - ((q.n as f32 - 0.5) * slot_w);
                    slot + fl * (i as f32 / (q.n - 1) as f32)
                }
                Anchor::SlotFirstFur => {
                    let f0 = &frames[0];
                    let ff = centroid_x(&f0.img, Mass::Fur, 0, i32::MAX).unwrap() + f0.x0 as f32 - 0.5 * slot_w;
                    slot + ff * (1.0 - i as f32 / (q.n - 1) as f32)
                }
            };
            println!("  {}_{}: {}x{} en ({},{}), ancre {ax:.0} (pelage {:?}, costume {:?}, case {slot:.0})", q.name, i + 1, f.img.width(), f.img.height(), f.x0, f.y0, fur.map(|v| v as i32), suit.map(|v| v as i32));
            if q.name == "santa_push" {
                if let Some(br) = blade_right(&f.img) {
                    blades.push((br - ax) * scale);
                }
            }
            axs.push(ax);
        }
        let bottoms: Vec<i32> = frames.iter().map(|f| f.y0 + f.img.height() as i32).collect();
        let ground = if q.clip {
            let mut b = bottoms.clone();
            b.sort();
            b[b.len() / 2]
        } else {
            *bottoms.iter().max().unwrap()
        };
        let top = frames.iter().map(|f| f.y0).min().unwrap();
        let l = axs.iter().cloned().fold(0.0, f32::max).ceil() as i32;
        let r = frames.iter().zip(&axs).map(|(f, ax)| f.img.width() as f32 - ax).fold(0.0, f32::max).ceil() as i32;
        let (cw, ch) = ((l + r) as u32, (ground - top) as u32);
        let (ow, oh) = ((cw as f32 * scale).round().max(1.0) as u32, (ch as f32 * scale).round().max(1.0) as u32);
        let mut out = Vec::new();
        for (n, (f, ax)) in frames.iter().zip(&axs).enumerate() {
            let mut c = RgbaImage::new(cw, ch);
            let (ox, oy) = (l - ax.round() as i32, f.y0 - top);
            for (x, y, p) in f.img.enumerate_pixels() {
                let (nx, ny) = (x as i32 + ox, y as i32 + oy);
                if nx >= 0 && ny >= 0 && (nx as u32) < cw && (ny as u32) < ch {
                    c.put_pixel(nx as u32, ny as u32, *p);
                }
            }
            let small = resize(&c, ow, oh);
            let file = if q.n == 1 { format!("{}.png", q.name) } else { format!("{}_{}.png", q.name, n + 1) };
            small.save(assets.join(file)).unwrap();
            out.push(small);
        }
        // Points utiles au dessin du traîneau (px des PNG): bout des rênes, et collier du renne de galop.
        if q.name == "sleigh" {
            let f = &frames[0].img;
            let xmax = f.enumerate_pixels().filter(|(_, _, p)| p[3] > 128).map(|(x, _, _)| x).max().unwrap();
            let ys: Vec<u32> = f.enumerate_pixels().filter(|(x, _, p)| *x + 3 >= xmax && p[3] > 128).map(|(_, y, _)| y).collect();
            let yt = ys.iter().sum::<u32>() as f32 / ys.len() as f32;
            let k = ow as f32 / cw as f32;
            meta += &format!("/// Bout des rênes du traîneau (px du PNG sleigh.png).\npub(crate) const SLEIGH_TIP: (f32, f32) = ({:.1}, {:.1});\n", (xmax + 1) as f32 * k, yt * k);
        }
        if q.name == "reindeer" {
            let (mut sx, mut sy, mut n) = (0.0f32, 0.0f32, 0.0f32);
            for (f, ax) in frames.iter().zip(&axs) {
                let (ox, oy) = ((l - ax.round() as i32) as f32, (f.y0 - top) as f32);
                let fx = centroid_x(&f.img, Mass::Fur, 0, i32::MAX).unwrap_or(0.0);
                for (x, y, p) in f.img.enumerate_pixels() {
                    if p[3] >= 200 && p[0] > 220 && p[1] > 150 && p[1] < 215 && p[2] < 90 && x as f32 > fx {
                        sx += x as f32 + ox;
                        sy += y as f32 + oy;
                        n += 1.0;
                    }
                }
            }
            let k = ow as f32 / cw as f32;
            meta += &format!("/// Collier (grelots) du renne de galop, px des PNG reindeer_*.\npub(crate) const DEER_COLLAR: (f32, f32) = ({:.1}, {:.1});\n", sx / n * k, sy / n * k);
        }
        let axo = l as f32 * ow as f32 / cw as f32;
        println!("  cadre {ow}x{oh}, ancre x={axo:.1}, échelle {scale:.3}");
        meta += &format!("#[allow(dead_code)]\npub(crate) const {}: SeqMeta = SeqMeta {{ frames: {}, w: {ow}.0, h: {oh}.0, ax: {axo:.1} }};\n", q.name.to_uppercase(), out.len());
        // Aperçu: fond blanc en haut, fond sombre en dessous, ×2.
        let (wh, dk) = (composite_on(&out, [255, 255, 255], 2), composite_on(&out, [30, 34, 48], 2));
        let mut both = RgbaImage::new(wh.width(), wh.height() * 2);
        image::imageops::replace(&mut both, &wh, 0, 0);
        image::imageops::replace(&mut both, &dk, 0, wh.height() as i64);
        both.save(prev.join(format!("apercu_{}.png", q.name))).unwrap();
    }
    let blade = blades.iter().sum::<f32>() / blades.len().max(1) as f32;
    println!("lame du chasse-neige: {blade:.1} px devant l'ancre (min {:?} max {:?})", blades.iter().cloned().fold(f32::MAX, f32::min), blades.iter().cloned().fold(0.0, f32::max));
    let santa_out = santa_h * BAKE;
    meta += &format!("/// Hauteur du père Noël debout (santa_land_4), px des PNG: ATLAS_K = 81 / cette valeur donne ≈ 81 px à l'écran (comme santa_walk).\npub(crate) const SANTA_STAND_H: f32 = {santa_out:.1};\n");
    meta += &format!("/// Décalage du renne par rapport au père Noël dans santa_surprised_4 (px des PNG).\npub(crate) const DEER_OFFSET_SURPRISED: f32 = {deer_off:.1};\n");
    meta += &format!("/// Distance moyenne entre le père Noël (ancre) et le bord avant de la lame dans santa_push_* (px des PNG).\npub(crate) const PUSH_BLADE: f32 = {blade:.1};\n");
    std::fs::write(&a[3], meta).unwrap();
}
