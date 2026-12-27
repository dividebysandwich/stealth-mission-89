//! The liveries that come with the game (`assets/liveries`): a camouflage scheme (`schemes/`)
//! with a nation's markings (`markings.json`) and a number for each, the aircraft each is for,
//! and which one an aircraft of a side wears by itself in each theater and era
//! (`liveries.json`).

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::format::{Layer, Livery};
use crate::marks::Marks;
use crate::ramps;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub name: String,
    /// Its camouflage (`schemes/<scheme>.json`) and markings (in `markings.json`).
    scheme: String,
    markings: String,
    /// What the markings' `{n}` and `{code}` stand for: the aircraft's number and tail code.
    #[serde(default)]
    number: String,
    #[serde(default)]
    code: String,
    /// The aircraft types it is for.
    pub aircraft: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Blue,
    Red,
}

/// An aircraft takes the first livery made for its type in the first rule of its side, theater
/// and era that has one.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    side: Side,
    /// Empty: all of them.
    #[serde(default)]
    theaters: Vec<String>,
    #[serde(default)]
    eras: Vec<String>,
    liveries: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    /// The aircraft type of each model.
    types: BTreeMap<String, String>,
    liveries: Vec<Entry>,
    automatic: Vec<Rule>,
}

#[derive(Debug, Clone, Default)]
pub struct Catalogue {
    pub marks: Marks,
    schemes: BTreeMap<String, Vec<Layer>>,
    markings: BTreeMap<String, Vec<Layer>>,
    list: List,
}

impl Catalogue {
    /// Reads it with `read` (a file under `assets/`).
    pub fn load(read: impl Fn(&str) -> Result<String>) -> Result<Self> {
        let read = |f: &str| read(&format!("liveries/{f}.json")).with_context(|| f.to_string());
        let list: List = serde_json::from_str(&read("liveries")?).context("liveries.json")?;
        let mut c = Self {
            marks: Marks::from_json(&read("marks")?).context("marks.json")?,
            markings: serde_json::from_str(&read("markings")?).context("markings.json")?,
            ..Self::default()
        };
        for e in &list.liveries {
            if !c.schemes.contains_key(&e.scheme) {
                let file = format!("schemes/{}", e.scheme);
                let l = Livery::from_json(&read(&file)?).with_context(|| file.clone())?;
                c.schemes.insert(e.scheme.clone(), l.layers);
            }
            ensure!(c.markings.contains_key(&e.markings), "{}: no markings {}", e.id, e.markings);
        }
        for id in list.automatic.iter().flat_map(|r| &r.liveries) {
            ensure!(list.liveries.iter().any(|e| e.id == *id), "no livery {id}");
        }
        c.list = list;
        Ok(c)
    }

    /// The type (`f16`) of a model (`aircraft_023`); a ground unit's is its side's.
    pub fn type_of(&self, model: &str) -> Option<&str> {
        self.list.types.get(model).map(String::as_str).or_else(|| ramps::vehicle(model))
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.list.liveries.iter().find(|e| e.id == id)
    }

    /// Those for a type of aircraft.
    pub fn of(&self, aircraft: &str) -> impl Iterator<Item = &Entry> {
        self.list.liveries.iter().filter(move |e| e.aircraft.iter().any(|a| a == aircraft))
    }

    /// What an aircraft of a type wears by itself.
    pub fn automatic(
        &self,
        aircraft: &str,
        side: Side,
        theater: &str,
        era: &str,
    ) -> Option<&Entry> {
        let fits = |l: &[String], v: &str| l.is_empty() || l.iter().any(|x| x == v);
        self.list
            .automatic
            .iter()
            .filter(|r| r.side == side && fits(&r.theaters, theater) && fits(&r.eras, era))
            .flat_map(|r| &r.liveries)
            .filter_map(|id| self.get(id))
            .find(|e| e.aircraft.iter().any(|a| a == aircraft))
    }

    /// A livery of the list, for a type of aircraft.
    pub fn livery(&self, e: &Entry, aircraft: &str) -> Livery {
        let mut layers = self.schemes.get(&e.scheme).cloned().unwrap_or_default();
        for l in self.markings.get(&e.markings).into_iter().flatten() {
            let mut l = l.clone();
            if let Layer::Text(t) = &mut l {
                t.text = t.text.replace("{n}", &e.number).replace("{code}", &e.code);
                if t.text.trim().is_empty() {
                    continue;
                }
            }
            layers.push(l);
        }
        Livery::new(&e.name, aircraft, layers)
    }
}
