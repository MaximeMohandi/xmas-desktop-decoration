//! Simulation des Activités du père Noël (marche, cheminée, renne, chasse-neige).
use crate::prelude::*;

impl App {
    fn next_pass_delay(&mut self) -> f32 {
        (120.0 + self.rng.next() * 60.0) * FREQ_MUL[self.cfg.freq.min(2)]
    }

    /// Abandonne proprement l'Activité en cours (barre disparue ou modifiée, Overlay masqué).
    pub(crate) fn abandon_activity(&mut self) {
        if self.act.take().is_some() {
            self.next_santa = self.t + self.next_pass_delay();
        }
    }

    /// Tas « haut » sur une barre: hauteur moyenne au-delà d'une fraction de l'épaisseur max du réglage.
    fn any_pile_tall(&self) -> bool {
        let lim = PLOW_TALL * PILE_MAXS[self.cfg.pile.min(2)];
        self.live_anchors().filter(|(k, _)| **k <= 0).any(|(_, a)| !a.pile.is_empty() && a.pile.iter().sum::<f32>() / a.pile.len() as f32 >= lim)
    }

    fn plow_allowed(&self) -> bool {
        self.last_plow.map_or(true, |lp| self.t - lp >= PLOW_COOLDOWN)
    }

    fn draw_kind(&mut self) -> ActKind {
        let tall = self.any_pile_tall();
        let r = self.rng.next();
        pick_kind(self.plow_allowed(), tall, r)
    }

    /// Position aléatoire non recouverte par une fenêtre (centre et deux bords de l'élément).
    fn pick_x(&mut self, lo: f32, hi: f32, hw: f32, bar_t: f32, z: Option<usize>) -> Option<f32> {
        if hi <= lo {
            return None;
        }
        for _ in 0..16 {
            let x = lo + self.rng.next() * (hi - lo);
            if [x - hw, x, x + hw].iter().all(|&px| !covered(&self.wins, z, px, bar_t - 1.0)) {
                return Some(x);
            }
        }
        None
    }

    fn burst(&mut self, x: f32, bar_t: f32, hw: f32, n: usize) {
        snow_burst(&mut self.debris, &mut self.rng, x, bar_t - 1.0, hw, n);
    }

    /// Terrain de l'Activité: toutes les barres des tâches (tous les écrans), triées par clé (ordre stable).
    fn terrain(&self) -> Vec<(isize, (f32, f32, f32))> {
        let mut bars: Vec<(isize, (f32, f32, f32))> = self.live_anchors().filter(|(k, _)| **k <= 0).map(|(k, a)| (*k, (a.l, a.r, a.t))).collect();
        bars.sort_by_key(|(k, _)| *k);
        bars
    }

