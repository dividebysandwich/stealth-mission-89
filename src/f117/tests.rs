use super::*;
use crate::input::ActionEvent;
use crate::mfd::MapRaster;
use crate::mfd::{MfdCommand, TrackCam, mfd_keys, reset_mfd};

#[test]
fn irads_stays_with_the_realistic_f117_when_switching_aircraft() {
    use crate::aircraft::AircraftKind;
    use crate::avionics::Format;
    use crate::f117::aperture::Sensor;
    use crate::settings::Settings;
    let mut settings = Settings::from_args();
    settings.aircraft = AircraftKind::F117Retro;
    settings.classic_avionics = false;
    let mut app = App::new();
    app.add_message::<ActionEvent>()
        .add_message::<MfdCommand>()
        .add_message::<crate::hotas::TgpZoomAxis>()
        .init_resource::<MfdState>()
        .init_resource::<MapRaster>()
        .init_resource::<TrackCam>()
        .init_resource::<crate::hud::HudState>()
        .init_resource::<crate::hud::Stores>()
        .insert_resource(settings)
        .add_systems(Startup, reset_mfd)
        .add_systems(Update, mfd_keys);
    for (kind, classic) in [
        (AircraftKind::F117Retro, false),
        (AircraftKind::F117, false),
        (AircraftKind::F117Retro, false),
        (AircraftKind::F117, false),
        (AircraftKind::F117, true),
        (AircraftKind::F117Retro, true),
    ] {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings.aircraft = kind;
        settings.classic_avionics = classic;
        app.update();
        let mut s = app.world_mut().resource_mut::<MfdState>();
        if kind == AircraftKind::F117 && !classic {
            assert_eq!(s.av.f117.as_ref().unwrap().sensor, Sensor::Flir);
            assert_eq!(s.av.format(MfdSide::Right), Format::Tgp);
            assert_eq!(s.av.format(MfdSide::Third), Format::Sms);
            assert!(s.flir_on());
            // Leave DLIR in a track before changing airframes or avionics.
            s.av.f117.as_mut().unwrap().sensor = Sensor::Dlir;
            s.av.f117.as_mut().unwrap().mode = Mode::Slaved;
            assert_eq!(
                s.av.f117.as_ref().and_then(IradsState::lgb_laser),
                Some(stealth_sim::LaserDesignation::Off)
            );
            assert_eq!(
                s.av.f117.as_ref().and_then(IradsState::sigint_track),
                Some(stealth_sim::sigint::Track::None)
            );
        } else {
            assert!(!s.av.irads(), "{kind:?}, classic={classic}");
            assert_eq!(s.av.f117.as_ref().and_then(IradsState::lgb_laser), None);
            assert_eq!(s.av.f117.as_ref().and_then(IradsState::sigint_track), None);
            assert!(!s.flir_on());
            assert_eq!(s.av.format(MfdSide::Right), Format::Sms);
            // The retro jet's camera page is still movable and uses the ordinary pod.
            if !classic {
                s.av.select(MfdSide::Left, Format::Tgp);
                assert_eq!(s.av.shown(Format::Tgp), Some(MfdSide::Left));
            }
        }
    }
}

/// Merely visiting an aircraft's setup or receiving an old bezel command must never
/// install F-117 state into its ordinary pod, including helicopters and the retro jet.
#[test]
fn other_airframes_keep_their_own_pod_state_and_page_choices() {
    use crate::avionics::TgpMode;
    use bevy::math::DVec3;
    for kind in AircraftKind::ALL.into_iter().filter(|&k| k != AircraftKind::F117) {
        let mut state = MfdState { modern: true, ..default() };
        state.av.aircraft = kind;
        let ground = DVec3::new(1.0, 0.0, -1000.0);
        state.av.tgp.mode = TgpMode::Point(ground);
        state.av.tgp.los_ground = Some(ground);
        state.av.tgp.los = Some(Vec3::NEG_Z);
        let formats = state.av.formats;
        let choices: Vec<_> = state.av.available().collect();
        configure(&mut state.av, true);
        for command in [
            Command::Sensor(Sensor::Dlir),
            Command::Lock,
            Command::Preset(Preset::Snowplow),
            Command::SlewMode,
        ] {
            crate::avionics::apply(&mut state, &mut MapRaster::default(), MfdCmd::F117(command));
        }
        assert!(state.av.f117.is_none(), "{kind:?}");
        assert_eq!(state.av.tgp.mode, TgpMode::Point(ground), "{kind:?}");
        assert_eq!(state.av.sight_ground(), Some(ground), "{kind:?}");
        assert_eq!(state.av.sight_direction(), Some(Vec3::NEG_Z), "{kind:?}");
        assert_eq!(state.av.formats, formats, "{kind:?}");
        assert_eq!(state.av.available().collect::<Vec<_>>(), choices, "{kind:?}");
        assert!(!state.flir_on(), "{kind:?}");
        assert_eq!(weapon_info(kind, 16), None, "{kind:?}");
        assert_eq!(store_name(&state.av, -1, false), None, "{kind:?}");
    }
}

/// Exercise the actual Bevy updater: CZ makes IRADS the SOI before handling the
/// same frame's slew, publishes its own ground aim, and leaves the generic pod alone.
#[test]
fn optical_update_owns_its_state_and_applies_cz_before_slewing() {
    use crate::avionics::{LockRequest, PodDesignate, PodTrack, TgpMode};
    use crate::flight::{Aircraft, Player};
    use crate::hud::{HudState, Waypoint, Waypoints};
    use crate::input::FlightControls;
    use crate::world::{WorldPos, wu_to_bevy};
    use bevy::math::DVec3;
    let mut state = MfdState { modern: true, ..default() };
    state.av.set_mfds(3);
    configure(&mut state.av, true);
    state.av.soi = Some(Format::Hsd);
    state.av.f117.as_mut().unwrap().cz = true;
    let generic_aim = DVec3::new(500.0, 0.0, -1000.0);
    state.av.tgp.mode = TgpMode::Point(generic_aim);
    state.av.tgp.los_ground = Some(generic_aim);
    let wp = Waypoint { east: 0.0, north: 12_000.0 };
    let mut app = App::new();
    app.add_message::<ActionEvent>()
        .add_message::<LockRequest>()
        .add_message::<PodDesignate>()
        .add_message::<PodTrack>()
        .init_resource::<Time>()
        .init_resource::<TrackCam>()
        .init_resource::<HudState>()
        .insert_resource(FlightControls { slew: Vec2::X, ..default() })
        .insert_resource(Waypoints { points: vec![wp], ..default() })
        .insert_resource(state)
        .add_systems(Update, sensor::update);
    app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(0.1));
    app.world_mut().spawn((Player, Aircraft::new_on_runway(100.0), WorldPos(DVec3::Y * 1000.0)));
    app.update();
    let state = app.world().resource::<MfdState>();
    let ir = state.av.f117.as_ref().unwrap();
    let Mode::Area(aim) = ir.mode else { panic!("{:?}", ir.mode) };
    assert!(aim.x > wu_to_bevy(wp.east, wp.north, 0.0).x, "CZ must accept slew immediately");
    assert_eq!(state.av.soi, Some(Format::Tgp));
    assert_eq!(state.av.sight_ground(), Some(aim));
    assert_eq!(state.av.tgp.mode, TgpMode::Point(generic_aim));
    assert_eq!(state.av.tgp.los_ground, Some(generic_aim));
    assert!(!ir.lasing);
    assert!(ir.sigint.is_none());
}
