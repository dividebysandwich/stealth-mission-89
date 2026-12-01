//! F-117 infrared apertures and mechanical pointing limits. Body coordinates: X right,
//! Y up, -Z forward. These are deliberately approximate envelopes, not published IRADS
//! specifications. The aperture is a small convex opening: each image ray is tested against
//! its edges, so the nose can cover part of the picture before it covers the crosshair.
//!
//! Kept independent of the renderer so the geometry can also be checked without a GPU.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sensor {
    #[default]
    Flir,
    Dlir,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Clear,
    Masked,
    Limit,
}

/// How manual slewing holds the aim after leaving a pointing preset or target track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SlewMode {
    #[default]
    Area,
    Search,
}

impl SlewMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Area => "AREA",
            Self::Search => "SRCH",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Area => Self::Search,
            Self::Search => Self::Area,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Preset {
    #[default]
    Snowplow,
    Horizon,
}

impl Preset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Snowplow => "SP",
            Self::Horizon => "HRZ",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Snowplow => Self::Horizon,
            Self::Horizon => Self::Snowplow,
        }
    }
}

impl Sensor {
    pub fn label(self) -> &'static str {
        match self {
            Self::Flir => "FLIR",
            Self::Dlir => "DLIR",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Flir => Self::Dlir,
            Self::Dlir => Self::Flir,
        }
    }

    /// Approximate optical centres in the model builder's metres (right, aft of nose, up
    /// from underside). Converted through aircraft::f117_point, including the model lift.
    pub fn mount(self) -> [f32; 3] {
        match self {
            Self::Flir => [0.0, 3.2, 1.05],
            Self::Dlir => [0.65, 4.1, 0.05],
        }
    }

    /// Fixed search direction: forward/down for acquisition, steeply down for the ventral
    /// sensor. DLIR has its own axes, avoiding a singularity when looking straight down.
    pub fn boresight(self) -> [f32; 3] {
        let depression: f32 = match self {
            Self::Flir => 10.0,
            Self::Dlir => 70.0,
        };
        let a = depression.to_radians();
        [0.0, -a.sin(), -a.cos()]
    }

    fn local(self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        match self {
            Self::Flir => [x, y, -z],
            Self::Dlir => [x, -z, -y],
        }
    }

    fn body(self, [right, up, forward]: [f32; 3]) -> [f32; 3] {
        match self {
            Self::Flir => [right, up, -forward],
            Self::Dlir => [right, -forward, -up],
        }
    }

    /// Rays through the opening. The FLIR's lower edge represents the nose below the
    /// window; the DLIR's edges represent the fuselage around the ventral opening.
    /// Slopes are tan(degrees): FLIR +/-50, -20..25; DLIR +/-60, -65..80.
    pub fn visible(self, direction: [f32; 3]) -> bool {
        let [x, y, z] = self.local(direction);
        let (side, lower, upper) = match self {
            Self::Flir => (1.191_754, -0.363_970, 0.466_308),
            Self::Dlir => (1.732_051, -2.144_507, 5.671_282),
        };
        z > 0.0 && x.abs() <= z * side && y >= z * lower && y <= z * upper
    }

    /// Actual camera direction at the mechanical stops, plus whether the requested line
    /// of sight is reachable. Limits in sensor axes: FLIR +/-65, -40..35; DLIR +/-75,
    /// -75..85 degrees. The smaller aperture can mask a mechanically reachable direction.
    pub fn point(self, direction: [f32; 3]) -> ([f32; 3], Status) {
        let [x, y, z] = self.local(direction);
        if !direction.iter().all(|v| v.is_finite()) || x * x + y * y + z * z < 1e-12 {
            return (self.boresight(), Status::Limit);
        }
        let planar = x.hypot(z);
        // Azimuth is undefined at either elevation pole (HRZ in DLIR, or nadir in
        // FLIR). Signed zero and aircraft/world rotation roundoff must not select
        // arbitrary left/right stops every frame. Centre azimuth within this tiny,
        // scale-independent tolerance; both poles remain beyond the elevation stops.
        let az = if planar <= y.abs() * 1e-6 { 0.0 } else { x.atan2(z) };
        let el = y.atan2(planar);
        let (side, low, high): (f32, f32, f32) = match self {
            Self::Flir => (65.0, -40.0, 35.0),
            Self::Dlir => (75.0, -75.0, 85.0),
        };
        let a = az.clamp(-side.to_radians(), side.to_radians());
        let e = el.clamp(low.to_radians(), high.to_radians());
        let status = if (a - az).abs() > 1e-5 || (e - el).abs() > 1e-5 {
            Status::Limit
        } else if !self.visible(direction) {
            Status::Masked
        } else {
            Status::Clear
        };
        (self.body([a.sin() * e.cos(), e.sin(), a.cos() * e.cos()]), status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn down(degrees: f32) -> [f32; 3] {
        let a = degrees.to_radians();
        [0.0, -a.sin(), -a.cos()]
    }

    #[test]
    fn forward_acquisition_handoff_and_overflight() {
        assert!(Sensor::Flir.visible(down(5.0)));
        assert!(!Sensor::Dlir.visible(down(5.0)));
        for a in [12.0, 15.0, 19.0] {
            assert!(Sensor::Flir.visible(down(a)) && Sensor::Dlir.visible(down(a)));
        }
        assert_eq!(Sensor::Flir.point(down(30.0)).1, Status::Masked);
        for a in [30.0, 70.0, 90.0, 140.0] {
            assert!(Sensor::Dlir.visible(down(a)), "{a}");
        }
        assert!(!Sensor::Dlir.visible(down(175.0)));
    }

    #[test]
    fn nose_enters_picture_before_crosshair_is_masked() {
        assert!(Sensor::Flir.visible(down(18.0)));
        assert!(!Sensor::Flir.visible(down(23.0)));
        assert!(Sensor::Flir.visible(down(13.0)));
    }

    #[test]
    fn stops_are_finite_and_reachable_including_nadir_and_rear() {
        for sensor in [Sensor::Flir, Sensor::Dlir] {
            for dir in
                [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0; 3], [f32::NAN, 0.0, 0.0]]
            {
                let (actual, _) = sensor.point(dir);
                assert!(actual.iter().all(|v| v.is_finite()));
                assert!((actual.iter().map(|v| v * v).sum::<f32>() - 1.0).abs() < 1e-5);
                assert_ne!(sensor.point(actual).1, Status::Limit);
            }
        }
        assert_eq!(Sensor::Flir.point([0.0, 0.0, 1.0]).1, Status::Limit);
        assert_eq!(Sensor::Dlir.point([0.0, -1.0, 0.0]).1, Status::Clear);
    }

    #[test]
    fn elevation_poles_ignore_roundoff_and_signed_zero_at_any_range() {
        for sensor in [Sensor::Flir, Sensor::Dlir] {
            for pole in [-1.0, 1.0] {
                let expected = sensor.point(sensor.body([0.0, pole, 0.0])).0;
                assert!(expected[0].abs() < 1e-6, "undefined azimuth should be centred");
                for scale in [0.01, 1.0, 10_000.0] {
                    for x in [-1e-7, -0.0, 0.0, 1e-7] {
                        for z in [-1e-7, -0.0, 0.0, 1e-7] {
                            let request = sensor.body([x * scale, pole * scale, z * scale]);
                            let (actual, status) = sensor.point(request);
                            assert_eq!(status, Status::Limit);
                            for (a, e) in actual.into_iter().zip(expected) {
                                assert!((a - e).abs() < 1e-6, "{sensor:?} {request:?}: {actual:?}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn aperture_test_is_independent_of_range() {
        for sensor in [Sensor::Flir, Sensor::Dlir] {
            let d = sensor.boresight();
            assert!(sensor.visible(d));
            assert!(sensor.visible(d.map(|v| v * 20_000.0)));
        }
    }
}