    /// Lance l'Activité sur le terrain `bars`: l'élément (cheminée, renne) surgit sur une barre tirée au hasard, à une position
    /// libre loin des extrémités (donc des jonctions entre écrans); le père Noël traverse tout le terrain.
    fn start_activity(&mut self, kind: ActKind, bars: Vec<(isize, (f32, f32, f32))>) {
        let span = bars.iter().fold((f32::MAX, f32::MIN), |(l, r), (_, b)| (l.min(b.0), r.max(b.1)));
        let first = bars.iter().min_by(|a, b| a.1 .0.total_cmp(&b.1 .0)).map(|(k, b)| (*k, *b)).unwrap();
        let mut prop: Option<(isize, (f32, f32, f32), f32)> = None;
        if kind != ActKind::Plow {
            let (lo_m, hi_m, hw) = if kind == ActKind::Chimney { (120.0, 250.0, CHIMNEY_HW) } else { (200.0, 100.0, DEER_HW) };
            let n = bars.len();
            let start = (self.rng.next() * n as f32) as usize % n;
            for o in 0..n {
                let (key, bar) = bars[(start + o) % n];
                let z = self.anchors.get(&key).and_then(|a| a.z);
                if let Some(x) = self.pick_x(bar.0 + lo_m, bar.1 - hi_m, hw, bar.2, z) {
                    prop = Some((key, bar, x));
                    break;
                }
            }
            if prop.is_none() {
                return self.give_up();
            }
        }
        let (key, bar, px) = prop.unwrap_or((first.0, first.1, 0.0));
        let mut act = Activity::new(kind, key, bar);
        act.span = span;
        act.bars = bars;
        act.gy = first.1 .2;
        act.santa = Some(span.0 - 60.0 - if kind == ActKind::Plow { PLOW_FRONT } else { 0.0 });
        let t = bar.2;
        match kind {
            ActKind::Chimney => {
                act.gy = t;
                act.prop_x = px;
                act.out_x = px + CHIMNEY_OUT_DX;
                act.phase = Phase::Rise;
                act.set_prop(1.0);
                act.santa = None;
                act.hidden_for = HIDDEN_MIN + self.rng.next() * HIDDEN_VAR;
                act.with_gift = self.rng.next() < GIFT_P;
                self.burst(px, t, CHIMNEY_HW, 18);
            }
            ActKind::Reindeer => act.prop_x = px,
            ActKind::Plow => self.last_plow = Some(self.t),
        }
        self.act = Some(act);
    }

    /// Pas de place libre sur le terrain: on réessaie bientôt.
    fn give_up(&mut self) {
        self.next_santa = self.t + 30.0;
    }

    /// Vrai si l'écran qui porte ce point est masqué (Mode plein écran).
    fn screen_hidden_at(&self, x: f32, y: f32) -> bool {
        self.surfaces.iter().any(|s| s.hidden && x >= s.rect.0 && x < s.rect.2 && y >= s.rect.1 && y < s.rect.3)
    }

    /// Le terrain a-t-il changé depuis le départ (barre disparue ou de géométrie différente), ou un des écrans traversés est-il masqué?
    fn terrain_broken(&self, act: &Activity) -> bool {
        act.bars.iter().any(|(k, (l, r, t))| {
            let ok = self.anchors.get(k).is_some_and(|an| an.present() && (l - an.l).abs() <= 2.0 && (r - an.r).abs() <= 2.0 && (t - an.t).abs() <= 2.0);
            !ok || self.screen_hidden_at((l + r) / 2.0, t + 1.0)
        })
    }

    /// Lancement (automatique ou manuel), suivi, abandon si le terrain change, si une barre disparaît ou si un écran traversé est masqué.
    pub(crate) fn update_activity(&mut self, dt: f32) {
        if self.act.as_ref().is_some_and(|a| self.terrain_broken(a)) {
            self.abandon_activity();
        }
        let due = self.act.is_none() && self.t >= self.next_santa && (self.cfg.auto_chars || self.next_santa == 0.0);
        if self.pending.is_some() || due {
            let bars = self.terrain();
            // Un écran traversé masqué (plein écran) ou aucune barre: on laisse tomber la demande, un nouveau tirage viendra plus tard.
            if bars.is_empty() || bars.iter().any(|(_, (l, r, t))| self.screen_hidden_at((l + r) / 2.0, t + 1.0)) {
                self.pending = None;
                if due {
                    self.give_up();
                }
            } else {
                let k = match self.pending.take() {
                    Some(k) => k,
                    None => self.draw_kind(),
                };
                self.act = None;
                self.start_activity(k, bars);
            }
        }
        if let Some(mut act) = self.act.take() {
            if self.step_activity(&mut act, dt) {
                self.next_santa = self.t + self.next_pass_delay();
            } else {
                self.act = Some(act);
            }
        }
    }

    /// Le père Noël marche vers la droite; renvoie sa nouvelle position (None s'il est sorti de la barre).
    fn walk_santa(act: &mut Activity, dt: f32, speed: f32, end: f32) {
        if let Some(x) = act.santa {
            let nx = x + speed * dt;
            act.dist += speed * dt;
            act.santa = if nx > end { None } else { Some(nx) };
        }
    }

