//! The paint shop: dresses the aircraft models in what they wear (`Wears`).
//!
//! `dress` lays a model out and paints its texture in the background, then changes the painted
//! meshes for ones with their places on the texture (`body`), with a material that has it
//! (`PaletteMaterial::livery`). Until then, and if anything is missing, the plain model shows.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::storage::ShaderBuffer;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use stealth_livery::{Catalogue, Livery, Picture, Texels, Tools, bake};

use super::body::Body;
use super::wardrobe::Liveries;
use crate::models::{ExhaustGlow, ModelAssets, ModelLibrary};
use crate::palette_material::PaletteMaterial;

/// The textures' sizes: the player's own aircraft, seen from a few metres, and the others.
/// (Browsers and phones paint on one thread and have less memory.)
const LEAN: bool = cfg!(any(target_arch = "wasm32", target_os = "android"));
const OWN_SIZE: u32 = if LEAN { 1024 } else { 2048 };
const OTHER_SIZE: u32 = 512;
/// A texture nobody has worn for this long (seconds) is dropped, looked for this often.
const KEEP: f32 = 60.0;
const SWEEP: f32 = 5.0;
/// Frames a texture has to reach the graphics card before it is worn.
const SETTLE: u8 = 3;

/// A livery to wear, known by its content.
#[derive(Debug)]
pub struct Paint {
    pub livery: Livery,
    key: u64,
}

impl Paint {
    pub fn new(livery: Livery) -> Arc<Self> {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        livery.to_json().hash(&mut h);
        Arc::new(Self { livery, key: h.finish() })
    }

    pub fn key(&self) -> u64 {
        self.key
    }
}

/// On an aircraft model's root (or a root with some of its meshes): what it wears.
#[derive(Component, Clone)]
pub struct Wears {
    /// The model's root node (`aircraft_024`).
    pub model: String,
    /// None: the plain model.
    pub paint: Option<Arc<Paint>>,
    /// This texture instead (the editor's, painted while it shows).
    pub live: Option<Handle<Image>>,
    /// The player's own: painted finer.
    pub own: bool,
}

/// What a root's meshes are dressed in now.
#[derive(Component)]
pub(super) struct Dressed(Option<Worn>);

#[derive(Clone, Copy, PartialEq)]
enum Worn {
    /// `Paint::key`.
    Paint(u64),
    Live(AssetId<Image>),
}

/// On a dressed mesh: its plain one.
#[derive(Component)]
pub(super) struct Plain(pub Handle<Mesh>);

/// On a mesh cut out of a model's (the hull seen from the cockpit): the mesh it is from and which
/// of its triangles, and whether each is turned over.
#[derive(Component)]
pub struct CutFrom {
    pub mesh: Handle<Mesh>,
    pub kept: Vec<(u32, bool)>,
}

enum Laid {
    Under(Task<Arc<Body>>),
    Done(Arc<Body>),
    /// No livery for this model.
    Never,
}

/// Materials with a texture, by the plain ones' colour word, flags and shader globals.
type Coated = HashMap<(u32, u32, AssetId<ShaderBuffer>), Handle<PaletteMaterial>>;

enum Coat {
    Wet(Task<Picture>),
    /// Its texture, the frames since it was made and its materials.
    Dry {
        image: Handle<Image>,
        age: u8,
        materials: Coated,
    },
}

/// The aircraft models laid out and the textures painted for them.
#[derive(Resource, Default)]
pub(super) struct Paintshop {
    bodies: HashMap<String, Laid>,
    /// The painted meshes, by the plain ones.
    meshes: HashMap<AssetId<Mesh>, Handle<Mesh>>,
    /// By model, livery and size; and when each was last worn (seconds).
    coats: HashMap<(String, u64, u32), (Coat, f32)>,
    swept: f32,
}

