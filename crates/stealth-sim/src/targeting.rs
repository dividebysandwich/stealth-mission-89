use crate::math::{abs16, approx, bearing, cdiv, s16};
use crate::types::*;
use crate::{Sim, ballistics};
use stealth_i18n::text;

/// The helmet-slaved Sidewinder seeker's circle: its radius round the helmet sight (rad).
pub const HELMET_SEEKER: f64 = 6.0 * std::f64::consts::PI / 180.0;
/// How far the Sidewinder's seeker head turns off the nose (rad): it follows the helmet sight
/// only that far.
pub const SEEKER_GIMBAL: f64 = 40.0 * std::f64::consts::PI / 180.0;

/// Unit vector (east, north, up) of a BAM heading and pitch.
fn bam_dir(heading: i32, pitch: i32) -> [f64; 3] {
    let rad = |a: i32| s16(a) as f64 * std::f64::consts::PI / 32768.0;
    let (h, p) = (rad(heading), rad(pitch));
    [h.sin() * p.cos(), h.cos() * p.cos(), p.sin()]
}

/// `d` turned towards `axis` (unit vectors) to within `limit` (rad) of it.
fn gimbal(d: [f64; 3], axis: [f64; 3], limit: f64) -> [f64; 3] {
    let cos = d.iter().zip(axis).map(|(a, b)| a * b).sum::<f64>();
    if cos >= limit.cos() {
        return d;
    }
    // The part of `d` across the axis (any way across when it points straight back).
    let w = [d[0] - axis[0] * cos, d[1] - axis[1] * cos, d[2] - axis[2] * cos];
    let n = w.iter().map(|v| v * v).sum::<f64>().sqrt();
    let w = if n > 1e-9 { w.map(|v| v / n) } else { [axis[1], -axis[0], 0.0] };
    let (s, c) = limit.sin_cos();
    [axis[0] * c + w[0] * s, axis[1] * c + w[1] * s, axis[2] * c + w[2] * s]
}

impl Sim {
    fn cam_off(&self, b: i32) -> i32 {
        abs16(s16(self.pl.cam_dir - b + self.pl.p.heading))
    }

    /// Range (map units) and bearing (BAM) from the player to a map point.
    pub(crate) fn range_bearing(&self, x: i32, y: i32) -> (i32, i32) {
        let dx = s16(x - self.pl.p.mx);
        let dy = s16(y - self.pl.p.my);
        (approx(dx, dy), bearing(dx, s16(-dy)))
    }

    /// Projection to the 320x200 cockpit HUD (focal length 256, boresight (160, 52); assumed to
    /// match the classic HUD projection closely). Returns
    /// (screen x, screen y, depth = -forward/8); screen None when off screen or behind.
    pub(crate) fn project(&self, x: i32, y: i32, alt: i32) -> (Option<(i32, i32)>, i32) {
        let t = &self.trig;
        let de = s16(x - self.pl.p.mx) as i64;
        let dn = -(s16(y - self.pl.p.my) as i64);
        let du = ((alt - self.pl.p.view_z) >> 5) as i64;
        let (sh, ch) = (t.sine(self.pl.p.heading) as i64, t.cosine(self.pl.p.heading) as i64);
        let (sp, cp) = (t.sine(self.pl.p.pitch) as i64, t.cosine(self.pl.p.pitch) as i64);
        let (sr, cr) = (t.sine(self.pl.p.roll) as i64, t.cosine(self.pl.p.roll) as i64);
        let q = 32767i64;
        let f = (dn * ch + de * sh) / q;
        let r = (de * ch - dn * sh) / q;
        let fwd = (f * cp + du * sp) / q;
        let up = (du * cp - f * sp) / q;
        let xs = (r * cr - up * sr) / q;
        let ys = (r * sr + up * cr) / q;
        let de92 = (-fwd / 8) as i32;
        if fwd <= 0 || xs.abs() > fwd {
            return (None, de92);
        }
        let sx = (xs * 256 / fwd) as i32 + 160;
        let syr = (ys * 256 / fwd) as i32;
        let sy = 52 - (syr - (syr >> 2));
        if !(0..=319).contains(&sx) || !(0..=199).contains(&sy) {
            return (None, de92);
        }
        (Some((sx, sy)), de92)
    }

    pub(crate) fn valid_gnd(&self) -> Option<usize> {
        let g = self.pl.gnd_lock;
        (g >= 0 && (g as usize) < self.objects.len()).then_some(g as usize)
    }

    pub(crate) fn update_targeting(&mut self, ps: &PlayerState) {
        self.hold_spi();
        self.shrike_keys();
        // Realistic avionics lock nothing by themselves: only a 'B' press picks a target (the
        // nearest-target key, the displays and the pod's designations lock on their own).
        // A pick still waiting (the lock's 0x80 bit, -1 aside) goes on as asked.
        let asked = !ps.mode_weapons || self.pl.select_req;
        let auto = |lock: i32| asked || (lock != -1 && lock & 0x80 != 0);
        if auto(self.pl.gnd_lock) {
            self.select_ground();
        }
        // With the classic avionics GND is for ground and sea targets: no aircraft is picked
        // there, and a pick pending for one is dropped.
        if self.pl.hud_mode == HudMode::Gnd && !ps.mode_weapons {
            if self.pl.air_lock != -1 && self.pl.air_lock & 0x80 != 0 {
                self.pl.air_lock = -1;
            }
        } else if auto(self.pl.air_lock) && self.seeker_sight(ps).is_none() {
            // The helmet-slaved seeker picks its own target.
            self.select_air();
        }
        self.pl.select_req = false;
        self.nearest_target(ps);
        self.shrike_radar();
        self.designate();
        self.lock_oval(ps);
        self.update_helmet_seeker(ps);
        self.update_sidearm_seeker(ps);
        self.bombsight(ps);
        if !self.update_sigint(ps) {
            self.photo(ps);
        }
        self.radio_beacon();
        self.pl.prev_fire = ps.cmd.fire;
        // An air lock found since replaces a lock on another pilot, as does his landing.
        if self.pl.air_lock >= 0 || !self.pl.pilot_lock.is_some_and(|k| self.pilot_airborne(k)) {
            self.pl.pilot_lock = None;
        }
        let t = &mut self.pl.targeting;
        t.pilot = self.pl.pilot_lock;
        t.ground = (self.pl.gnd_lock >= 0 && (self.pl.gnd_lock as usize) < self.objects.len())
            .then_some(self.pl.gnd_lock as usize);
        t.air = (self.pl.air_lock >= 0 && (self.pl.air_lock as usize) < self.flights.len())
            .then_some(self.pl.air_lock as usize);
        if let Some(g) = t.ground {
            let o = self.objects[g];
            let (r, b) = {
                let dx = s16(o.x - self.pl.p.mx);
                let dy = s16(o.y - self.pl.p.my);
                (approx(dx, dy), bearing(dx, s16(-dy)))
            };
            self.pl.targeting.range = r;
            self.pl.targeting.bearing = b;
        }
    }