    /// Un pas de simulation; renvoie vrai quand l'Activité est terminée.
    fn step_activity(&mut self, act: &mut Activity, dt: f32) -> bool {
        let (r, t) = (act.span.1, act.bar.2);
        act.timer += dt;
        // Le sol suit la barre sous les pieds du père Noël, avec une transition douce entre barres de hauteurs différentes.
        if let Some(a) = act.santa.and_then(|x| self.ground_bar(x)) {
            let d = (a.t - act.gy).clamp(-GROUND_EASE * dt, GROUND_EASE * dt);
            act.gy += d;
        }
        act.prop_t += dt;
        let hw = if act.kind == ActKind::Chimney { CHIMNEY_HW } else { DEER_HW };
        // Éruption / enfoncement de la cheminée ou du renne.
        if act.prop_dir > 0.0 {
            act.prop_amt = (act.prop_t / act.rise_t()).min(1.0);
            if act.prop_amt >= 1.0 {
                act.prop_dir = 0.0;
            }
        } else if act.prop_dir < 0.0 {
            act.prop_amt = 1.0 - (act.prop_t / act.sink_t()).min(1.0);
            if act.prop_amt <= 0.0 {
                act.prop_amt = 0.0;
                act.prop_dir = 0.0;
                self.burst(act.prop_x, t, hw, 8);
            }
        }
        let sx = act.santa.unwrap_or(f32::MAX);
        match act.phase {
            Phase::Walk => {
                let (speed, end) = if act.kind == ActKind::Plow { (PLOW_SPEED, r + 60.0 + PLOW_FRONT) } else { (SANTA_SPEED, r + 60.0) };
                Self::walk_santa(act, dt, speed, end);
                match act.kind {
                    ActKind::Reindeer if act.santa.unwrap_or(f32::MAX) >= act.prop_x - WALK_GAP => {
                        let z = self.anchors.get(&act.key).and_then(|a| a.z);
                        if covered(&self.wins, z, act.prop_x, t - 1.0) {
                            return true; // une fenêtre est venue: on renonce au renne
                        }
                        act.phase = Phase::Surprise;
                        act.timer = 0.0;
                        act.set_prop(1.0);
                        self.burst(act.prop_x, t, DEER_HW, 18);
                    }
                    ActKind::Plow => self.plow_step(act, act.santa.unwrap_or(f32::MAX)),
                    _ => {}
                }
            }
            Phase::Leave => {
                Self::walk_santa(act, dt, SANTA_SPEED, r + 60.0);
                // Après quelques pas, il s'efface en fondu.
                if act.dist >= LEAVE_WALK && act.santa.is_some() {
                    act.alpha -= dt / FADE_T;
                    if act.alpha <= 0.0 {
                        act.santa = None;
                    }
                }
                // La cheminée se réenfonce quand il s'éloigne.
                if act.kind == ActKind::Chimney && sx > act.prop_x + 130.0 && act.prop_amt >= 1.0 && act.prop_dir == 0.0 {
                    act.set_prop(-1.0);
                    self.burst(act.prop_x, t, CHIMNEY_HW, 12);
                }
            }
            Phase::Rise => {
                if act.prop_amt >= 1.0 {
                    act.phase = Phase::Hidden;
                    act.timer = 0.0;
                }
            }
            Phase::Hidden => {
                if act.timer >= act.hidden_for {
                    act.phase = Phase::Out;
                    act.timer = 0.0;
                    act.santa = Some(act.prop_x);
                }
            }
            Phase::Out => {
                if act.timer >= 7.0 / OUT_FPS {
                    act.phase = Phase::Land;
                    act.timer = 0.0;
                }
            }
            Phase::Land => {
                let u = (act.timer / LAND_DESCENT).min(1.0);
                act.santa = Some(act.prop_x + (act.out_x - act.prop_x) * u);
                if act.timer - dt < LAND_DESCENT && act.timer >= LAND_DESCENT {
                    self.burst(act.out_x, t, 14.0, 8); // la neige gicle à l'impact
                }
                if act.timer >= LAND_DESCENT + 3.0 / LAND_FPS {
                    act.timer = 0.0;
                    act.dist = 0.0;
                    if act.with_gift {
                        act.phase = Phase::Gift;
                        act.gift = Some(Gift { x: act.out_x - 32.0, a: 1.0, age: 0.0 });
                    } else {
                        act.phase = Phase::Leave;
                    }
                }
            }
            Phase::Gift => {
                if act.timer >= GIFT_T {
                    act.phase = Phase::Leave;
                }
            }
            Phase::Surprise => {
                if act.timer >= SURPRISE_T {
                    act.phase = Phase::Approach;
                    act.timer = 0.0;
                }
            }
            Phase::Approach => {
                // Il fait quelques pas jusqu'à la distance de l'interaction.
                let target = act.prop_x - DEER_GAP;
                if let Some(x) = act.santa {
                    let nx = (x + SANTA_SPEED * 0.5 * dt).min(target);
                    act.dist += nx - x;
                    act.santa = Some(nx);
                    if nx >= target {
                        act.phase = Phase::Interact;
                        act.timer = 0.0;
                    }
                }
            }
            Phase::Interact => {
                if act.timer >= INTERACT_T {
                    act.phase = Phase::Play;
                    act.timer = 0.0;
                }
            }
            Phase::Play => {
                if act.timer >= PLAY_T {
                    act.phase = Phase::Leave;
                    act.timer = 0.0;
                    act.dist = 0.0;
                    act.set_prop(-1.0);
                    self.burst(act.prop_x, t, DEER_HW, 12);
                }
            }
        }
        // Le cadeau s'efface quand le père Noël est loin.
        if let Some(g) = &mut act.gift {
            g.age += dt;
            if act.santa.map_or(true, |sx| sx > g.x + 220.0) {
                g.a -= dt * 0.8;
            }
            if g.a <= 0.0 {
                act.gift = None;
            }
        }
        act.santa.is_none() && !act.present() && act.gift.is_none() && matches!(act.phase, Phase::Walk | Phase::Leave)
    }