impl Paintshop {
    /// The model laid out, once it is.
    pub(super) fn body(
        &mut self,
        assets: &ModelAssets,
        library: &mut ModelLibrary,
        server: &AssetServer,
        model: &str,
    ) -> Option<Arc<Body>> {
        if !self.bodies.contains_key(model) {
            let laid = if stealth_livery::ramps::of(model).is_none() {
                Laid::Never
            } else {
                let file = library.load(server, super::body::file_of(model));
                let faces = assets.livery_faces(&file, model)?;
                Laid::Under(AsyncComputeTaskPool::get().spawn(async move { Body::new(faces) }))
            };
            self.bodies.insert(model.into(), laid);
        }
        let laid = self.bodies.get_mut(model)?;
        if let Laid::Under(task) = laid {
            *laid = Laid::Done(block_on(poll_once(task))?);
        }
        match laid {
            Laid::Done(b) => Some(b.clone()),
            _ => None,
        }
    }

    /// Has the model's coat of a livery painted, and its texture made once it is.
    fn coat(
        &mut self,
        images: &mut Assets<Image>,
        catalogue: &Arc<Catalogue>,
        body: &Arc<Body>,
        key: &(String, u64, u32),
        paint: &Arc<Paint>,
        now: f32,
    ) {
        let (coat, worn) = self.coats.entry(key.clone()).or_insert_with(|| {
            let (body, paint, all, size) = (body.clone(), paint.clone(), catalogue.clone(), key.2);
            let task = AsyncComputeTaskPool::get().spawn(async move {
                let texels = Texels::new(&body.atlas, size);
                let tools = Tools {
                    atlas: &body.atlas,
                    anchors: &body.anchors,
                    marks: &all.marks,
                    images: &paint.livery.images,
                };
                bake(&paint.livery, &texels, tools)
            });
            (Coat::Wet(task), now)
        });
        *worn = now;
        if let Coat::Wet(task) = coat {
            let Some(picture) = block_on(poll_once(task)) else { return };
            let image = images.add(image_of(picture));
            *coat = Coat::Dry { image, age: 0, materials: Coated::new() };
        }
    }
}

/// A painted texture for the graphics card, with all its sizes.
pub fn image_of(p: Picture) -> Image {
    let size = Extent3d { width: p.size, height: p.size, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = p.levels;
    image.data = Some(p.data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: if LEAN { 1 } else { 4 },
        ..default()
    });
    image
}

type Meshes<'w, 's> = Query<
    'w,
    's,
    (
        &'static Mesh3d,
        &'static MeshMaterial3d<PaletteMaterial>,
        Option<&'static Plain>,
        Option<&'static CutFrom>,
    ),
    Without<ExhaustGlow>,
>;

