//! A start checklist: an aircraft's cold start as the steps its manual lists, each with what
//! shows it done and what the crew does for it. The flown aircraft's electrics keep
//! `StartChecklist` up to date (its kneeboard shows it); an AI pilot (the player in another
//! seat) works through it by `Crew::drive`; the tests run a start from it.
//!
//! The steps are done one after another: a step counts once it has been done in its turn, so
//! a later step may undo what shows an earlier one done (the APU off once the engines run).

use bevy::prelude::*;

use super::Aircraft;

/// A step: its line on the kneeboard (a Fluent id), what shows it done, what the crew does
/// (None: it waits for it).
pub struct Step<S> {
    pub label: &'static str,
    pub done: fn(&S, &Aircraft) -> bool,
    pub act: Option<fn(&mut S, &mut Aircraft)>,
}

/// The flown aircraft's checklist: its lines and how far it has got; the crew working
/// through it (the AUTO START key, or an AI pilot with the player in another seat).
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct StartChecklist {
    pub lines: Vec<&'static str>,
    /// The steps done (the next one's index).
    pub progress: usize,
    /// The crew works through it.
    pub auto: bool,
    /// Seconds until the crew may act again.
    wait: f32,
}

/// Seconds an AI crew takes between two of its actions.
pub const CREW_PACE: f32 = 1.5;

impl StartChecklist {
    /// The steps done in their turn by now.
    pub fn advance<S>(&mut self, steps: &[Step<S>], s: &S, a: &Aircraft) {
        if self.lines.len() != steps.len()
            || self.lines.iter().zip(steps).any(|(l, st)| *l != st.label)
        {
            self.lines = steps.iter().map(|st| st.label).collect();
            self.progress = 0;
        }
        while self.progress < steps.len() && (steps[self.progress].done)(s, a) {
            self.progress += 1;
        }
        if self.complete() {
            self.auto = false;
        }
    }

    /// All done (or none to do).
    pub fn complete(&self) -> bool {
        self.progress >= self.lines.len()
    }

    /// `dt` seconds on: the steps done, and with the crew at it (`auto`) the next step's
    /// action once it has waited its pace. Returns the step acted on.
    pub fn drive<S>(
        &mut self,
        dt: f32,
        steps: &[Step<S>],
        s: &mut S,
        a: &mut Aircraft,
    ) -> Option<&'static str> {
        self.advance(steps, s, a);
        self.wait -= dt;
        if !self.auto {
            return None;
        }
        let step = steps.get(self.progress)?;
        let act = step.act?;
        if self.wait > 0.0 {
            return None;
        }
        self.wait = CREW_PACE;
        act(s, a);
        self.advance(steps, s, a);
        Some(step.label)
    }
}

/// Runs a whole start in a test: the crew acts on `steps` while `tick` moves the aircraft and
/// its electrics on by `dt`. Returns the seconds the checklist took, or the step it stuck on.
#[cfg(test)]
pub fn run<S>(
    steps: &[Step<S>],
    s: &mut S,
    a: &mut Aircraft,
    most: f32,
    mut tick: impl FnMut(&mut S, &mut Aircraft, f32),
) -> Result<f32, &'static str> {
    let mut list = StartChecklist { auto: true, ..default() };
    let (mut t, dt) = (0.0, 1.0 / 30.0);
    loop {
        list.drive(dt, steps, s, a);
        if list.progress >= steps.len() {
            return Ok(t);
        }
        tick(s, a, dt);
        t += dt;
        if t > most {
            return Err(steps[list.progress].label);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A counter that must reach 3, then a wait for the aircraft to have fuel below 10.
    #[test]
    fn steps_in_turn() {
        let steps: [Step<u32>; 3] = [
            Step { label: "one", done: |s, _| *s >= 1, act: Some(|s, _| *s += 1) },
            Step { label: "three", done: |s, _| *s >= 3, act: Some(|s, _| *s += 1) },
            Step { label: "dry", done: |_, a| a.fuel < 10.0, act: None },
        ];
        let mut a = Aircraft::new_on_runway(100.0);
        let mut s = 0;
        let r = run(&steps, &mut s, &mut a, 60.0, |_, a, dt| a.fuel -= dt * 5.0);
        let t = r.expect("done");
        assert_eq!(s, 3);
        assert!((17.0..20.0).contains(&t), "{t}");
        // A later undoing does not count against a step done.
        let mut list = StartChecklist::default();
        list.advance(&steps, &3, &a);
        assert!(list.complete());
        list.advance(&steps, &0, &a);
        assert!(list.complete());
        // Stuck on a wait.
        let mut a = Aircraft::new_on_runway(100.0);
        assert_eq!(run(&steps, &mut 0, &mut a, 5.0, |_, _, _| {}), Err("dry"));
    }
}
