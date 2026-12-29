//! An aircraft as its file describes it (FGFDMExec::LoadModel, and the Load of FGAircraft,
//! FGMassBalance, FGGroundReactions, FGPropulsion and FGAerodynamics).

use std::collections::HashMap;

use anyhow::{Context, Result, bail, ensure};
use glam::{DMat3, DVec3};
use roxmltree::{Document, Node, ParsingOptions};

use crate::function::Function;
use crate::gear::Contact;
use crate::props::{Names, P};
use crate::propulsion::Engine;
use crate::rotor::Rotor;
use crate::xml::{child, children, location, number, parse};

/// The axes a file gives its aerodynamic forces or moments in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axes {
    Body,
    /// Drag, side, lift against the wind.
    Wind,
    Stability,
    AxialNormal,
}

/// A weight at a place (lbs; structural, inches).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mass {
    pub weight: f64,
    pub at: DVec3,
}

/// An aircraft type's data. Read once, shared by every aircraft of the type.
#[derive(Debug, Clone)]
pub struct Model {
    pub name: String,
    /// ft^2, ft.
    pub wing_area: f64,
    pub span: f64,
    pub chord: f64,
    /// Where the aerodynamic forces act: structural, inches.
    pub(crate) aero_ref: DVec3,
    /// lbs, without fuel and stores.
    pub empty_weight: f64,
    pub(crate) empty_cg: DVec3,
    pub(crate) inertia: DMat3,
    pub(crate) masses: Vec<Mass>,
    /// Fuel tanks, full.
    pub(crate) tanks: Vec<Mass>,
    pub contacts: Vec<Contact>,
    pub(crate) engines: Vec<Engine>,
    pub(crate) pre: Vec<Function>,
    /// X or drag, Y or side, Z or lift, roll, pitch, yaw.
    pub(crate) aero: [Vec<Function>; 6],
    pub(crate) force_axes: Axes,
    pub(crate) moment_axes: Axes,
    /// Where stalling and unstalling happen (rad), 0 for neither.
    pub(crate) hysteresis: (f64, f64),
    index: HashMap<String, usize>,
    pub(crate) defaults: Vec<f64>,
}

fn document(xml: &str) -> Result<Document<'_>> {
    let options = ParsingOptions { allow_dtd: true, ..Default::default() };
    Ok(Document::parse_with_options(xml, options)?)
}