    /// Ground target selection.
    fn select_ground(&mut self) {
        if self.pl.gnd_cooldown > 0 {
            self.pl.gnd_cooldown -= 1;
        }
        if self.pl.target_hold
            || !(self.pl.gnd_lock & 0x80 != 0
                && self.pl.camera_mfd
                && self.pl.gnd_cooldown == 0
                && self.pl.hud_mode != HudMode::Air
                && !self.pl.external_view)
        {
            return;
        }
        let mut best = -1;
        let base_r = 100 << (6 - self.night as i32);
        let mut best_r = self.spot_range(base_r);
        let prev = if self.pl.gnd_lock != -1 { self.pl.gnd_lock - 0x80 } else { -0x100 };
        let mut prev_r = 0;
        if self.pl.gnd_lock != -1 {
            let o = self.obj(prev);
            let (r, b) = self.range_bearing(o.x, o.y);
            prev_r = if self.cam_off(b) > 0x2000 { 0 } else { r - 1 };
        }
        for i in 0..self.objects.len() {
            let o = self.objects[i];
            let (r, b) = self.range_bearing(o.x, o.y);
            let in_win = self.cam_off(b) < 0x2000;
            if !in_win && !(self.pl.hud_mode == HudMode::Nav && prev_r > 0) {
                continue;
            }
            if i as i32 == prev || o.flags & oflags::DESTROYED != 0 || !(r < best_r && r > prev_r) {
                continue;
            }
            if r >= base_r && !self.has_intel(i) {
                continue;
            }
            if self.pl.hud_mode != HudMode::Gnd && (o.flags & 0x501) <= 1 {
                continue;
            }
            if i == 0 && (o.x == 0 || o.y == 0 || o.shape == 0) {
                continue;
            }
            if !self.player_sees(o.x, o.y, 0) {
                continue;
            }
            best = i as i32;
            best_r = r;
        }
        if best == -1 {
            if self.pl.gnd_lock == -1 {
                self.pl.gnd_cooldown = 4;
            } else {
                self.pl.gnd_lock = -1;
            }
        } else {
            self.pl.gnd_lock = best;
        }
    }

    /// Farthest ground target the player can pick: recon intelligence doubles the range for
    /// its objects (campaign).
    fn spot_range(&self, base: i32) -> i32 {
        if self.opts.campaign { base * 2 } else { base }
    }

    /// Air target selection.
    fn select_air(&mut self) {
        if self.pl.target_hold {
            return;
        }
        let mut best_r = 0x4B << (6 - self.night as i32);
        let mut best = -1;
        // A lock on another pilot stays as one on a flight unit does.
        let pilot_held = self.pl.pilot_lock.is_some_and(|k| self.pilot_airborne(k));
        let reselect = self.pl.air_lock & 0x80 != 0 && !pilot_held;
        let mut prev_r = 0;
        if reselect && self.pl.air_lock != -1 {
            let u = self
                .flights
                .get((self.pl.air_lock - 0x80).max(0) as usize)
                .copied()
                .unwrap_or_default();
            let (r, b) = self.range_bearing(u.x, u.y);
            prev_r = if self.cam_off(b) > 0x2000 { 0 } else { r };
        }
        for (j, u) in self.flights.iter().enumerate() {
            if u.flags & fflags::AIRBORNE == 0 {
                continue;
            }
            let (r, b) = self.range_bearing(u.x, u.y);
            if r >= 0x12C0 || !(reselect || r < 0x100) {
                continue;
            }
            if r < best_r
                && r > prev_r
                && !self.pl.external_view
                && u.flags & fflags::DESTROYED == 0
                && u.speed != 0
                && self.cam_off(b) < 0x2000
                && self.player_sees(u.x, u.y, u.alt)
            {
                best_r = r;
                best = j as i32;
            }
        }
        // The other pilots' aircraft by the same rules (the HUD, not a radar, finds them).
        let mut pilot = None;
        if reselect && !self.pl.external_view {
            for (k, p) in self.other_pilots() {
                let (r, b) = self.range_bearing(p.mx, p.my);
                if r < best_r
                    && r > prev_r
                    && self.cam_off(b) < 0x2000
                    && self.player_sees(p.mx, p.my, p.view_z)
                {
                    best_r = r;
                    pilot = Some(k);
                }
            }
        }
        if let Some(k) = pilot {
            self.pl.air_lock = -1;
            self.pl.pilot_lock = Some(k);
        } else if best != -1 {
            self.pl.air_lock = best;
        }
        if self.pl.air_lock & 0x80 != 0 {
            self.pl.air_lock = -1;
        }
    }

