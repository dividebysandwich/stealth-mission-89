//! The F-35's helmet in its CUES mode (`HmdMode::Cues`, the default): the targets it knows of
//! marked where they are, anywhere in view and not only on the visor near the line of sight
//! (the real helmet's distributed aperture sees through the airframe): the aircraft on the
//! displays by their identity (`Contact::identity`: a hostile's diamond, an unknown's square, a
//! friend's circle), the threat radars' triangles with their RWR symbols, ships, the mission's
//! targets' boxes and the ground lock, the locked one's range under it.
//!
//! Each cue is a small quad on the head with a canvas of its own, drawn with the visor's
//! material (`HmdMaterial`): collimated (each fragment shows the canvas in the direction it is
//! seen in), so it stays on its target in both eyes of a headset, and over the cockpit.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;

use crate::aircraft::Hmd;
use crate::camera::{View, ViewState};
use crate::canvas::{Canvas, CanvasTexture};
use crate::cockpit3d::hud_glass::HmdMaterial;
use crate::flight::{Aircraft, Player};
use crate::font::{Align, stroke_text_at};
use crate::hmd::{DISTANCE, Eyes, Heads, HmdMode, INK, PEN, SCALE, TEXT, diamond, head_camera};
use crate::mfd::{Contact, ContactKind, ContactRef, Contacts};
use crate::settings::Settings;
use crate::world::{FloatingOrigin, Theater, WorldPos, wu_to_bevy};

/// A cue's canvas, and where on it its symbol's middle is (pixels; the label under it).
const W: usize = 160;
const H: usize = 72;
const MID: Vec2 = Vec2::new(80.0, 26.0);
/// The symbols' size (pixels from the middle; at `SCALE` about half a degree).
const R: f32 = 11.0;
/// The most cues shown (the locked one and the nearest first).
const MOST: usize = 40;
/// Farthest shown (m): aircraft, and what is on the ground or the sea.
const AIR_REACH: f64 = 150_000.0;
const GROUND_REACH: f64 = 60_000.0;
/// Shown only this far in front of the head's plane (the tangent of the cue's angle off the
/// line of sight at most 1 / this): beyond about 78 degrees it is out of any view.
const FRONT: f32 = 0.2;

/// What a cue shows (its canvas is drawn again when this changes).
#[derive(Debug, Clone, PartialEq)]
enum Symbol {
    /// An aircraft or a drone: friend, hostile, unknown.
    Air(Option<bool>),
    /// A threat radar with its RWR symbol.
    Threat(String),
    Ship,
    /// A mission target.
    Target,
    /// The ground lock away from any contact.
    Point,
}

#[derive(Debug, Clone, PartialEq)]
struct Look {
    symbol: Symbol,
    /// The locked one's range (nautical miles), else nothing.
    label: String,
    locked: bool,
}

#[derive(Component)]
pub struct Cue {
    look: Option<Look>,
}

/// One cue this frame: where it is (Bevy world) and what it shows.
struct Wanted {
    at: DVec3,
    look: Look,
    range: f64,
}

