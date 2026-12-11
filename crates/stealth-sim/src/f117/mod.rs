//! Rules specific to the realistic F-117's explicit DLIR designator and SIGINT receiver.
use crate::Sim;
use serde::{Deserialize, Serialize};
pub mod sigint;

/// Identity retained across moving-unit updates; a new lock cannot inherit illumination.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaserDesignation {
    #[default]
    Off,
    Object(usize),
    Point(i32, i32),
    Unit(u16),
}
impl Sim {
    /// A missing explicit report preserves the ordinary aircraft's implicit designator.
    pub(crate) fn f117_laser_allows_guidance(&self) -> bool {
        self.pl
            .last_input
            .lgb_laser
            .is_none_or(|d| d != LaserDesignation::Off && d == self.ground_designation())
    }
    pub fn ground_designation(&self) -> LaserDesignation {
        match self.valid_gnd() {
            None => LaserDesignation::Off,
            Some(0) => match self.pl.spi_unit {
                Some(k) => LaserDesignation::Unit(k),
                None => LaserDesignation::Point(self.objects[0].x, self.objects[0].y),
            },
            Some(k) => LaserDesignation::Object(k),
        }
    }
    pub fn lgb_illuminated(&self, laser: Option<LaserDesignation>) -> bool {
        let Some(g) = self.valid_gnd() else { return false };
        if laser.is_some_and(|d| d == LaserDesignation::Off || d != self.ground_designation()) {
            return false;
        }
        let o = self.objects[g];
        self.player_sees(o.x, o.y, 0)
    }
    pub fn lgb_lasing(&self, laser: Option<LaserDesignation>) -> bool {
        Self::own_slots().any(|s| self.proj[s].ttl > 0 && self.proj[s].spec == 28)
            && self.lgb_illuminated(laser)
    }
}
