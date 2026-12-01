//! Père Noël, traîneau et rennes: constantes et étincelles.
use crate::atlas_meta::*;
pub(crate) const SLEIGH_K: f32 = 0.42; // échelle du traîneau (pixels d'image -> pixels d'écran); sleigh.png et reindeer_* sont réduits ensemble par tools/atlas
/// Étincelle de la traînée du traîneau.
pub(crate) struct Spark {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) vx: f32,
    pub(crate) vy: f32,
    pub(crate) r: f32,
    pub(crate) life: f32,
}

pub(crate) const SANTA_K: f32 = 81.0 / SANTA_WALK.h; // père Noël (images de marche): ≈ 81 px de haut à l'écran
pub(crate) const SANTA_STRIDE: f32 = 80.0; // distance parcourue pendant un cycle complet de 8 images
pub(crate) const SANTA_SPEED: f32 = 120.0;
pub(crate) const DEER_DS: f32 = 1.0; // taille des rennes par rapport au traîneau (mêmes proportions que dans les planches)

