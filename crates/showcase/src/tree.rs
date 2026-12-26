//! A tiny procedural tree so the viewport reacts to the inspector.

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, epaint::PathShape, pos2, vec2};

#[derive(Clone, PartialEq)]
pub struct TreeParams {
    pub seed: f64,
    pub height: f64,
    pub radius: f64,
    pub levels: f64,
    pub children: f64,
    pub spread: f64,
    pub gravity: f64,
    pub leaf_size: f64,
    pub leaf_density: f64,
    pub leaves: bool,
    pub wind: bool,
    pub wind_strength: f64,
}

impl Default for TreeParams {
    fn default() -> Self {
        Self {
            seed: 1204.0,
            height: 8.4,
            radius: 0.32,
            levels: 6.0,
            children: 2.0,
            spread: 34.0,
            gravity: 0.12,
            leaf_size: 0.9,
            leaf_density: 0.65,
            leaves: true,
            wind: false,
            wind_strength: 0.3,
        }
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn signed(&mut self) -> f32 {
        self.next() * 2.0 - 1.0
    }
}

pub struct Look {
    pub bark: Color32,
    pub leaf: [Color32; 3],
    pub wireframe: bool,
}

pub struct Stats {
    pub branches: usize,
    pub leaves: usize,
}

struct Grow<'a> {
    painter: &'a Painter,
    params: &'a TreeParams,
    look: &'a Look,
    rng: Rng,
    time: f32,
    scale: f32,
    stats: Stats,
    foliage: Vec<(Pos2, f32, usize)>,
}

impl Grow<'_> {
    fn branch(&mut self, from: Pos2, angle: f32, len: f32, width: f32, level: u32) {
        let p = self.params;
        let sway = if p.wind {
            (self.time * 1.7 + from.y * 0.02).sin()
                * p.wind_strength as f32
                * 0.025
                * (level as f32 + 1.0)
        } else {
            0.0
        };
        let a = angle + sway;
        let to = from + vec2(a.sin(), -a.cos()) * len;
        self.stats.branches += 1;
        let w = if self.look.wireframe {
            1.0
        } else {
            width.max(0.8)
        };
        self.painter
            .line_segment([from, to], Stroke::new(w, self.look.bark));
        if level + 1 >= p.levels as u32 {
            if p.leaves {
                let n = (p.leaf_density * 9.0).round() as usize;
                for _ in 0..n {
                    let off = vec2(self.rng.signed(), self.rng.signed()) * len * 0.85;
                    let r = self.scale * 0.11 * p.leaf_size as f32 * (0.6 + self.rng.next() * 0.6);
                    let tone = (self.rng.next() * 3.0) as usize;
                    self.foliage
                        .push((to + off + vec2(sway * len, 0.0), r, tone.min(2)));
                    self.stats.leaves += 1;
                }
            }
            return;
        }
        let kids = p.children as u32 + 1;
        for i in 0..kids {
            let t = i as f32 / (kids - 1) as f32 - 0.5;
            let bend = t * 2.0 * (p.spread as f32).to_radians() + self.rng.signed() * 0.18;
            let mut child = angle + bend;
            child += child.sin() * p.gravity as f32;
            let start = from
                + (to - from)
                    * if i == 1 && kids > 2 {
                        1.0
                    } else {
                        0.82 + self.rng.next() * 0.18
                    };
            let l = len * (0.68 + self.rng.next() * 0.16);
            self.branch(start, child, l, width * 0.62, level + 1);
        }
    }
}

pub fn draw(painter: &Painter, area: Rect, params: &TreeParams, look: &Look, time: f32) -> Stats {
    let scale = (area.height() * 0.84) / 14.0;
    let mut g = Grow {
        painter,
        params,
        look,
        rng: Rng((params.seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
        time,
        scale,
        stats: Stats {
            branches: 0,
            leaves: 0,
        },
        foliage: Vec::new(),
    };
    let base = pos2(area.center().x, area.bottom() - area.height() * 0.08);
    let trunk = params.height as f32 * scale * 0.34;
    g.branch(base, 0.0, trunk, params.radius as f32 * scale * 0.8, 0);
    for &(at, r, tone) in &g.foliage {
        let fill = look.leaf[tone];
        let pts = vec![
            at + vec2(-r, 0.0),
            at + vec2(0.0, -r * 0.55),
            at + vec2(r, 0.0),
            at + vec2(0.0, r * 0.55),
        ];
        if look.wireframe {
            painter.add(PathShape::closed_line(pts, Stroke::new(0.6, fill)));
        } else {
            painter.add(PathShape::convex_polygon(pts, fill, Stroke::NONE));
        }
    }
    g.stats
}
