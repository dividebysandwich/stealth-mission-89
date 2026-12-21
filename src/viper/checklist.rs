//! The F-16's cold start as its checklist (`flight::checklist`), after Chuck's guide: the
//! engine on the JFS, then the avionics, the sensors and the INS.

use super::icp::Icp;
use super::power::{InsKnob, Switch};
use crate::flight::checklist::Step;
use crate::flight::start::StartSpec;

const SPEC: Option<&StartSpec> = Some(&StartSpec::F16);

/// The first switch of `want` that is off.
fn first_off(icp: &Icp, want: &[Switch]) -> Option<Switch> {
    let p = &icp.power;
    want.iter().copied().find(|s| match s {
        Switch::Mmc => !p.mmc,
        Switch::StSta => !p.st_sta,
        Switch::Mfd => !p.mfd,
        Switch::Ufc => !p.ufc,
        Switch::Map => !p.map,
        Switch::Gps => !p.gps,
        Switch::Dl => !p.dl,
        Switch::HdptL => !p.hdpt_l,
        Switch::HdptR => !p.hdpt_r,
        Switch::Fcr => !p.fcr,
        Switch::RdrAlt => p.rdr_alt != 2,
    })
}

const AVIONICS: [Switch; 5] = [Switch::Mmc, Switch::StSta, Switch::Mfd, Switch::Ufc, Switch::Gps];
const SENSORS: [Switch; 3] = [Switch::HdptR, Switch::Fcr, Switch::RdrAlt];

pub const STEPS: [Step<Icp>; 10] = [
    Step {
        label: "chk-f16-main-pwr",
        done: |i, _| i.start.main_pwr == super::start::MainPwr::Main,
        act: Some(|i, _| i.start.turn_main_pwr(true)),
    },
    Step {
        label: "chk-f16-jfs",
        done: |i, a| i.start.jfs_on || a.engine_rpm(0, SPEC) >= 20.0,
        act: Some(|i, _| i.start.turn_jfs(true)),
    },
    Step { label: "chk-f16-rpm-20", done: |_, a| a.engine_rpm(0, SPEC) >= 20.0, act: None },
    Step {
        label: "chk-f16-throttle-idle",
        done: |_, a| !a.cut_off(SPEC),
        act: Some(|_, a| a.toggle_cut_off(&StartSpec::F16, Some(0))),
    },
    Step { label: "chk-f16-idle", done: |_, a| a.cores[0].is_none(), act: None },
    Step {
        label: "chk-f16-avionics",
        done: |i, _| first_off(i, &AVIONICS).is_none(),
        act: Some(|i, _| {
            if let Some(s) = first_off(i, &AVIONICS) {
                i.power.toggle(s);
            }
        }),
    },
    Step {
        label: "chk-f16-sensors",
        done: |i, _| first_off(i, &SENSORS).is_none(),
        act: Some(|i, _| {
            if let Some(s) = first_off(i, &SENSORS) {
                i.power.toggle(s);
            }
        }),
    },
    Step {
        label: "chk-f16-ins-norm",
        done: |i, _| i.power.ins == InsKnob::Norm && i.ins.confirmed,
        act: Some(|i, _| {
            if i.power.ins == InsKnob::Norm {
                i.ins.confirm();
            } else {
                i.power.ins = InsKnob::Norm;
            }
        }),
    },
    Step { label: "chk-f16-ins-ready", done: |i, _| i.ins.status <= 10, act: None },
    Step {
        label: "chk-f16-ins-nav",
        done: |i, _| i.ins.navigates(),
        act: Some(|i, _| i.power.ins = InsKnob::Nav),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::Aircraft;
    use crate::flight::checklist;
    use crate::flight::start::Core;
    use crate::ins::Ins;

    /// The whole cold start from the checklist: the engine at idle in under two minutes, the
    /// INS navigating some eight minutes after the avionics came on.
    #[test]
    fn cold_start_by_the_checklist() {
        let mut icp = Icp {
            power: super::super::power::Power::cold(),
            ins: Ins::off(),
            start: super::super::start::Start::cold(),
            ..Default::default()
        };
        let mut a = Aircraft::new_on_runway(5000.0);
        a.cores[0] = Some(Core::cold());
        let mut idle_at = None;
        let mut t = 0.0;
        let r = checklist::run(&STEPS, &mut icp, &mut a, 900.0, |icp, a, dt| {
            let f = super::super::start::Flying {
                rpm: a.engine_rpm(0, SPEC),
                on_ground: true,
                ..Default::default()
            };
            let supply = icp.start.tick(dt, f);
            icp.power.feed(icp.start.ac());
            if let Some(c) = &mut a.cores[0] {
                c.supply = supply;
                if c.step(dt, &StartSpec::F16, 0.0, true) {
                    a.cores[0] = None;
                    idle_at = Some(t);
                }
            }
            icp.tick(dt);
            let knob = if icp.power.ac { icp.power.ins } else { InsKnob::Off };
            icp.ins.tick(dt, knob, true, false);
            t += dt;
        });
        let total = r.expect("the checklist done");
        let idle = idle_at.expect("at idle");
        assert!((40.0..120.0).contains(&idle), "idle after {idle} s");
        assert!((idle + 470.0..idle + 560.0).contains(&total), "done after {total} s");
        assert!(icp.ins.navigates() && icp.power.mfds_ready() && icp.power.radar_ready());
    }
}
