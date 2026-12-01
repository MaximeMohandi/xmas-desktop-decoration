//! Généré par tools/atlas: tailles des cadres et ancrages des séquences. Ne pas éditer à la main.

/// Cadre commun d'une séquence: nombre d'images, taille et ancre horizontale (px des PNG de `assets/`); le sol est le bas du cadre.
#[allow(dead_code)]
pub(crate) struct SeqMeta { pub(crate) frames: usize, pub(crate) w: f32, pub(crate) h: f32, pub(crate) ax: f32 }
#[allow(dead_code)]
pub(crate) const DEER_EMERGE: SeqMeta = SeqMeta { frames: 7, w: 103.0, h: 130.0, ax: 49.2 };
#[allow(dead_code)]
pub(crate) const DEER_IDLE: SeqMeta = SeqMeta { frames: 6, w: 105.0, h: 128.0, ax: 52.1 };
#[allow(dead_code)]
pub(crate) const DEER_PLAY: SeqMeta = SeqMeta { frames: 6, w: 106.0, h: 139.0, ax: 50.1 };
#[allow(dead_code)]
pub(crate) const DEER_LEAVE: SeqMeta = SeqMeta { frames: 6, w: 120.0, h: 143.0, ax: 63.7 };
#[allow(dead_code)]
pub(crate) const SANTA_CHIMNEY_OUT: SeqMeta = SeqMeta { frames: 7, w: 110.0, h: 127.0, ax: 59.5 };
#[allow(dead_code)]
pub(crate) const SANTA_LAND: SeqMeta = SeqMeta { frames: 4, w: 123.0, h: 141.0, ax: 65.5 };
#[allow(dead_code)]
pub(crate) const SANTA_SURPRISED: SeqMeta = SeqMeta { frames: 5, w: 202.0, h: 139.0, ax: 51.0 };
#[allow(dead_code)]
pub(crate) const SANTA_PUSH: SeqMeta = SeqMeta { frames: 10, w: 170.0, h: 128.0, ax: 42.5 };
#[allow(dead_code)]
pub(crate) const SANTA_WALK: SeqMeta = SeqMeta { frames: 8, w: 100.0, h: 132.0, ax: 46.0 };
#[allow(dead_code)]
pub(crate) const SANTA_WAVE: SeqMeta = SeqMeta { frames: 1, w: 116.0, h: 133.0, ax: 50.7 };
/// Bout des rênes du traîneau (px du PNG sleigh.png).
pub(crate) const SLEIGH_TIP: (f32, f32) = (538.6, 204.4);
#[allow(dead_code)]
pub(crate) const SLEIGH: SeqMeta = SeqMeta { frames: 1, w: 539.0, h: 335.0, ax: 0.0 };
/// Collier (grelots) du renne de galop, px des PNG reindeer_*.
pub(crate) const DEER_COLLAR: (f32, f32) = (138.4, 102.9);
#[allow(dead_code)]
pub(crate) const REINDEER: SeqMeta = SeqMeta { frames: 4, w: 194.0, h: 185.0, ax: 109.0 };
/// Hauteur du père Noël debout (santa_land_4), px des PNG: ATLAS_K = 81 / cette valeur donne ≈ 81 px à l'écran (comme santa_walk).
pub(crate) const SANTA_STAND_H: f32 = 126.5;
/// Décalage du renne par rapport au père Noël dans santa_surprised_4 (px des PNG).
pub(crate) const DEER_OFFSET_SURPRISED: f32 = 103.7;
/// Distance moyenne entre le père Noël (ancre) et le bord avant de la lame dans santa_push_* (px des PNG).
pub(crate) const PUSH_BLADE: f32 = 102.4;