    /// Nearest enemy ahead (`Commands::nearest_target`). With the classic avionics it looks in the
    /// HUD mode as it is, and leaves it alone: AIR for aircraft, GND for ground and sea
    /// targets, NAV for any of them. With the modern ones it waits for the HUD mode to match the
    /// selected weapon (the key switches it). Same window, range and sight rules as the 'B'
    /// selection, but only hostile targets (no friendly or neutral objects, no friendly
    /// aircraft). A mission objective still to do in that window goes before nearer targets.
    fn nearest_target(&mut self, ps: &PlayerState) {
        if self.pl.nearest_req == 0 {
            return;
        }
        if !ps.mode_weapons {
            self.pl.nearest_req = 0;
            self.nearest_in_mode();
            return;
        }
        self.pl.nearest_req -= 1;
        let spec = self.selected_spec();
        // A fixed gun looks for aircraft too, a turret gun for ground targets.
        let air = (self.pl.gun_selected && !self.pl.gunship)
            || (spec > 0 && self.missile(spec).class == 7);
        let want = if air { HudMode::Air } else { HudMode::Gnd };
        if self.pl.hud_mode != want || self.pl.external_view {
            return;
        }
        self.pl.nearest_req = 0;
        self.pl.targeting.target_killed = false;
        if air {
            if let Some((j, _, _)) = self.nearest_air() {
                self.pl.air_lock = j;
            }
        } else if let Some((i, _, _)) = self.nearest_ground() {
            self.pl.gnd_lock = i;
        }
        // Nothing hostile: whatever the camera-ahead acquisition locked stays.
        let locked = if air { self.pl.air_lock >= 0 } else { self.valid_gnd().is_some() };
        if !locked {
            self.msg(text!("sim-no-target-ahead"));
        }
    }

    /// The nearest-target key with the classic avionics: in the HUD mode as it is.
    fn nearest_in_mode(&mut self) {
        if self.pl.external_view {
            return;
        }
        self.pl.targeting.target_killed = false;
        let mode = self.pl.hud_mode;
        let air = (mode != HudMode::Gnd).then(|| self.nearest_air()).flatten();
        let ground = (mode != HudMode::Air).then(|| self.nearest_ground()).flatten();
        // In NAV the better of the two: an objective first, then the nearer.
        let ground = ground.filter(|g| air.is_none_or(|a| (g.2, -g.1) >= (a.2, -a.1)));
        let air = air.filter(|_| ground.is_none());
        if let Some((j, _, _)) = air {
            self.pl.air_lock = j;
            if mode == HudMode::Nav {
                self.pl.gnd_lock = -1;
            }
        } else if let Some((i, _, _)) = ground {
            self.pl.gnd_lock = i;
            if mode == HudMode::Nav {
                self.pl.air_lock = -1;
                self.pl.pilot_lock = None;
            }
        }
        // In NAV the pick is the only lock: no automatic acquisition adds the other kind.
        if mode == HudMode::Nav && (air.is_some() || ground.is_some()) {
            self.pl.target_hold = true;
        }
        // Nothing hostile: whatever the camera-ahead acquisition locked stays.
        let locked = match mode {
            HudMode::Air => self.pl.air_lock >= 0,
            HudMode::Gnd => self.valid_gnd().is_some(),
            HudMode::Nav => self.pl.air_lock >= 0 || self.valid_gnd().is_some(),
        };
        if !locked {
            self.msg(text!("sim-no-target-ahead"));
        }
    }

    /// The nearest hostile aircraft ahead: (flight unit, range, a mission objective).
    fn nearest_air(&self) -> Option<(i32, i32, bool)> {
        let mut best: Option<(i32, i32, bool)> = None;
        let mut best_r = 0x12C0;
        let mut best_obj = false;
        for (j, u) in self.flights.iter().enumerate() {
            let (r, b) = self.range_bearing(u.x, u.y);
            let obj = self.air_objective(j);
            if u.flags & fflags::AIRBORNE != 0
                && u.flags & fflags::DESTROYED == 0
                && u.speed != 0
                && !self.friendly_unit(j, u.spec)
                && r < 0x12C0
                && (obj, -r) > (best_obj, -best_r)
                && self.cam_off(b) < 0x2000
                && self.player_sees(u.x, u.y, u.alt)
            {
                best_r = r;
                best_obj = obj;
                best = Some((j as i32, r, obj));
            }
        }
        best
    }

    /// The nearest hostile ground or sea target ahead: (object, range, a mission objective).
    fn nearest_ground(&self) -> Option<(i32, i32, bool)> {
        let base_r = 100 << (6 - self.night as i32);
        let reach = self.spot_range(base_r);
        let mut best: Option<(i32, i32, bool)> = None;
        let mut best_r = reach;
        let mut best_obj = false;
        for i in 0..self.objects.len() {
            let o = self.objects[i];
            let (r, b) = self.range_bearing(o.x, o.y);
            let obj = self.ground_objective(i);
            if o.flags & (oflags::DESTROYED | oflags::FRIENDLY | oflags::NEUTRAL) != 0
                || (r >= base_r && !self.has_intel(i))
                || (i == 0 && (o.x == 0 || o.y == 0 || o.shape == 0))
                || r >= reach
                || (obj, -r) <= (best_obj, -best_r)
                || self.cam_off(b) >= 0x2000
                || !self.player_sees(o.x, o.y, 0)
            {
                continue;
            }
            best_r = r;
            best_obj = obj;
            best = Some((i as i32, r, obj));
        }
        best
    }

    /// Object `i` is a ground objective of the mission still to do.
    fn ground_objective(&self, i: usize) -> bool {
        (0..2).any(|k| {
            let t = self.pl.targets[k];
            t.object == i as i32
                && !(5..=8).contains(&t.mission_type)
                && self.pl.pflags & (pflags::PRIMARY_DONE >> k) == 0
        })
    }