impl Model {
    /// An aircraft from its file's text; `engine` gives the text of an engine file by name.
    pub fn parse(xml: &str, engine: &dyn Fn(&str) -> Option<String>) -> Result<Self> {
        let doc = document(xml)?;
        let root = doc.root_element();
        let part = |name: &str| child(root, name).with_context(|| format!("no <{name}>"));
        let names = &mut Names::new();

        let metrics = part("metrics")?;
        let need = |n: Node, tag: &str, unit: &str| -> Result<f64> {
            number(n, tag, unit)?.with_context(|| format!("no <{tag}>"))
        };
        let (wing_area, span) =
            (need(metrics, "wingarea", "FT2")?, need(metrics, "wingspan", "FT")?);
        let chord = need(metrics, "chord", "FT")?;
        let incidence = number(metrics, "wing_incidence", "")?.unwrap_or(0.0).to_radians();
        for (p, v) in [
            (P::WingArea, wing_area),
            (P::Span, span),
            (P::Chord, chord),
            (P::WingIncidence, incidence),
            (P::TailArea, number(metrics, "htailarea", "FT2")?.unwrap_or(0.0)),
            (P::TailArm, number(metrics, "htailarm", "FT")?.unwrap_or(0.0)),
            (P::FinArea, number(metrics, "vtailarea", "FT2")?.unwrap_or(0.0)),
            (P::FinArm, number(metrics, "vtailarm", "FT")?.unwrap_or(0.0)),
        ] {
            names.defaults[p as usize] = v;
        }
        let aero_ref = location(metrics, Some("AERORP"))?.context("no AERORP")?;

        let mb = part("mass_balance")?;
        let i = |tag: &str| number(mb, tag, "SLUG*FT2").map(|v| v.unwrap_or(0.0));
        let (ixx, iyy, izz) = (i("ixx")?, i("iyy")?, i("izz")?);
        let (mut ixy, mut ixz, mut iyz) = (i("ixy")?, i("ixz")?, i("iyz")?);
        // (JSBSim's sign convention, see FGMassBalance::ReadInertiaMatrix.)
        if mb.attribute("negated_crossproduct_inertia") == Some("false") {
            (ixy, ixz, iyz) = (-ixy, -ixz, -iyz);
        }
        let inertia = DMat3::from_cols(
            DVec3::new(ixx, -ixy, ixz),
            DVec3::new(-ixy, iyy, -iyz),
            DVec3::new(ixz, -iyz, izz),
        );
        let empty_weight = need(mb, "emptywt", "LBS")?;
        let empty_cg = location(mb, Some("CG"))?.context("no CG")?;
        let mut masses = Vec::new();
        for m in children(mb, "pointmass") {
            ensure!(child(m, "form").is_none(), "point masses with a form are not ported");
            let at = location(m, None)?.context("point mass without a location")?;
            masses.push(Mass { weight: need(m, "weight", "LBS")?, at });
        }

        let mut contacts = Vec::new();
        for c in children(part("ground_reactions")?, "contact") {
            contacts.push(Contact::read(c, empty_weight)?);
        }

        let (mut engines, mut tanks) = (Vec::new(), Vec::new());
        if let Some(p) = child(root, "propulsion") {
            for e in children(p, "engine") {
                let file = e.attribute("file").context("engine without a file")?;
                let text = engine(file).with_context(|| format!("no engine file {file}"))?;
                let doc = document(&text).with_context(|| format!("engine {file}"))?;
                let n = doc.root_element();
                let thruster = child(e, "thruster").and_then(|t| t.attribute("file"));
                let thruster = thruster.filter(|&t| t != "direct");
                let text = thruster
                    .map(|f| engine(f).with_context(|| format!("no thruster file {f}")))
                    .transpose()?;
                let thruster = text.as_deref().map(document).transpose()?;
                let turned = thruster.as_ref().map(|d| d.root_element());
                let tag = turned.map_or("", |t| t.tag_name().name());
                ensure!(
                    matches!(tag, "" | "propeller" | "rotor"),
                    "thruster <{tag}> is not ported"
                );
                let engine = match (n.tag_name().name(), turned) {
                    ("turbine_engine", t) if tag != "rotor" => Engine::read(e, n, t, names),
                    ("electric_engine", Some(t)) if tag == "rotor" => {
                        Engine::read_rotor(e, n, t, &engines)
                    }
                    (other, _) => bail!("<{other}> with <{tag}> is not ported"),
                };
                engines.push(engine.with_context(|| format!("engine {file}"))?);
            }
            for t in children(p, "tank") {
                let at = location(t, None)?.context("tank without a location")?;
                tanks.push(Mass { weight: need(t, "capacity", "LBS")?, at });
            }
        }

        let a = part("aerodynamics")?;
        for n in a.descendants().filter(|n| n.has_tag_name("property")) {
            if let Some(v) = n.attribute("value") {
                let slot = names.slot(crate::xml::text(n));
                names.defaults[slot] = parse(v)?;
            }
        }
        let read = |n: Node, names: &mut Names| -> Result<Vec<Function>> {
            children(n, "function").map(|f| Function::read(f, names)).collect()
        };
        let pre = read(a, names)?;
        let mut aero: [Vec<Function>; 6] = Default::default();
        let (mut force_axes, mut moment_axes) = (Axes::Wind, Axes::Body);
        for axis in children(a, "axis") {
            let name = axis.attribute("name").context("axis without a name")?.trim();
            let frame = match axis.attribute("frame") {
                Some("BODY") => Some(Axes::Body),
                Some("WIND") => Some(Axes::Wind),
                Some("STABILITY") => Some(Axes::Stability),
                None => None,
                Some(f) => bail!("unknown axis frame {f}"),
            };
            let (i, own) = match name {
                "DRAG" => (0, Axes::Wind),
                "SIDE" if aero[1].is_empty() => (1, force_axes),
                "LIFT" => (2, Axes::Wind),
                "AXIAL" => (0, Axes::AxialNormal),
                "NORMAL" => (2, Axes::AxialNormal),
                "X" => (0, Axes::Body),
                "Y" => (1, Axes::Body),
                "Z" => (2, Axes::Body),
                "ROLL" => (3, Axes::Body),
                "PITCH" => (4, Axes::Body),
                "YAW" => (5, Axes::Body),
                _ => bail!("unknown axis {name}"),
            };
            let axes = if i < 3 { &mut force_axes } else { &mut moment_axes };
            *axes = frame.unwrap_or(own);
            aero[i] = read(axis, names)?;
        }
        let hysteresis = match child(a, "hysteresis_limits") {
            Some(h) => (need(h, "max", "")?, need(h, "min", "")?),
            None => (0.0, 0.0),
        };

        let (index, defaults) = std::mem::replace(names, Names::new()).into_index();
        Ok(Self {
            name: root.attribute("name").unwrap_or("").to_string(),
            wing_area,
            span,
            chord,
            aero_ref,
            empty_weight,
            empty_cg,
            inertia,
            masses,
            tanks,
            contacts,
            engines,
            pre,
            aero,
            force_axes,
            moment_axes,
            hysteresis,
            index,
            defaults,
        })
    }

