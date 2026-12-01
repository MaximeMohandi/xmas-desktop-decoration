//! Les Activités du père Noël sur la barre des tâches: états et constantes de timing.
use crate::atlas_meta::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum ActKind {
    Chimney,
    Reindeer,
    Plow,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Phase {
    /// Le père Noël marche vers la droite (avant l'événement; tout au long du chasse-neige).
    Walk,
    /// Cheminée: elle surgit de la neige.
    Rise,
    /// Cheminée: le père Noël est caché dedans.
    Hidden,
    /// Cheminée: le père Noël en sort (santa_chimney_out).
    Out,
    /// Cheminée: il saute au sol (santa_land).
    Land,
    /// Cheminée: il dépose un petit cadeau.
    Gift,
    /// Renne: il surgit de la neige (deer_emerge puis deer_idle), le père Noël est surpris (santa_surprised 1-3).
    Surprise,
    /// Renne: le père Noël s'approche à petits pas.
    Approach,
    /// Renne: interaction (santa_surprised_4: le père Noël caresse le renne, image qui montre déjà les deux).
    Interact,
    /// Renne: ils jouent (deer_play 1-6 en boucle, père Noël santa_surprised_5, le cœur); puis le renne s'enfonce (pas de câlin).
    Play,
    /// Le père Noël s'éloigne à pied puis s'efface (cheminée, renne).
    Leave,
}

/// Petit cadeau déposé par le père Noël (position, opacité, âge).
pub(crate) struct Gift {
    pub(crate) x: f32,
    pub(crate) a: f32,
    pub(crate) age: f32,
}

/// Un passage du père Noël sur la barre des tâches.
pub(crate) struct Activity {
    pub(crate) kind: ActKind,
    /// Barre des tâches (clé de l'Ancre) qui porte l'élément qui surgit (cheminée, renne); sans objet pour le chasse-neige.
    pub(crate) key: isize,
    pub(crate) phase: Phase,
    /// Secondes écoulées dans la phase courante.
    pub(crate) timer: f32,
    /// Géométrie de la barre `key` au départ (gauche, droite, haut).
    pub(crate) bar: (f32, f32, f32),
    /// Terrain traversé: étendue horizontale de toutes les barres des tâches (tous les écrans) et leur géométrie au départ
    /// (clé, gauche, droite, haut): si une barre disparaît ou change, l'Activité est abandonnée.
    pub(crate) span: (f32, f32),
    pub(crate) bars: Vec<(isize, (f32, f32, f32))>,
    /// Hauteur du sol sous le père Noël (haut de la barre), qui suit la barre traversée avec une transition douce.
    pub(crate) gy: f32,
    /// Position du père Noël (None: caché ou parti) et opacité (fondu final).
    pub(crate) santa: Option<f32>,
    pub(crate) alpha: f32,
    pub(crate) dist: f32,
    /// Élément qui surgit (cheminée, renne): centre, sortie de neige 0..1, sens (+1 monte, -1 s'enfonce, 0 stable),
    /// secondes depuis le dernier changement de sens.
    pub(crate) prop_x: f32,
    pub(crate) prop_amt: f32,
    pub(crate) prop_dir: f32,
    pub(crate) prop_t: f32,
    /// Cheminée: durée cachée, point d'atterrissage du saut, cadeau ou non.
    pub(crate) hidden_for: f32,
    pub(crate) out_x: f32,
    pub(crate) with_gift: bool,
    pub(crate) gift: Option<Gift>,
}

impl Activity {
    pub(crate) fn new(kind: ActKind, key: isize, bar: (f32, f32, f32)) -> Activity {
        let start = bar.0 - if kind == ActKind::Plow { PLOW_FRONT + 60.0 } else { 60.0 }; // recalé sur le terrain par `start_activity`
        Activity {
            kind,
            key,
            phase: Phase::Walk,
            timer: 0.0,
            bar,
            span: (bar.0, bar.1),
            bars: Vec::new(),
            gy: bar.2,
            santa: Some(start),
            alpha: 1.0,
            dist: 0.0,
            prop_x: 0.0,
            prop_amt: 0.0,
            prop_dir: 0.0,
            prop_t: 0.0,
            hidden_for: 0.0,
            out_x: 0.0,
            with_gift: false,
            gift: None,
        }
    }
    /// Vrai tant que la cheminée ou le renne (ou son monticule) est visible.
    pub(crate) fn present(&self) -> bool {
        self.prop_amt > 0.0 || self.prop_dir != 0.0
    }
    /// Change le sens de l'élément (monte / s'enfonce) et relance son chronomètre.
    pub(crate) fn set_prop(&mut self, dir: f32) {
        self.prop_dir = dir;
        self.prop_t = 0.0;
    }
    /// Durée de l'Éruption et de l'enfoncement de l'élément.
    pub(crate) fn rise_t(&self) -> f32 {
        if self.kind == ActKind::Chimney { RISE_T } else { DEER_RISE_T }
    }
    pub(crate) fn sink_t(&self) -> f32 {
        if self.kind == ActKind::Chimney { SINK_T } else { DEER_SINK_T }
    }
    /// Creux dans le Tas: (centre, demi-largeur), qui grandit avec l'Éruption et se referme à l'enfoncement.
    pub(crate) fn hole(&self) -> Option<(f32, f32)> {
        if !self.present() {
            return None;
        }
        let hw = if self.kind == ActKind::Chimney { CHIMNEY_HW } else { DEER_HW };
        Some((self.prop_x, hw * self.prop_amt.clamp(0.0, 1.0)))
    }
}

// --- Échelles des images de l'atlas (pixels d'écran par pixel d'image) ---
pub(crate) const ATLAS_K: f32 = 81.0 / SANTA_STAND_H; // père Noël debout ≈ 81 px comme santa_walk; le renne, la cheminée et le chasse-neige sont normalisés à cette échelle par tools/atlas
pub(crate) const PUSH_K: f32 = ATLAS_K; // le père Noël de santa_push a la même taille que debout (normalisé par tools/atlas)

// --- Timings (secondes, images/s) et dimensions (pixels d'écran) à ajuster ---
pub(crate) const EMERGE_FPS: f32 = 11.0; // renne qui sort de la neige (7 images)
pub(crate) const LEAVE_FPS: f32 = 11.0; // renne qui s'enfonce (6 images)
pub(crate) const IDLE_FPS: f32 = 5.0; // renne au repos (6 images en boucle lente)
pub(crate) const PLAY_FPS: f32 = 9.0; // renne qui joue (images 1 à 6 en boucle)
pub(crate) const OUT_FPS: f32 = 11.0; // père Noël qui sort de la cheminée (7 images)
pub(crate) const LAND_FPS: f32 = 7.0; // atterrissage (images 2 à 4)
pub(crate) const SURPRISED_FPS: f32 = 2.5; // père Noël surpris (images 1 à 3)
pub(crate) const DEER_RISE_T: f32 = 7.0 / EMERGE_FPS;
pub(crate) const DEER_SINK_T: f32 = 6.0 / LEAVE_FPS + 0.6; // 6 images puis le monticule qui s'attarde et s'efface
pub(crate) const DEER_MOUND_FADE: f32 = 0.4;
pub(crate) const RISE_T: f32 = 0.8; // Éruption de la cheminée
pub(crate) const SINK_T: f32 = 0.7; // enfoncement de la cheminée
pub(crate) const CHIMNEY_H: f32 = 62.0; // hauteur de la cheminée
pub(crate) const CHIMNEY_HW: f32 = 34.0; // demi-largeur du creux
pub(crate) const CHIMNEY_OUT_DX: f32 = 85.0; // où le père Noël atterrit, à droite de la cheminée
pub(crate) const CHIMNEY_TOP_SINK: f32 = 12.0; // les pieds du père Noël sortant sont un peu sous le bord de la cheminée
pub(crate) const HIDDEN_MIN: f32 = 3.0; // durée cachée dans la cheminée: 3 à 5 s
pub(crate) const HIDDEN_VAR: f32 = 2.0;
pub(crate) const LAND_DESCENT: f32 = 0.30; // durée du saut (image 1 de santa_land) avant les images 2 à 4
pub(crate) const GIFT_P: f32 = 0.6; // probabilité du cadeau
pub(crate) const GIFT_T: f32 = 3.2; // durée du dépôt du cadeau
pub(crate) const GIFT_H: f32 = 26.0;
pub(crate) const DEER_HW: f32 = 28.0; // demi-largeur du creux sous le renne
pub(crate) const WALK_GAP: f32 = 110.0; // le père Noël s'arrête à cette distance du renne qui surgit
pub(crate) const SURPRISE_T: f32 = 1.8; // surpris, le temps que le renne sorte et se tienne là
pub(crate) const INTERACT_T: f32 = 1.3;
pub(crate) const PLAY_T: f32 = 6.0;
pub(crate) const LEAVE_WALK: f32 = 170.0; // distance parcourue à pied avant de s'effacer
pub(crate) const FADE_T: f32 = 0.8;
/// Distance père Noël / renne pendant l'interaction et le jeu (décalage mesuré dans santa_surprised_4).
pub(crate) const DEER_GAP: f32 = DEER_OFFSET_SURPRISED * ATLAS_K;
pub(crate) const GROUND_EASE: f32 = 110.0; // px/s: vitesse max de changement de hauteur du sol entre deux barres de hauteurs différentes
pub(crate) const PLOW_SPEED: f32 = 80.0;
pub(crate) const PUSH_STRIDE: f32 = 70.0; // distance parcourue pendant un cycle de 10 images (pas de glissement des pieds); les images 6-10 répètent 1-5
pub(crate) const PLOW_FRONT: f32 = PUSH_BLADE * PUSH_K; // distance père Noël -> lame
pub(crate) const PLOW_COOLDOWN: f32 = 300.0; // délai minimum entre deux chasse-neige
pub(crate) const PLOW_TALL: f32 = 0.6; // fraction de l'épaisseur max (réglage) à partir de laquelle le Tas est « haut »
/// Poids du tirage au hasard: cheminée, renne, chasse-neige.
pub(crate) const ACT_WEIGHTS: [f32; 3] = [3.0, 3.0, 1.0];
pub(crate) const HOLE_WALL: f32 = 6.0; // hauteur max du Tas au bord du creux

/// Tirage de l'Activité: forcée (chasse-neige) si le Tas est haut et le délai écoulé; sinon au hasard pondéré
/// par `ACT_WEIGHTS` (`r` dans 0..1), le chasse-neige n'étant tiré que si son délai minimum est écoulé.
pub(crate) fn pick_kind(plow_ok: bool, tall: bool, r: f32) -> ActKind {
    if plow_ok && tall {
        return ActKind::Plow;
    }
    let w = [ACT_WEIGHTS[0], ACT_WEIGHTS[1], if plow_ok { ACT_WEIGHTS[2] } else { 0.0 }];
    let mut x = r * w.iter().sum::<f32>();
    for (i, k) in [ActKind::Chimney, ActKind::Reindeer, ActKind::Plow].into_iter().enumerate() {
        if x < w[i] {
            return k;
        }
        x -= w[i];
    }
    ActKind::Chimney
}

/// Indice d'image d'une séquence selon le temps (`once`: s'arrête sur la dernière image; sinon boucle).
pub(crate) fn frame_index(t: f32, fps: f32, n: usize, once: bool) -> usize {
    let i = (t * fps).max(0.0) as usize;
    if once { i.min(n - 1) } else { i % n }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_index_loops_or_stops_on_last() {
        assert_eq!(frame_index(0.0, 10.0, 6, false), 0);
        assert_eq!(frame_index(0.65, 10.0, 6, false), 0); // 6 images à 10/s: retour au début
        assert_eq!(frame_index(0.35, 10.0, 6, false), 3);
        assert_eq!(frame_index(5.0, 10.0, 6, true), 5);
        assert_eq!(frame_index(-1.0, 10.0, 6, true), 0);
    }

    #[test]
    fn plow_is_forced_only_when_pile_is_tall_and_allowed() {
        assert_eq!(pick_kind(true, true, 0.0), ActKind::Plow);
        assert_ne!(pick_kind(false, true, 0.99), ActKind::Plow);
        for r in [0.0, 0.3, 0.6, 0.99] {
            assert_ne!(pick_kind(false, false, r), ActKind::Plow, "délai minimum non respecté");
        }
    }

    #[test]
    fn every_activity_can_be_drawn() {
        let kinds: Vec<ActKind> = (0..100).map(|i| pick_kind(true, false, i as f32 / 100.0)).collect();
        for k in [ActKind::Chimney, ActKind::Reindeer, ActKind::Plow] {
            assert!(kinds.contains(&k), "{k:?} jamais tiré");
        }
    }

    #[test]
    fn hole_follows_the_eruption() {
        let mut a = Activity::new(ActKind::Chimney, 0, (0.0, 1000.0, 900.0));
        assert!(a.hole().is_none());
        a.prop_x = 300.0;
        a.prop_amt = 0.5;
        assert_eq!(a.hole(), Some((300.0, CHIMNEY_HW * 0.5)));
        a.prop_amt = 0.0;
        a.prop_dir = -1.0; // en train de s'enfoncer: encore présent
        assert!(a.present());
    }

    #[test]
    fn timings_are_consistent_with_the_atlas() {
        assert!(DEER_SINK_T > 6.0 / LEAVE_FPS, "le monticule doit s'attarder après les 6 images");
        assert!(PLOW_FRONT > 50.0 && PLOW_FRONT < 150.0);
        assert!(DEER_GAP > 20.0 && DEER_GAP < WALK_GAP, "le père Noël doit s'approcher, pas reculer");
        assert!(ATLAS_K > 0.3 && ATLAS_K < 1.2, "échelle des images d'Activité aberrante: {ATLAS_K}");
        assert!((SANTA_STAND_H * ATLAS_K - 81.0).abs() < 0.5, "père Noël debout ≈ 81 px");
    }

    #[test]
    fn walking_and_activity_santa_have_the_same_size_on_screen() {
        let (walk, stand) = (SANTA_WALK.h * crate::characters::SANTA_K, SANTA_STAND_H * ATLAS_K);
        assert!((walk - stand).abs() < 3.0, "marche {walk} px, Activités {stand} px");
        // Le bout des rênes est sur le bord droit du traîneau, les rennes de galop ont un collier dans leur image.
        assert!(SLEIGH_TIP.0 > SLEIGH.w * 0.9 && SLEIGH_TIP.1 < SLEIGH.h);
        assert!(DEER_COLLAR.0 < REINDEER.w && DEER_COLLAR.1 < REINDEER.h);
    }

    #[test]
    fn ground_follows_bars_fast_enough() {
        // La transition de hauteur entre deux barres ne doit pas être plus lente que le père Noël (pas de glissement sous les pieds).
        assert!(GROUND_EASE >= PLOW_SPEED && GROUND_EASE > 0.0);
    }

    #[test]
    fn frame_counts_match_the_sheets() {
        let counts = [
            (DEER_EMERGE.frames, 7),
            (DEER_IDLE.frames, 6),
            (DEER_PLAY.frames, 6),
            (DEER_LEAVE.frames, 6),
            (SANTA_CHIMNEY_OUT.frames, 7),
            (SANTA_LAND.frames, 4),
            (SANTA_SURPRISED.frames, 5),
            (SANTA_PUSH.frames, 10),
            (SANTA_WALK.frames, 8),
            (REINDEER.frames, 4),
        ];
        for (got, want) in counts {
            assert_eq!(got, want);
        }
        // Le renne normalisé ne doit pas dépasser largement le père Noël debout (sinon erreur d'échelle).
        assert!(DEER_IDLE.h < SANTA_STAND_H * 1.6);
    }
}
