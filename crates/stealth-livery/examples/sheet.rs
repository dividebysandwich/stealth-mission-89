//! Draws aircraft in a livery without the game, for a look at liveries and at a model's paint:
//!
//!     cargo run -p stealth-livery --example sheet -- <out folder> <livery.json|-> [model ...]
//!
//! In the livery's place also `auto:<blue|red>:<theater>:<era>` (what each wears there) or the name
//! of one of the game's. Each model gets a PPM of six views. `-` paints a test pattern: what stays magenta takes no
//! paint, the discs are the markings' places.

#[path = "../tests/common/mod.rs"]
mod common;

use glam::{Vec2, Vec3};
use stealth_livery::format::{Camo, Facing, Fill, Layer, Mark, Pattern, Place};
use stealth_livery::{
    Anchors, Atlas, Catalogue, Colour, Livery, Marks, Picture, Side, Texels, Tools,
};
use stealth_livery::{anchor, bake, ramps, unwrap};

const W: usize = 420;
const H: usize = 300;

fn test_livery() -> Livery {
    let fill =
        |c, facing| Layer::Fill(Fill { color: Colour(c), facing, panel: None, mirror: false });
    let mut layers = vec![
        fill([110, 140, 100], None),
        fill([150, 170, 190], Some(Facing::Down)),
        Layer::Camo(Camo {
            pattern: Pattern::Blotch,
            colors: vec![Colour([120, 95, 60]), Colour([60, 80, 55])],
            scale: 3.0,
            cover: 0.35,
            seed: 5,
            facing: Some(Facing::Up),
            mirror: false,
        }),
    ];
    for name in anchor::NAMES {
        layers.push(Layer::Mark(Mark {
            id: "test".into(),
            at: Place::Anchor(name.into()),
            facing: None,
            size: 1.4,
            turn: 0.0,
            mirror: false,
        }));
    }
    Livery::new("Test", "", layers)
}

fn sample(p: &Picture, uv: Vec2) -> [f32; 4] {
    let n = p.size as usize;
    let at = |v: f32| ((v * n as f32) as usize).min(n - 1);
    let i = (at(uv.y) * n + at(uv.x)) * 4;
    std::array::from_fn(|k| p.data[i + k] as f32)
}