    /// Flight unit `j` is the aircraft the mission's primary objective is to shoot down.
    fn air_objective(&self, j: usize) -> bool {
        j == 0
            && (5..=8).contains(&self.pl.targets[0].mission_type)
            && self.pl.pflags & pflags::PRIMARY_DONE == 0
    }

    /// 'N' designation.
    fn designate(&mut self) {
        if self.pl.pflags & pflags::DESIGNATE == 0
            || !self.pl.camera_mfd
            || self.pl.hud_mode == HudMode::Air
        {
            return;
        }
        let pitch = self.pl.p.pitch;
        let d = if pitch < 0 {
            cdiv(self.trig.cos_mul(pitch, self.pl.p.view_z), self.trig.sin_mul(s16(-pitch), 32) + 1)
        } else {
            0x280
        };
        let x = self.pl.p.mx + self.trig.sin_mul(self.pl.p.heading, d);
        let y = self.pl.p.my - self.trig.cos_mul(self.pl.p.heading, d);
        let o = self.find_object_at(x, y);
        if o != -1 && !self.player_sees(self.obj(o).x, self.obj(o).y, 0) {
            self.msg(text!("sim-target-obscured"));
            self.pl.pflags &= !pflags::DESIGNATE;
            return;
        }
        if o != -1 && (self.pl.hud_mode != HudMode::Nav || (self.obj(o).flags & 0x501) > 1) {
            self.pl.gnd_lock = o;
            if self.smoke_src == 0 {
                self.smoke_src = -1;
            }
            self.pl.pflags &= !pflags::DESIGNATE;
        }
    }

    /// HUD tracking box / oval / LOCK.
    fn lock_oval(&mut self, ps: &PlayerState) {
        if !ps.hud_visible {
            return;
        }
        let t = &mut self.pl.targeting;
        t.lock_valid = false;
        t.in_range = false;
        t.screen = None;
        t.box_colour = 0;
        t.box_size = 0;
        let (w, count) = self.selected_weapon();
        let w = w.max(0);
        let spec = self.selected_spec();
        let (cls, lock) = if spec > 0 {
            let m = self.missile(spec);
            (m.class as i32, m.lock_range as i32)
        } else {
            (-100, 0)
        };
        let mut oval = false;
        let mut red = false;
        if self.pl.hud_mode == HudMode::Gnd && !self.pl.external_view {
            if let Some(g) = self.valid_gnd() {
                let o = self.objects[g];
                let (scr, de92) = self.project(o.x, o.y, 0);
                let mut colour = 0u8;
                let k = self.compat(w, g as i32);
                if k == 0
                    || count == 0
                    || (cls == 4 && o.unit_type == 0)
                    || (cls == 5 && !self.is_ship(g as i32))
                {
                    if spec != -1 {
                        colour = 6;
                    }
                } else if lock > de92 / -7 {
                    if spec == 28 {
                        let (r, _) = self.range_bearing(o.x, o.y);
                        let lim = (self.pl.p.view_z >> 5) * 5;
                        if lim > r && de92 < 0 {
                            oval = true;
                            if lim / 2 > r {
                                red = true;
                                colour = 0x29;
                            }
                        }
                    } else if cls != 7 {
                        let (sx, sy) = scr.unwrap_or((-1, -1));
                        if approx(sx - 0xA0, sy - 0x34) < 0x30 {
                            oval = true;
                            if lock > (-de92) >> 2 {
                                red = true;
                                colour = 0x29;
                            }
                        }
                    }
                }
                let t = &mut self.pl.targeting;
                t.screen = scr;
                t.box_colour = colour;
                t.box_size = if k != 0 { k + 5 } else { 9 };
            }
        } else if let Some((x, y, alt)) = self.air_lock_point() {
            let (scr, de92) = self.project(x, y, alt);
            let mut colour = 6;
            if count != 0 && cls == 7 {
                colour = 0;
                let (sx, sy) = scr.unwrap_or((-1, -1));
                if approx(sx - 0xA0, sy - 0x38) < 0x30 && lock > (-de92) >> 3 {
                    oval = true;
                    if lock > (-de92) >> 2 {
                        red = true;
                        colour = 0x29;
                    }
                }
            }
            let t = &mut self.pl.targeting;
            t.screen = scr;
            t.box_colour = colour;
            t.box_size = 9;
        }
        let t = &mut self.pl.targeting;
        t.lock_valid = oval;
        t.in_range = red;
        self.pl.lights.lock = oval && (red || self.frame & 1 != 0);
    }

