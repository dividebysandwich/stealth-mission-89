//! The F-117's reserved centre infrared sensor page.
use super::{
    Command,
    aperture::{Preset, Sensor},
    sensor::Mode,
};
use crate::avionics::{BAND, BLACK, Format, WHITE};
use crate::canvas::Canvas;
use crate::font::{Align, stroke_text_at};
use crate::mfd::{MfdCmd, MfdParams, MfdSide, MfdState, OsbFn};
use bevy::prelude::*;

/// The dedicated centre screen: the aperture mask is in image coordinates, so it moves
/// with pitch/roll and zoom exactly as the rendered camera does. Symbology remains legible
/// over both a bright infrared scene and the black airframe mask.
pub(crate) fn draw(p: &MfdParams, c: &mut Canvas) {
    let tgp = p.state.av.f117.as_ref().expect("IRADS page");
    c.clear(if p.cam.live { 0 } else { BLACK });
    if let Ok((aircraft, _)) = p.aircraft.single() {
        let view = super::camera::view(tgp, aircraft.orientation, p.cam.zoom.saturating_sub(1));
        for y in 0..c.h {
            for x in 0..c.w {
                let uv = Vec2::new((x as f32 + 0.5) / c.w as f32, (y as f32 + 0.5) / c.h as f32);
                if !view.visible(uv) {
                    c.set(x as i32, y as i32, BLACK);
                }
            }
        }
    }
    c.fill_rect(0, 0, c.w as i32, BAND, BLACK);
    c.fill_rect(0, c.h as i32 - BAND, c.w as i32, BAND, BLACK);
    let o = Vec2::new(c.w as f32 / 2.0, c.h as f32 / 2.0);
    for d in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        c.stroke(o + d * 6.0, o + d * 20.0, 3.0, BLACK);
        c.stroke(o + d * 6.0, o + d * 20.0, 1.0, WHITE);
    }
    let mode = if tgp.sensor_hold { "MEM" } else { tgp.mode.label() };
    let sensor = tgp.sensor.label();
    let label = format!("{sensor}  {mode}");
    c.fill_rect(44, BAND + 3, c.w as i32 - 88, 14, BLACK);
    stroke_text_at(c, o.x, (BAND + 6) as f32, &label, 8.0, 1.2, WHITE, Align::Centre);
    let lasing = tgp.lasing;
    if lasing && crate::hud::blink(&p.time) {
        c.fill_rect(c.w as i32 - 29, BAND + 3, 18, 14, BLACK);
        stroke_text_at(
            c,
            c.w as f32 - 20.0,
            (BAND + 6) as f32,
            "L",
            8.0,
            1.2,
            WHITE,
            Align::Centre,
        );
    }
    let status = match tgp.sensor_status {
        crate::f117::aperture::Status::Clear if tgp.sensor_hold => "MEMORY",
        crate::f117::aperture::Status::Clear => "",
        crate::f117::aperture::Status::Masked => "MASKED",
        crate::f117::aperture::Status::Limit => "GIMBAL LIMIT",
    };
    let y = c.h as i32 - BAND - 38;
    if !status.is_empty() {
        c.fill_rect(38, y - 2, c.w as i32 - 76, 14, BLACK);
        stroke_text_at(c, o.x, y as f32, status, 8.0, 1.2, WHITE, Align::Centre);
    }
    if let Some(r) = p.cam.range_km {
        c.fill_rect(6, c.h as i32 - BAND - 22, 118, 13, BLACK);
        stroke_text_at(
            c,
            9.0,
            (c.h as i32 - BAND - 19) as f32,
            &format!("RNG {r:.1} KM"),
            7.0,
            1.0,
            WHITE,
            Align::Left,
        );
    }
    let zoom = crate::mfd::cam_zoom_label(Some(p.cam.zoom.saturating_sub(1)));
    c.fill_rect(c.w as i32 - 40, c.h as i32 - BAND - 22, 34, 13, BLACK);
    stroke_text_at(
        c,
        c.w as f32 - 36.0,
        (c.h as i32 - BAND - 19) as f32,
        zoom,
        7.0,
        1.0,
        WHITE,
        Align::Left,
    );
}

pub(crate) fn osb(side: MfdSide, slot: u8, s: &MfdState) -> Option<(&'static str, OsbFn, bool)> {
    use OsbFn::*;
    let av = &s.av;
    let ir = av.f117.as_ref()?;
    Some(match slot {
        0 => ("FLIR", Cmd(MfdCmd::F117(Command::Sensor(Sensor::Flir))), ir.sensor == Sensor::Flir),
        1 => ("DLIR", Cmd(MfdCmd::F117(Command::Sensor(Sensor::Dlir))), ir.sensor == Sensor::Dlir),
        2 => (
            crate::mfd::cam_zoom_label(s.cam_zoom),
            Cmd(MfdCmd::CamZoomCycle),
            s.cam_zoom.is_some(),
        ),
        3 => (
            ir.sensor_slew.label(),
            Cmd(MfdCmd::F117(Command::SlewMode)),
            ir.sensor_slew == crate::f117::aperture::SlewMode::Area,
        ),
        4 => ("SOI", Cmd(MfdCmd::Soi(side)), av.soi_format() == Some(Format::Tgp)),
        5 => ("SLV", Cmd(MfdCmd::TgpSlave), ir.mode == Mode::Slaved),
        6 => ("CZ", Cmd(MfdCmd::TgpCz), false),
        7 => ("ZM-", Cmd(MfdCmd::CamZoom(-1)), false),
        8 => ("ZM+", Cmd(MfdCmd::CamZoom(1)), false),
        9 => ("LOCK", Cmd(MfdCmd::F117(Command::Lock)), false),
        // Clockwise OSBs 20 and 19: first and second down the left edge.
        10 if ir.sensor == Sensor::Flir => (
            Preset::Horizon.label(),
            Cmd(MfdCmd::F117(Command::Preset(Preset::Horizon))),
            ir.mode == Mode::Horizon,
        ),
        11 => (
            Preset::Snowplow.label(),
            Cmd(MfdCmd::F117(Command::Preset(Preset::Snowplow))),
            ir.mode == Mode::Snowplow,
        ),
        _ => return None,
    })
}