fn view(
    atlas: &Atlas,
    pic: &Picture,
    right: Vec3,
    up: Vec3,
    scale: f32,
    mid: Vec3,
) -> Vec<[u8; 3]> {
    let out = right.cross(up);
    let mut img = vec![[40u8, 50, 60]; W * H];
    let mut depth = vec![f32::MIN; W * H];
    for (f, uv) in atlas.faces.iter().zip(&atlas.uv).filter(|(f, _)| f.weight >= 1.0) {
        let n = f.normal();
        if n.dot(out) <= 0.0 {
            continue;
        }
        let p = f.p.map(|p| {
            let p = p - mid;
            Vec2::new(W as f32 / 2.0 + p.dot(right) * scale, H as f32 / 2.0 - p.dot(up) * scale)
        });
        let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
        if area.abs() < 1e-6 {
            continue;
        }
        let lo = p[0].min(p[1]).min(p[2]).max(Vec2::ZERO);
        let hi = p[0].max(p[1]).max(p[2]);
        for y in lo.y as usize..(hi.y.max(0.0) as usize + 1).min(H) {
            for x in lo.x as usize..(hi.x.max(0.0) as usize + 1).min(W) {
                let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let s = (q - p[0]).perp_dot(p[2] - p[0]) / area;
                let t = (p[1] - p[0]).perp_dot(q - p[0]) / area;
                if s < 0.0 || t < 0.0 || s + t > 1.0 {
                    continue;
                }
                let d = f.p.map(|v| v.dot(out));
                let z = d[0] + (d[1] - d[0]) * s + (d[2] - d[0]) * t;
                if z <= depth[y * W + x] {
                    continue;
                }
                depth[y * W + x] = z;
                let shade = ramps::shade(n);
                let bare = [220.0, 30.0, 200.0];
                let c = match uv {
                    Some(uv) => {
                        let c = sample(pic, uv[0] + (uv[1] - uv[0]) * s + (uv[2] - uv[0]) * t);
                        let a = c[3] / 255.0;
                        std::array::from_fn(|k| c[k] * a + 130.0 * (1.0 - a))
                    }
                    None => bare,
                };
                img[y * W + x] = c.map(|v: f32| (v * shade).clamp(0.0, 255.0) as u8);
            }
        }
    }
    img
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = Catalogue::load(|f| Ok(std::fs::read_to_string(common::assets().join(f))?)).unwrap();
    let mut marks = all.marks.clone();
    let test = r##"{"test": [{"color": "#ffffff", "disc": [0, 0, 1]}, {"color": "#d02020", "star": [0, 0, 0.95]}]}"##;
    marks.0.extend(Marks::from_json(test).unwrap().0);
    let livery = |model: &str| -> Option<Livery> {
        let aircraft = all.type_of(model)?;
        let auto: Vec<&str> = args[1].split(':').collect();
        match auto[..] {
            ["-"] => Some(test_livery()),
            ["auto", side, theater, era] => {
                let side = if side == "red" { Side::Red } else { Side::Blue };
                let e = all.automatic(aircraft, side, theater, era)?;
                Some(all.livery(e, aircraft))
            }
            _ if args[1].ends_with(".json") => {
                Some(Livery::from_json(&std::fs::read_to_string(&args[1]).unwrap()).unwrap())
            }
            _ => all.of(aircraft).find(|e| e.id == args[1]).map(|e| all.livery(e, aircraft)),
        }
    };
    let aircraft = common::models().into_iter().map(|(m, f)| (m.to_string(), f));
    for (model, faces) in aircraft.chain(common::vehicles()) {
        if args.len() > 2 && !args[2..].iter().any(|a| model.ends_with(a.as_str())) {
            continue;
        }
        let Some(livery) = livery(&model) else { continue };
        let anchors = Anchors::of(&faces);
        let atlas = unwrap(faces);
        let texels = Texels::new(&atlas, 1024);
        let pic = bake(
            &livery,
            &texels,
            Tools { atlas: &atlas, anchors: &anchors, marks: &marks, images: &livery.images },
        );
        let points = || atlas.faces.iter().filter(|f| f.weight >= 1.0).flat_map(|f| f.p);
        let (lo, hi) = (points().reduce(Vec3::min).unwrap(), points().reduce(Vec3::max).unwrap());
        let size = hi - lo;
        let scale = (W as f32 / size.z.max(size.x)).min(H as f32 / size.x.max(size.y)) * 0.96;
        let views = [
            (Vec3::Z, Vec3::Y),
            (Vec3::Z, Vec3::NEG_X),
            (Vec3::new(0.6, 0.0, 0.8), Vec3::new(-0.35, 0.9, 0.26)),
            (Vec3::NEG_Z, Vec3::Y),
            (Vec3::Z, Vec3::X),
            (Vec3::new(0.7, 0.0, -0.714), Vec3::new(0.3, 0.907, 0.294)),
        ];
        let tiles: Vec<_> = views
            .iter()
            .map(|&(r, u)| {
                let r = r.normalize();
                let u = (u - r * u.dot(r)).normalize();
                view(&atlas, &pic, r, u, scale, (lo + hi) / 2.0)
            })
            .collect();
        let mut out = format!("P6\n{} {}\n255\n", W * 3, H * 2).into_bytes();
        for row in 0..2 {
            for y in 0..H {
                for tile in &tiles[row * 3..row * 3 + 3] {
                    out.extend(tile[y * W..(y + 1) * W].as_flattened());
                }
            }
        }
        std::fs::write(format!("{}/{model}.ppm", args[0]), out).unwrap();
    }
}