    /// Where a property is in [`State::property`](crate::State::property), if the aircraft has
    /// it.
    pub fn property(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    /// Fuel in full tanks (lbs).
    pub fn fuel_capacity(&self) -> f64 {
        self.tanks.iter().map(|t| t.weight).sum()
    }

    pub fn engine_count(&self) -> usize {
        self.engines.len()
    }

    /// The rotor engine `i` turns, and that engine's power (ft lbs/s).
    pub fn rotor(&self, i: usize) -> Option<(&Rotor, f64)> {
        let e = self.engines.get(i)?;
        Some((e.rotor.as_ref()?, e.rated_power()))
    }

    /// Weight (lbs), centre of gravity (structural, inches) and the inertia about it with `fuel`
    /// lbs in the tanks (each as full as the others) and `stores` lbs under the wings and in the
    /// bays (FGMassBalance::Run).
    pub fn mass(&self, fuel: f64, stores: f64) -> (f64, DVec3, DMat3) {
        let empty = [Mass { weight: self.empty_weight, at: self.empty_cg }];
        let fixed = [Mass { weight: stores, at: self.empty_cg }];
        let full = fuel / self.fuel_capacity().max(1.0);
        let tanks = self.tanks.iter().map(|t| Mass { weight: t.weight * full, at: t.at });
        let all = || empty.iter().chain(&fixed).chain(&self.masses).copied().chain(tanks.clone());
        let weight: f64 = all().map(|m| m.weight).sum();
        let cg = all().map(|m| m.weight * m.at).sum::<DVec3>() / weight;
        let mut j = self.inertia;
        for m in all() {
            let r = to_body(m.at, cg);
            let sr = r * m.weight / crate::SLUG_TO_LB;
            // m (r.r I - r r^T)
            j += DMat3::from_diagonal(DVec3::splat(sr.dot(r)))
                - DMat3::from_cols(sr * r.x, sr * r.y, sr * r.z);
        }
        (weight, cg, j)
    }

    /// How the aircraft stands on its wheels on level ground: the centre of gravity's height (ft)
    /// and the pitch (rad, nose up).
    pub fn at_rest(&self, fuel: f64, stores: f64) -> (f64, f64) {
        let (weight, cg, _) = self.mass(fuel, stores);
        // A wheel at x ahead and z below is pressed in by z - height - pitch * x: the springs
        // carry the weight without turning the aircraft. Tilted, its wheels are elsewhere about
        // the centre of gravity: a few times over.
        let (mut height, mut pitch) = (0.0, 0.0f64);
        for _ in 0..8 {
            let (s, c) = pitch.sin_cos();
            let (mut k, mut kx, mut kxx, mut kz, mut kxz) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for w in self.contacts.iter().filter(|c| c.wheel) {
                let r = to_body(w.at, cg);
                let (x, z) = (r.x * c + r.z * s, r.z * c - r.x * s);
                k += w.spring;
                kx += w.spring * x;
                kxx += w.spring * x * x;
                kz += w.spring * z;
                kxz += w.spring * x * z;
            }
            let d = k * kxx - kx * kx;
            if d.abs() < 1e-9 {
                return (0.0, 0.0);
            }
            let (a, b) = (kz - weight, kxz);
            height = (a * kxx - b * kx) / d;
            pitch += (b * k - a * kx) / d;
        }
        (height, pitch)
    }
}

/// A structural place (inches) from the centre of gravity `cg` in body axes (ft).
pub(crate) fn to_body(at: DVec3, cg: DVec3) -> DVec3 {
    DVec3::new(cg.x - at.x, at.y - cg.y, cg.z - at.z) * crate::IN_TO_FT
}