    /// Chasse-neige: sur chaque barre traversée, le Tas est ramené à la fine couche de départ derrière la lame, la neige raclée est projetée.
    fn plow_step(&mut self, act: &mut Activity, santa_x: f32) {
        let blade = if santa_x == f32::MAX { f32::MAX } else { santa_x + PLOW_FRONT };
        let keys: Vec<isize> = act.bars.iter().map(|(k, _)| *k).collect();
        for key in keys {
            let Some(a) = self.anchors.get_mut(&key) else { continue };
            let n = a.pile.len() as i32;
            let col_b = if blade == f32::MAX { n - 1 } else { (((blade - a.l) / COL_W) as i32).min(n - 1) };
            for i in 0..=col_b.max(-1) {
                let i = i as usize;
                let f = floor_h(a.seed | 1, i);
                let excess = a.pile[i] - f;
                if excess <= 0.0 {
                    continue;
                }
                let x = a.l + i as f32 * COL_W;
                if blade != f32::MAX && excess > 1.0 && i % 2 == 0 && self.debris.len() < 600 && !covered(&self.wins, a.z, x, a.t - 1.0) {
                    self.debris.push(Debris {
                        x,
                        y: a.t - a.pile[i],
                        vx: 60.0 + self.rng.next() * 140.0,
                        vy: -(60.0 + self.rng.next() * 160.0),
                        r: 1.5 + self.rng.next() * 2.5,
                        a: 1.0,
                    });
                }
                a.pile[i] = f;
            }
        }
    }
}