/// Puts on every aircraft what it `Wears`, as soon as that is painted. (One may go in the same
/// frame: `try_insert`.)
#[allow(clippy::too_many_arguments)]
pub(super) fn dress(
    mut commands: Commands,
    mut shop: ResMut<Paintshop>,
    liveries: Res<Liveries>,
    assets: ModelAssets,
    mut library: ResMut<ModelLibrary>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<PaletteMaterial>>,
    time: Res<Time<Real>>,
    roots: Query<(Entity, &Wears, Option<&Dressed>)>,
    children: Query<&Children>,
    meshes: Meshes,
) {
    for (coat, _) in shop.coats.values_mut() {
        if let Coat::Dry { age, .. } = coat {
            *age = age.saturating_add(1);
        }
    }
    let now = time.elapsed_secs();
    let shop = &mut *shop;
    for (root, wears, dressed) in &roots {
        let wanted = match &wears.live {
            Some(h) => Some(Worn::Live(h.id())),
            None => wears.paint.as_ref().map(|p| Worn::Paint(p.key)),
        };
        if dressed.map_or(wanted.is_none(), |d| d.0 == wanted) {
            continue;
        }
        let Some(wanted) = wanted else {
            // Back to the plain model.
            for e in children.iter_descendants(root) {
                let Ok((_, material, Some(plain), _)) = meshes.get(e) else { continue };
                let mut m = materials.get(&material.0).cloned().unwrap_or_default();
                m.livery = None;
                commands
                    .entity(e)
                    .try_insert((Mesh3d(plain.0.clone()), MeshMaterial3d(materials.add(m))))
                    .try_remove::<Plain>();
            }
            commands.entity(root).try_insert(Dressed(None));
            continue;
        };
        let Some(body) = shop.body(&assets, &mut library, &server, &wears.model) else { continue };
        let size = if wears.own { OWN_SIZE } else { OTHER_SIZE };
        let mut live = Coated::new();
        let (image, made) = match (&wears.live, &wears.paint) {
            (Some(image), _) => (image.clone(), &mut live),
            (None, None) => continue,
            (None, Some(paint)) => {
                let key = (wears.model.clone(), paint.key, size);
                shop.coat(&mut images, &liveries.catalogue, &body, &key, paint, now);
                match shop.coats.get_mut(&key) {
                    Some((Coat::Dry { image, age, materials }, _)) if *age >= SETTLE => {
                        (image.clone(), materials)
                    }
                    _ => continue,
                }
            }
        };
        for e in children.iter_descendants(root) {
            let Ok((mesh, material, plain, cut)) = meshes.get(e) else { continue };
            let plain = plain.map_or(&mesh.0, |p| &p.0);
            let from = cut.map_or(plain, |c| &c.mesh);
            if !body.paints(from.id()) {
                continue;
            }
            // (A cut mesh is its own; the others are shared by all aircraft of the type.)
            let shared = shop.meshes.get(&plain.id()).filter(|_| cut.is_none()).cloned();
            let painted = match shared {
                Some(h) => h,
                None => {
                    let tris = assets.triangles(from);
                    let kept = cut.map(|c| &c.kept[..]);
                    let Some(m) = body.mesh(from.id(), &tris, kept) else { continue };
                    let h = assets.mesh_data.reserve_handle();
                    let to = h.clone();
                    commands.queue(move |world: &mut World| {
                        let _ = world.resource_mut::<Assets<Mesh>>().insert(&to, m);
                    });
                    if cut.is_none() {
                        shop.meshes.insert(plain.id(), h.clone());
                    }
                    h
                }
            };
            let Some(m) = materials.get(&material.0) else { continue };
            let m = PaletteMaterial { livery: Some(image.clone()), ..m.clone() };
            let material = made
                .entry((m.params.word, m.params.flags, m.globals.id()))
                .or_insert_with(|| materials.add(m))
                .clone();
            commands.entity(e).try_insert((
                Mesh3d(painted),
                MeshMaterial3d(material),
                Plain(plain.clone()),
            ));
        }
        commands.entity(root).try_insert(Dressed(Some(wanted)));
    }
}

/// Drops the textures nobody wears any more, and the models laid out for them.
pub(super) fn sweep(mut shop: ResMut<Paintshop>, time: Res<Time<Real>>, roots: Query<&Wears>) {
    let now = time.elapsed_secs();
    if now - shop.swept < SWEEP {
        return;
    }
    shop.swept = now;
    let worn: std::collections::HashSet<(&str, u64, bool)> = roots
        .iter()
        .filter_map(|w| Some((w.model.as_str(), w.paint.as_ref()?.key, w.own)))
        .collect();
    let shop = &mut *shop;
    shop.coats.retain(|(model, key, size), (_, used)| {
        if worn.contains(&(model.as_str(), *key, *size == OWN_SIZE)) {
            *used = now;
        }
        now - *used < KEEP
    });
    let coats = &shop.coats;
    let mut gone = Vec::new();
    shop.bodies.retain(|model, laid| {
        let keep = !matches!(laid, Laid::Done(_))
            || coats.keys().any(|k| k.0 == *model)
            || roots.iter().any(|w| w.live.is_some() && w.model == *model);
        if !keep && let Laid::Done(b) = laid {
            gone.extend(b.meshes());
        }
        keep
    });
    for m in gone {
        shop.meshes.remove(&m);
    }
}