/// Places the cues on the targets in view (from the head as drawn this frame), spawning and
/// hiding them as needed.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn cues(
    mut commands: Commands,
    settings: Res<Settings>,
    view: Res<ViewState>,
    eyes: Eyes,
    heads: Heads,
    globals: Query<&GlobalTransform, Without<Cue>>,
    mut q: Query<(
        Entity,
        &mut Cue,
        &mut CanvasTexture,
        &MeshMaterial3d<HmdMaterial>,
        &mut Transform,
        &mut GlobalTransform,
        &mut Visibility,
        Option<&ChildOf>,
    )>,
    contacts: Res<Contacts>,
    aircraft: Query<(&Aircraft, &WorldPos), With<Player>>,
    (theater, origin): (Option<Res<Theater>>, Res<FloatingOrigin>),
    mut materials: ResMut<Assets<HmdMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut quad: Local<Option<Handle<Mesh>>>,
) {
    let shown = settings.aircraft.spec().hmd == Hmd::Hmds
        && settings.hmd_mode == HmdMode::Cues
        && matches!(view.view, View::Cockpit | View::LookLeft | View::LookRight | View::LookRear);
    let head = head_camera(&eyes, &heads).filter(|_| shown);
    let (Some(head), Ok((a, _))) = (head, aircraft.single()) else {
        for (.., mut vis, _) in &mut q {
            vis.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let Ok(head_gt) = globals.get(head) else { return };
    let eye = head_gt.translation().as_dvec3() + origin.origin;
    let to_head = head_gt.compute_transform().rotation.inverse();
    let wanted = wanted(&contacts, a, eye, theater.as_deref());
    // Enough cues, spawned on the head (shown from the next frame).
    let have = q.iter().count();
    let quad = quad.get_or_insert_with(|| {
        // The canvas's size on the tangent plane at the quad's distance, a little larger (the
        // shader leaves the rest clear).
        let size = Vec2::new(W as f32, H as f32) / SCALE * DISTANCE * 1.2;
        meshes.add(Rectangle::from_size(size))
    });
    for _ in have..wanted.len().min(MOST) {
        let tex = CanvasTexture::coverage(Canvas::new(W, H), &mut images);
        let material = materials.add(HmdMaterial {
            tint: Vec4::ZERO,
            image: tex.image.clone(),
            proj: Vec4::new(MID.x, MID.y, SCALE, SCALE),
            style: Vec4::new(1.0, 1.0, 0.0, 0.0),
            video: None,
            video_proj: Vec4::ZERO,
            mark: Default::default(),
            ink_depth: false,
        });
        let cue = commands
            .spawn((
                Cue { look: None },
                tex,
                Mesh3d(quad.clone()),
                MeshMaterial3d(material),
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(crate::camera::MAIN_LOD_LAYER),
                NoFrustumCulling,
                NotShadowCaster,
            ))
            .id();
        commands.entity(head).add_child(cue);
    }
    let mut next = wanted.into_iter().take(MOST).filter_map(|w| {
        let d = to_head * (w.at - eye).as_vec3().try_normalize()?;
        (-d.z >= FRONT).then_some((Vec2::new(d.x, d.y) / -d.z, w.look))
    });
    for (e, mut cue, mut tex, material, mut tf, mut gtf, mut vis, parent) in &mut q {
        if parent.map(|p| p.parent()) != Some(head) {
            commands.entity(head).add_child(e);
        }
        let Some((t, look)) = next.next() else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        if cue.look.as_ref() != Some(&look) {
            draw(&mut tex.canvas, &look);
            tex.dirty = true;
            cue.look = Some(look);
        }
        // The canvas's middle on the tangent plane, its symbol on the target's direction `t`.
        let centre = Vec2::new(W as f32, H as f32) / 2.0;
        let off = Vec2::new(centre.x - MID.x, MID.y - centre.y) / SCALE;
        let local = ((t + off) * DISTANCE).extend(-DISTANCE);
        *tf = Transform::from_translation(local);
        *gtf = *head_gt * GlobalTransform::from(*tf);
        // The symbol's middle in the direction (t.x, t.y, -1) (the shader: x right, y down).
        let proj = Vec4::new(MID.x - SCALE * t.x, MID.y + SCALE * t.y, SCALE, SCALE);
        if let Some(mut m) = materials.get_mut(&material.0)
            && m.proj != proj
        {
            m.proj = proj;
        }
        vis.set_if_neq(Visibility::Inherited);
    }
}

/// The cues wanted, the locked one first, then by range: the contacts in reach (aircraft
/// anywhere, the rest on the ground or the water) and the ground lock if no contact is.
fn wanted(contacts: &Contacts, a: &Aircraft, eye: DVec3, theater: Option<&Theater>) -> Vec<Wanted> {
    let ground = |e: f64, n: f64| {
        theater.map_or(a.ground_altitude as f64, |t| t.ground_wu(e, n, a.ground_altitude, false))
    };
    let locked = contacts.locked;
    let mut out: Vec<Wanted> = contacts
        .shown()
        .filter(|k| !k.own)
        .filter_map(|k: &Contact| {
            let symbol = match k.kind {
                ContactKind::Aircraft | ContactKind::Drone => Symbol::Air(k.identity),
                ContactKind::GroundRadar => Symbol::Threat(
                    k.threat
                        .map(|t| String::from_utf8_lossy(&t.label).trim_matches('\0').to_string())
                        .unwrap_or_default(),
                ),
                ContactKind::Ship => Symbol::Ship,
                ContactKind::Target => Symbol::Target,
                ContactKind::Missile => return None,
            };
            let air = matches!(symbol, Symbol::Air(_));
            let alt = if air { k.alt as f64 } else { ground(k.east, k.north) };
            let at = wu_to_bevy(k.east, k.north, alt);
            let range = (at - eye).length();
            if range > if air { AIR_REACH } else { GROUND_REACH } {
                return None;
            }
            let is_locked = k.target.is_some() && k.target == locked;
            Some(Wanted { at, look: look(symbol, is_locked, range), range })
        })
        .collect();
    // The ground lock on a point of its own (designated, or a vehicle).
    if let Some((e, n)) = contacts.ground_lock {
        let at = wu_to_bevy(e, n, ground(e, n));
        let on_contact = out.iter().any(|w| w.look.locked);
        if !on_contact && !matches!(locked, Some(ContactRef::Unit(_) | ContactRef::Pilot(_))) {
            let range = (at - eye).length();
            out.push(Wanted { at, look: look(Symbol::Point, true, range), range });
        }
    }
    out.sort_by(|a, b| b.look.locked.cmp(&a.look.locked).then(a.range.total_cmp(&b.range)));
    out
}

fn look(symbol: Symbol, locked: bool, range_m: f64) -> Look {
    // Tenths of a mile close in, whole miles farther out (the label changes, the canvas is
    // drawn again, only that often).
    let nm = range_m / 1852.0;
    let label = match locked {
        false => String::new(),
        true if nm < 10.0 => format!("{nm:.1}"),
        true => format!("{nm:.0}"),
    };
    Look { symbol, label, locked }
}

/// Draws a cue's symbol in the canvas's `MID`, its label under it.
fn draw(c: &mut Canvas, look: &Look) {
    c.px.fill(0);
    let p = MID;
    let r = if look.locked { R * 1.3 } else { R };
    match &look.symbol {
        Symbol::Air(Some(false)) => diamond(c, p, r, PEN),
        Symbol::Air(None) => c.frame(p - Vec2::splat(r * 0.8), p + Vec2::splat(r * 0.8), PEN, INK),
        Symbol::Air(Some(true)) => c.ring(p, r * 0.8, PEN, INK),
        Symbol::Threat(label) => {
            let (top, left, right) =
                (p - Vec2::Y * r, p + Vec2::new(-r, r * 0.8), p + Vec2::new(r, r * 0.8));
            c.polyline(&[top, right, left, top], PEN, INK);
            if !label.is_empty() {
                stroke_text_at(
                    c,
                    p.x,
                    p.y - r - 9.0,
                    label,
                    TEXT * 0.8,
                    PEN * 0.8,
                    INK,
                    Align::Centre,
                );
            }
        }
        Symbol::Ship => {
            let pts = [
                p + Vec2::new(-r, -2.0),
                p + Vec2::new(r, -2.0),
                p + Vec2::new(r * 0.6, r * 0.5),
                p + Vec2::new(-r * 0.6, r * 0.5),
                p + Vec2::new(-r, -2.0),
            ];
            c.polyline(&pts, PEN, INK);
        }
        Symbol::Target => {
            c.frame(p - Vec2::splat(r), p + Vec2::splat(r), PEN, INK);
            c.stroke(p - Vec2::X * 3.0, p + Vec2::X * 3.0, PEN, INK);
        }
        Symbol::Point => {
            c.frame(p - Vec2::splat(r), p + Vec2::splat(r), PEN, INK);
            for d in [Vec2::new(1.0, 1.0), Vec2::new(1.0, -1.0)] {
                c.stroke(p - d * r * 0.5, p + d * r * 0.5, PEN, INK);
            }
        }
    }
    // The locked one: ticks round its symbol and its range under it.
    if look.locked {
        for d in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            c.stroke(p + d * (r + 4.0), p + d * (r + 10.0), PEN, INK);
        }
    }
    if !look.label.is_empty() {
        stroke_text_at(c, p.x, p.y + r + 22.0, &look.label, TEXT, PEN * 0.85, INK, Align::Centre);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WU;

    fn contact(kind: ContactKind, north_m: f64, identity: Option<bool>, unit: usize) -> Contact {
        Contact {
            kind,
            east: 0.0,
            north: north_m / WU,
            alt: 0.0,
            heading: 0,
            friendly: identity == Some(true),
            identity,
            target: Some(ContactRef::Unit(unit)),
            threat: None,
            seen: true,
            own: false,
            jammer: false,
            speed: 0.0,
        }
    }

    /// The locked one first, then the nearer; nothing beyond reach, no missiles.
    #[test]
    fn locked_first_then_nearest() {
        let a = Aircraft::new_on_runway(1000.0);
        let mut contacts = Contacts::default();
        contacts.list = vec![
            contact(ContactKind::Aircraft, 20_000.0, None, 1),
            contact(ContactKind::Aircraft, 50_000.0, Some(false), 2),
            contact(ContactKind::Aircraft, 10_000.0, Some(true), 3),
            contact(ContactKind::Aircraft, 400_000.0, Some(false), 4),
            contact(ContactKind::Missile, 5_000.0, Some(false), 5),
        ];
        contacts.locked = Some(ContactRef::Unit(2));
        let w = wanted(&contacts, &a, DVec3::ZERO, None);
        let looks: Vec<(Symbol, bool)> =
            w.iter().map(|w| (w.look.symbol.clone(), w.look.locked)).collect();
        assert_eq!(
            looks,
            [
                (Symbol::Air(Some(false)), true),
                (Symbol::Air(Some(true)), false),
                (Symbol::Air(None), false),
            ]
        );
        assert_eq!(w[0].look.label, "27");
    }
}
