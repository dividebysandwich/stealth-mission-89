//! Render scale (`Settings::render_scale`, OPTIONS > GRAPHICS, the in-flight GRAPHICS page, the
//! LOW preset): the 3D view drawn at a share of the window's resolution in each direction and
//! stretched over the window, for slow graphics cards and high-density screens.
//!
//! The eye camera (the menus' scene camera too) draws into an image of that size instead of
//! the window; a 2D camera after it (`PRESENT_ORDER`) shows the image over the whole window,
//! filtered. Bevy's UI (drawn by the last camera into the window, now that one) and the egui
//! windows stay sharp. The image's scale factor gives it the window's logical size, so the
//! mouse's ray through the eye camera (cockpit picking, the menus' overlays) is unchanged.
//!
//! Not in VR (the headset's runtime sets its resolution), nor with the pixelize look (the
//! filtering would blur its hard blocks).

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowRef};

use crate::camera::{EyeCamera, PRESENT_LAYER};
use crate::menu_scene::SceneCamera;
use crate::settings::Settings;

pub struct RenderScalePlugin;

impl Plugin for RenderScalePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Scaled>()
            .add_systems(PostUpdate, sync.before(bevy::camera::CameraUpdateSystems));
    }
}

/// The presenting camera's order: after the 3D view (0), before the menus' egui camera.
pub const PRESENT_ORDER: isize = 1;

/// The image the 3D view is drawn into while scaled, and its size (physical pixels).
#[derive(Resource, Default)]
struct Scaled {
    image: Option<(Handle<Image>, UVec2)>,
}

/// The camera that shows the scaled view in the window. The egui overlays drawn over the 3D
/// view (the menus', the Ops screen, the bindings dialog) take its MSAA while it is there,
/// as they take the 3D view's otherwise (`overlay_msaa`).
#[derive(Component)]
pub struct Presenter;

/// The sprite it shows.
#[derive(Component)]
struct PresentedView;

/// The MSAA of the picture in the window that an overlay camera (no clear of its own) draws
/// over: the presenter's while the view is scaled, else the 3D view camera's (`view`). With
/// another, Bevy gives the overlay a picture of its own that nothing clears.
pub fn overlay_msaa(presenter: Option<&Msaa>, view: Option<&Msaa>) -> Msaa {
    presenter.or(view).copied().unwrap_or(Msaa::Off)
}

/// The cameras drawing the 3D view into the window (not the VR tracking root: no camera).
type ViewCameras = (With<Camera3d>, Or<(With<EyeCamera>, With<SceneCamera>)>);

/// Whether the 3D view is drawn scaled with these settings.
pub fn active(s: &Settings) -> bool {
    s.render_scale < 0.999 && !s.vr && !crate::palette::pixelized(s)
}

/// The image's size for a window `physical` pixels large at scale `r`.
fn scaled_size(physical: UVec2, r: f32) -> UVec2 {
    (physical.as_vec2() * r).round().max(Vec2::ONE).as_uvec2()
}

/// Points the view cameras at the scaled image (made again when the window or the scale
/// changes) and shows it, or back at the window.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn sync(
    mut commands: Commands,
    settings: Res<Settings>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut cams: Query<&mut RenderTarget, ViewCameras>,
    mut images: ResMut<Assets<Image>>,
    mut scaled: ResMut<Scaled>,
    presenters: Query<Entity, Or<(With<Presenter>, With<PresentedView>)>>,
    mut view: Query<&mut Sprite, With<PresentedView>>,
    mut overlays: Query<
        (&RenderTarget, &mut Msaa),
        (With<Camera2d>, Without<Camera3d>, Without<Presenter>),
    >,
) {
    let window = window
        .single()
        .ok()
        .filter(|w| active(&settings) && w.physical_width() > 0 && w.physical_height() > 0);
    let Some(window) = window.filter(|_| !cams.is_empty()) else {
        for mut target in &mut cams {
            if !matches!(*target, RenderTarget::Window(WindowRef::Primary)) {
                *target = RenderTarget::Window(WindowRef::Primary);
            }
        }
        for e in &presenters {
            commands.entity(e).despawn();
        }
        scaled.image = None;
        return;
    };
    let size = scaled_size(window.physical_size(), settings.render_scale);
    if scaled.image.as_ref().is_none_or(|(_, s)| *s != size) {
        let mut image = crate::camera::offscreen_target(size.x, size.y);
        image.sampler = ImageSampler::linear();
        scaled.image = Some((images.add(image), size));
    }
    let Some((handle, _)) = scaled.image.clone() else { return };
    // The image's logical size is the window's.
    let want = ImageRenderTarget {
        handle: handle.clone(),
        scale_factor: size.x as f32 / window.width().max(1.0),
    };
    for mut target in &mut cams {
        if !matches!(&*target, RenderTarget::Image(t) if *t == want) {
            *target = RenderTarget::Image(want.clone());
        }
    }
    // The window's other 2D cameras (the egui overlays) without MSAA from the frame the
    // presenter draws on: Bevy keeps one 2D depth texture per render target, made with the
    // first 2D camera's sample count there, and wgpu rejects a pass whose attachments differ
    // (the overlays' own systems follow a frame later, `overlay_msaa`).
    for (target, mut msaa) in &mut overlays {
        if matches!(target, RenderTarget::Window(_)) && *msaa != Msaa::Off {
            *msaa = Msaa::Off;
        }
    }
    let shown = Some(window.size());
    if view.is_empty() {
        commands.spawn((
            Camera2d,
            Camera { order: PRESENT_ORDER, ..default() },
            Msaa::Off,
            // The palette's colours reach the screen unchanged.
            bevy::core_pipeline::tonemapping::Tonemapping::None,
            RenderLayers::layer(PRESENT_LAYER),
            Presenter,
        ));
        commands.spawn((
            Sprite { image: handle, custom_size: shown, ..default() },
            RenderLayers::layer(PRESENT_LAYER),
            PresentedView,
        ));
        return;
    }
    for mut sprite in &mut view {
        if sprite.image != handle {
            sprite.image = handle.clone();
        }
        if sprite.custom_size != shown {
            sprite.custom_size = shown;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The image keeps the window's shape, at least a pixel each way.
    #[test]
    fn scaled_sizes() {
        assert_eq!(scaled_size(UVec2::new(1920, 1080), 0.75), UVec2::new(1440, 810));
        assert_eq!(scaled_size(UVec2::new(1920, 1080), 0.5), UVec2::new(960, 540));
        assert_eq!(scaled_size(UVec2::new(1, 1), 0.5), UVec2::new(1, 1));
    }

    /// Off at full scale, in VR and with the pixelize look.
    #[test]
    fn only_on_a_desktop_view_below_full_scale() {
        let mut s = Settings::from_args();
        assert!(!active(&s));
        s.render_scale = 0.75;
        assert!(active(&s));
        s.vr = true;
        assert!(!active(&s));
        s.vr = false;
        s.effects.pixelize = true;
        assert_eq!(active(&s), !crate::palette::pixelized(&s));
    }
}