    /// The Sidewinder seeker slaved to the helmet sight (as far as its gimbals turn,
    /// `SEEKER_GIMBAL`): the lock is the aircraft nearest the middle of its circle
    /// (`HELMET_SEEKER` round where it looks) and is broken when it leaves the circle.
    fn update_helmet_seeker(&mut self, ps: &PlayerState) {
        let spec = self.selected_spec();
        let Some(sight) = self.seeker_sight(ps) else {
            self.pl.helmet_seeker = None;
            return;
        };
        let nose = bam_dir(self.pl.p.heading, self.pl.p.pitch);
        let (mx, my, vz) = (self.pl.p.mx, self.pl.p.my, self.pl.p.view_z);
        // A lock made on purpose (the HSD cursor, the nearest target): the seeker looks at it
        // instead of the helmet sight and never breaks it.
        let held = self.air_lock_point().filter(|_| self.pl.target_hold).map(|(x, y, alt)| {
            let d = [s16(x - mx) as f64, -(s16(y - my) as f64), ((alt - vz) >> 5) as f64];
            let r = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0);
            d.map(|v| v / r)
        });
        let sight = held.unwrap_or_else(|| bam_dir(sight.heading as i32, sight.pitch as i32));
        let los = gimbal(sight, nose, SEEKER_GIMBAL);
        // Off the sight (rad) and range (map units) of a point (map units, viewZ).
        let off = |x: i32, y: i32, alt: i32| {
            let d = [s16(x - mx) as f64, -(s16(y - my) as f64), ((alt - vz) >> 5) as f64];
            let r = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0);
            let cos = d.iter().zip(los).map(|(a, b)| a * b).sum::<f64>() / r;
            (cos.clamp(-1.0, 1.0).acos(), r)
        };
        // Off the sight and range of a point in the circle, seen through the weather.
        let seen = |x: i32, y: i32, alt: i32| {
            let (a, r) = off(x, y, alt);
            (a < HELMET_SEEKER && self.player_sees(x, y, alt)).then_some((a, r))
        };
        let unit = |u: &FlightUnit| {
            (u.flags & fflags::AIRBORNE != 0 && u.flags & fflags::DESTROYED == 0 && u.speed != 0)
                .then(|| seen(u.x, u.y, u.alt))
                .flatten()
        };
        let air = usize::try_from(self.pl.air_lock).ok().and_then(|i| self.flights.get(i));
        let air = air.map(unit);
        let pilot = self.pl.pilot_lock.filter(|&k| self.pilot_airborne(k)).map(|k| {
            let p = &self.pilot_ref(k as usize).p;
            seen(p.mx, p.my, p.view_z)
        });
        let mut range = air.flatten().or(pilot.flatten()).map(|(_, r)| r);
        // Nothing locked: the aircraft (or other pilot) nearest the middle of the circle; the
        // seeker tells no friend from foe.
        let best = (range.is_none() && held.is_none()).then(|| {
            let units =
                self.flights.iter().enumerate().filter_map(|(j, u)| Some((Ok(j), unit(u)?)));
            let pilots = self
                .other_pilots()
                .into_iter()
                .filter_map(|(k, p)| Some((Err(k), seen(p.mx, p.my, p.view_z)?)));
            units
                .chain(pilots)
                .filter(|&(_, (_, r))| r < 0x12C0 as f64)
                .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
        });
        // A lock of its own that leaves the circle is broken.
        if held.is_none() && air == Some(None) {
            self.pl.air_lock = -1;
        }
        if held.is_none() && pilot == Some(None) {
            self.pl.pilot_lock = None;
        }
        if let Some((who, (_, r))) = best.flatten() {
            self.pl.target_hold = false;
            match who {
                Ok(j) => {
                    self.pl.air_lock = j as i32;
                    self.pl.pilot_lock = None;
                }
                Err(k) => {
                    self.pl.air_lock = -1;
                    self.pl.pilot_lock = Some(k);
                }
            }
            range = Some(r);
        }
        // The oval as on the HUD: the lock within twice the missile's lock range, red within it.
        let lock = self.missile(spec).lock_range as f64 * 32.0;
        self.pl.helmet_seeker = Some(los);
        let t = &mut self.pl.targeting;
        t.lock_valid = range.is_some_and(|r| r < lock * 2.0);
        t.in_range = range.is_some_and(|r| r < lock);
        self.pl.lights.lock = t.lock_valid && (t.in_range || self.frame & 1 != 0);
    }

    /// What the trigger fires (selected and aboard) is an anti-radiation missile whose seeker
    /// chooses its radar (`shrike_radar`, `shrike_keys`): the Shrike, and in the A-6, which has
    /// no display of the radars on the air, the HARM.
    pub(crate) fn shrike_selected(&self) -> bool {
        let (w, count) = self.selected_weapon();
        let seeker = w == SHRIKE_WEAPON || (w == HARM_WEAPON && self.pl.intruder);
        seeker && count > 0 && !self.pl.gun_selected
    }

    /// The radar site the seeker of such a missile has in GND (the cockpit's radar warning
    /// scope boxes it); None with another weapon or no radar.
    pub fn seeker_radar(&self) -> Option<usize> {
        let seeking = self.shrike_selected() && self.pl.hud_mode == HudMode::Gnd;
        self.valid_gnd().filter(|&g| seeking && self.hostile_site(g))
    }

    /// Object `i` is a hostile radar site still standing.
    fn hostile_site(&self, i: usize) -> bool {
        self.objects.get(i).is_some_and(|o| {
            o.unit_type != 0
                && i < self.ground_units
                && o.flags & (oflags::DESTROYED | oflags::FRIENDLY | oflags::NEUTRAL) == 0
        })
    }

    /// Range and bearing of object `i` if the selected missile's seeker can hear a radar
    /// there: within its reach, in sight over the hills.
    fn shrike_hears(&self, i: usize) -> Option<(i32, i32)> {
        let lock = self.missile(self.selected_spec()).lock_range as f64;
        let reach = 2.0 * crate::dlz::GROUND_LOCK * lock;
        let o = self.objects[i];
        let (r, b) = self.range_bearing(o.x, o.y);
        let own = (self.pl.p.mx, self.pl.p.my, self.pl.p.alt);
        ((r as f64) < reach && self.sight_from_ground(o.x, o.y, own)).then_some((r, b))
    }

    /// The radars on the air the selected missile's seeker hears within 45 degrees of the nose: (range,
    /// object), the nearest first.
    fn shrike_radars(&self) -> Vec<(i32, usize)> {
        let heading = self.pl.p.heading;
        let mut radars: Vec<(i32, usize)> = (0..self.ground_units)
            .filter(|&i| self.hostile_site(i) && !self.site_silent(i))
            .filter_map(|i| {
                let (r, b) = self.shrike_hears(i)?;
                (abs16(s16(b - heading)) < 0x2000).then_some((r, i))
            })
            .collect();
        radars.sort_unstable();
        radars
    }

    /// The target keys with such a missile selected (`shrike_selected`) in GND choose among the radars its seeker
    /// hears, not among everything on the ground: the nearest-target key the nearest one, the
    /// next-target key the next one farther out (after the farthest the nearest again). The
    /// choice is held (`shrike_radar`).
    fn shrike_keys(&mut self) {
        let (nearest, step) = (self.pl.nearest_req > 0, self.pl.select_req);
        if !(nearest || step)
            || !self.shrike_selected()
            || self.pl.hud_mode != HudMode::Gnd
            || self.pl.external_view
        {
            return;
        }
        self.pl.nearest_req = 0;
        self.pl.select_req = false;
        // The next-target key marked the locks for a search: the one before it.
        let before = self.pl.targeting.ground;
        if self.pl.air_lock & 0x80 != 0 {
            self.pl.air_lock = -1;
        }
        let radars = self.shrike_radars();
        let at = before.and_then(|g| radars.iter().position(|&(_, i)| i == g));
        let pick = match at {
            Some(k) if step => radars.get((k + 1) % radars.len()),
            _ => radars.first(),
        };
        self.pl.targeting.target_killed = false;
        self.pl.pflags &= !pflags::DESIGNATE;
        if let Some(&(_, i)) = pick {
            self.pl.gnd_lock = i as i32;
            self.pl.target_hold = true;
        } else {
            // None on the air ahead: the seeker goes on looking by itself.
            self.pl.gnd_lock = -1;
            self.msg(text!("sim-no-target-ahead"));
        }
    }

    /// Such a missile selected (`shrike_selected`): its seeker picks the radar it goes for by
    /// itself (no target key needed). A radar locked on purpose (the target keys, the targeting pod, a display)
    /// within its reach it keeps; a point or other object locked on purpose gives way to the
    /// emitting radar nearest it (within `SHRIKE_SPOT_RADIUS`); with nothing locked, the lock
    /// out of reach, or no radar at the point, the nearest emitting radar within 45 degrees of
    /// the nose. A lock cleared (`Commands::clear_target`) stays cleared.
    fn shrike_radar(&mut self) {
        if !self.shrike_selected() || self.pl.hud_mode == HudMode::Air || self.pl.external_view {
            return;
        }
        let site = |i: usize| self.hostile_site(i);
        let emitting = |i: usize| site(i) && !self.site_silent(i);
        let heard = |i: usize| self.shrike_hears(i);
        let current = self.valid_gnd();
        let held = self.pl.target_hold;
        if held && current.is_none() {
            return;
        }
        // A radar within reach: kept (one held on purpose through its silent moments).
        if current.is_some_and(|g| (emitting(g) || (held && site(g))) && heard(g).is_some()) {
            return;
        }
        // A point or object locked on purpose: the emitting radar nearest it.
        let spot = current.filter(|&g| held && !site(g)).map(|g| {
            let o = self.objects[g];
            match self.pl.spi.filter(|_| g == 0) {
                Some(p) => p,
                None => (o.x, o.y),
            }
        });
        let at_spot = spot.and_then(|(x, y)| {
            (0..self.ground_units)
                .filter(|&i| emitting(i) && heard(i).is_some())
                .map(|i| (i, approx(s16(self.objects[i].x - x), s16(self.objects[i].y - y))))
                .filter(|&(_, d)| d <= SHRIKE_SPOT_RADIUS)
                .min_by_key(|&(_, d)| d)
        });
        let pick =
            at_spot.map(|(i, _)| i).or_else(|| self.shrike_radars().first().map(|&(_, i)| i));
        if let Some(i) = pick {
            self.pl.gnd_lock = i as i32;
            self.pl.nearest_req = 0;
            self.pl.targeting.target_killed = false;
            self.pl.pflags &= !pflags::DESIGNATE;
        }
    }

    /// The Sidearm's visual mode: its seeker looks along the helmet sight (as far as its gimbals
    /// turn) or, without one, along the HUD's boresight, and locks the radar nearest the middle
    /// of its circle (`HELMET_SEEKER` round where it looks) that is on the air and in sight of
    /// it over the hills, as the Sidewinder's locks an aircraft. It keeps its radar while that is
    /// in the circle, through the moments it falls silent, and loses it when it leaves. A lock
    /// made on purpose (the HARM display, the HSD) it looks at instead. The oval as for the
    /// Sidewinder: the radar within twice the LOCK oval's reach, red (the tone) within it.
    fn update_sidearm_seeker(&mut self, ps: &PlayerState) {
        let (w, count) = self.selected_weapon();
        if w != SIDEARM_WEAPON
            || count <= 0
            || self.pl.gun_selected
            || self.pl.hud_mode != HudMode::Gnd
            || self.pl.external_view
        {
            self.pl.sidearm_seeker = None;
            return;
        }
        let nose = bam_dir(self.pl.p.heading, self.pl.p.pitch);
        let (mx, my, vz) = (self.pl.p.mx, self.pl.p.my, self.pl.p.view_z);
        // Direction (east, north, up) and range (map units) of a radar.
        let to = |o: &GroundObject| {
            let d = [s16(o.x - mx) as f64, -(s16(o.y - my) as f64), -((vz >> 5) as f64)];
            let r = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0);
            (d.map(|v| v / r), r)
        };
        let radar = |i: usize| {
            self.objects.get(i).filter(|o| {
                o.unit_type != 0
                    && i < self.ground_units
                    && o.flags & (oflags::DESTROYED | oflags::FRIENDLY | oflags::NEUTRAL) == 0
            })
        };
        let held = self
            .valid_gnd()
            .filter(|_| self.pl.target_hold)
            .and_then(|g| radar(g).map(|o| to(o).0));
        let sight = ps.helmet.map(|h| bam_dir(h.heading as i32, h.pitch as i32)).unwrap_or(nose);
        let los = gimbal(held.unwrap_or(sight), nose, SEEKER_GIMBAL);
        // Off the middle of the circle (rad) and range of radar `i` in it, heard over the hills.
        let heard = |i: usize| {
            let o = radar(i)?;
            let (d, r) = to(o);
            let cos = d.iter().zip(los).map(|(a, b)| a * b).sum::<f64>();
            let off = cos.clamp(-1.0, 1.0).acos();
            (off < HELMET_SEEKER && self.sight_from_ground(o.x, o.y, (mx, my, self.pl.p.alt)))
                .then_some((off, r))
        };
        let reach = crate::dlz::GROUND_LOCK * self.missile(SIDEARM_SPEC).lock_range as f64;
        let mut lock = self.valid_gnd().and_then(|g| Some((g, heard(g)?)));
        // Nothing in the circle: the radar on the air nearest its middle.
        let drop = held.is_none() && lock.is_none();
        let own = self.valid_gnd().is_some_and(|g| radar(g).is_some());
        if drop {
            lock = (0..self.ground_units)
                .filter(|&i| !self.site_silent(i))
                .filter_map(|i| Some((i, heard(i)?)))
                .filter(|&(_, (_, r))| r < 2.0 * reach)
                .min_by(|a, b| a.1.0.total_cmp(&b.1.0));
            if let Some((i, _)) = lock {
                self.pl.gnd_lock = i as i32;
            } else if own {
                self.pl.gnd_lock = -1;
            }
        }
        // Seen only while it transmits.
        let range = lock.filter(|&(g, _)| !self.site_silent(g)).map(|(_, (_, r))| r);
        self.pl.sidearm_seeker = Some(los);
        if ps.helmet.is_some() {
            self.pl.helmet_seeker = Some(los);
        }
        let t = &mut self.pl.targeting;
        t.lock_valid = range.is_some_and(|r| r < 2.0 * reach);
        t.in_range = range.is_some_and(|r| r < reach);
        self.pl.lights.lock = t.lock_valid && (t.in_range || self.frame & 1 != 0);
    }

    /// The helmet sight the selected Sidewinders' or Stingers' seeker follows (in the air-to-air
    /// mode, from the cockpit of an aircraft with a helmet-mounted display: only those send a
    /// sight). Only the IR missiles': the AIM-120 and the rest lock as on the HUD.
    fn seeker_sight(&self, ps: &PlayerState) -> Option<PodAim> {
        let spec = self.selected_spec();
        let (_, count) = self.selected_weapon();
        ps.helmet.filter(|_| {
            crate::types::ir_aam(spec)
                && count > 0
                && self.pl.hud_mode == HudMode::Air
                && !self.pl.external_view
        })
    }

    /// The air lock in the HUD (map x, y and viewZ): the locked flight unit or other pilot.
    pub(crate) fn air_lock_point(&self) -> Option<(i32, i32, i32)> {
        if self.pl.hud_mode != HudMode::Air || self.pl.external_view {
            return None;
        }
        if let Some(u) = usize::try_from(self.pl.air_lock).ok().and_then(|i| self.flights.get(i)) {
            return Some((u.x, u.y, u.alt));
        }
        let k = self.pl.pilot_lock.filter(|&k| self.pilot_airborne(k))?;
        let p = &self.pilot_ref(k as usize).p;
        Some((p.mx, p.my, p.view_z))
    }

    /// Where the selected bomb would land if released now (map units with fractions; None
    /// without a ballistic bomb selected or on the ground).
    pub(crate) fn bomb_impact(&self) -> Option<(f64, f64)> {
        let k = ballistics::drag(self.selected_spec(), self.opts.fix_classic_bugs)?;
        let v =
            ballistics::release_velocity(self.pl.p.heading, self.pl.p.velocity, self.pl.p.climb);
        let (d, _) = ballistics::impact(
            v,
            k,
            self.pl.p.alt as f64 - ballistics::RELEASE_DROP,
            1.0 / self.fs as f64,
        )?;
        Some((
            (self.pl.p.wx as f64 + d[0]) / 32.0,
            ((0x100000 - self.pl.p.wy) as f64 + d[1]) / 32.0,
        ))
    }

    /// Bombsights: CCIP and ranging bar for free-fall / retarded bombs. The impact
    /// point is where the bomb's path meets the ground ([`ballistics`]), not an estimate from
    /// the release altitude and pitch.
    fn bombsight(&mut self, ps: &PlayerState) {
        self.pl.targeting.ccip = None;
        self.pl.targeting.ranging_bar = None;
        self.pl.targeting.ccrp_release = None;
        if self.pl.hud_mode != HudMode::Gnd {
            return;
        }
        let spec = self.selected_spec();
        let Some((ix, iy)) = self.bomb_impact() else { return };
        if ps.ccrp {
            // The ranging bar closes to the release cue as the release point comes up.
            if let Some((_, secs)) = self.ccrp_solution(ps) {
                let frames = (secs * self.fs as f64).round() as i32;
                self.pl.targeting.ccrp_release = Some(frames);
                self.pl.targeting.ranging_bar =
                    Some(((frames / 4).clamp(0, 0x40), frames < 3 * self.fs));
            }
            return;
        }
        let p = (ix.floor() as i32, iy.floor() as i32);
        self.pl.targeting.ccip = Some(p);
        if let Some(g) = self.valid_gnd() {
            let o = self.objects[g];
            let vz = self.pl.p.view_z;
            let bar = (approx(p.0 - o.x, p.1 - o.y) >> 3).clamp(0, 0x40);
            let flash =
                if spec == 30 { 2 * (1500 - self.pl.p.knots) > vz } else { self.pl.p.knots > vz };
            self.pl.targeting.ranging_bar = Some((bar, flash));
        }
    }

    /// Camera photo. The F-14's TARPS pod and the A-6's camera (`fixed_camera`) have no camera
    /// page and no lock to aim with: they look down ahead of the nose and photograph whatever
    /// recon target is in view, and the back seat's camera button (`photo`) takes a frame
    /// whatever weapon is selected.
    fn photo(&mut self, ps: &PlayerState) {
        if self.pl.photo_timer > 0 {
            self.pl.photo_timer -= 1;
        }
        let spec = self.selected_spec();
        self.pl.targeting.photo = self.photo_cue(spec);
        let fixed = self.fixed_camera();
        let button = ps.cmd.photo && fixed && self.camera_aboard();
        let aimed = fixed || (self.pl.camera_mfd && self.pl.gnd_lock != -1);
        if !((spec == -1 || button) && self.pl.pflags & pflags::BAY_OPEN != 0 && aimed) {
            self.pl.pflags &= !pflags::CAMERA_VIEW;
            return;
        }
        self.pl.pflags |= pflags::CAMERA_VIEW;
        let lock = self.pl.gnd_lock & 0x7F;
        let mut in_view = 0;
        for k in 0..2 {
            let t = if fixed { self.pl.targets[k].object } else { lock };
            if self.photo_aim(k, t).is_some_and(|(r, aim)| r + aim < self.photo_limit()) {
                in_view |= k + 1;
            }
        }
        let shutter = (spec == -1 && (ps.cmd.fire || self.pl.prev_fire)) || button;
        if self.pl.photo_timer == 0 && shutter {
            self.pl.photo_timer = 4;
            self.pl.photo_frames += 1;
            self.msg(text!("sim-frame", frame = self.pl.photo_frames));
            self.sound(0x12, 2);
            self.emit(SimEvent::PhotoTaken { frame: self.pl.photo_frames });
        }
        if self.pl.photo_timer == 3 && in_view != 0 {
            self.msg(text!("sim-target-photographed"));
            if in_view & 1 != 0 && self.pl.pflags & pflags::PRIMARY_DONE == 0 {
                self.mark_target_reached(0);
                self.log_event(0x8A, self.pl.targets[0].object);
            }
            if in_view & 2 != 0 && self.pl.pflags & pflags::SECONDARY_DONE == 0 {
                self.mark_target_reached(1);
                self.log_event(0x4A, self.pl.targets[1].object);
            }
        }
    }

    /// The camera is a fixed one without a camera page (the F-14's TARPS, the A-6's).
    fn fixed_camera(&self) -> bool {
        self.pl.tomcat || self.pl.intruder
    }

    /// A camera is aboard.
    pub(crate) fn camera_aboard(&self) -> bool {
        self.pl.bays.iter().any(|&(w, n)| {
            n > 0
                && w >= 0
                && self.weapon_types.get(w as usize).is_some_and(|t| t.spec as i32 == -1)
        })
    }

    /// A frame photographs a recon target when its range and the aiming error add up to less
    /// than this.
    fn photo_limit(&self) -> i32 {
        (4 - self.diff) << 7
    }

    /// Range and aiming error (heading and pitch off the camera's line, which looks down
    /// 0x6EF below the nose) to object `t` when it is the intact photo target of slot `k`.
    fn photo_aim(&self, k: usize, t: i32) -> Option<(i32, i32)> {
        let ts = self.pl.targets[k];
        if ts.mission_type != 1 || ts.object != t || self.obj(t).flags & oflags::DESTROYED != 0 {
            return None;
        }
        let o = self.obj(t);
        let (r, b) = self.range_bearing(o.x, o.y);
        let a = abs16(s16(b - self.pl.p.heading)) >> 4;
        let bb = abs16(s16(bearing(-(self.pl.p.view_z >> 5), r) - self.pl.p.pitch + 0x6EF)) >> 4;
        Some((r, a + bb))
    }

    /// The HUD's recon cue for the ground lock when it is a photo target still to take.
    fn photo_cue(&self, spec: i32) -> Option<PhotoCue> {
        let t = self.pl.gnd_lock;
        if !(0..0x80).contains(&t) {
            return None;
        }
        let done = [pflags::PRIMARY_DONE, pflags::SECONDARY_DONE];
        let (range, aim) =
            (0..2).filter(|&k| self.pl.pflags & done[k] == 0).find_map(|k| self.photo_aim(k, t))?;
        let needs = if spec != -1 {
            PhotoNeeds::Camera
        } else if self.pl.pflags & pflags::BAY_OPEN == 0 {
            PhotoNeeds::BayOpen
        } else if !self.pl.camera_mfd && !self.fixed_camera() {
            PhotoNeeds::CameraPage
        } else {
            PhotoNeeds::Nothing
        };
        Some(PhotoCue { range, aim, limit: self.photo_limit(), needs })
    }

    /// Radio beacon / "Drop supplies now".
    fn radio_beacon(&mut self) {
        let per = 8 * self.fs;
        if per == 0 || self.frame % per != 0 {
            return;
        }
        for k in 0..2 {
            let ts = self.pl.targets[k];
            if ts.code & 0x10 == 0 || self.mission_tick >= self.pl.deadline {
                continue;
            }
            let o = self.obj(ts.object);
            let (r, _) = self.range_bearing(o.x, o.y);
            if r < 0xC80 {
                let b = bearing(s16(o.x - self.pl.p.mx), s16(self.pl.p.my - o.y)) / 0xB6;
                self.msg(text!("sim-beacon", bearing = b.to_string()));
                if r < 0x100 && self.pl.bays.iter().any(|b| b.0 == SPECIAL_EQUIPMENT && b.1 != 0) {
                    self.msg(text!("sim-drop-supplies"));
                }
            }
        }
    }
}
