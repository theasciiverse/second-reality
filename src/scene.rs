//! The engine of the two 3D scenes: objects of flat and smooth polygons, and a
//! recorded animation that moves them and the camera.

use crate::canvas::{Canvas, Rgb, View, vga};

/// One in the matrices and normals.
const UNIT: f32 = 16384.0;
const NEAR: f32 = 512.0;
/// Where the light comes from, seen from the camera.
const LIGHT: [f32; 3] = [12118.0, 10603.0, 3030.0];
/// The scenes fill these lines; the rest is a black border.
pub const TOP: f32 = 25.0;
pub const BOTTOM: f32 = 175.0;
const CENTRE: [f32; 2] = [159.5, 99.5];

/// Larger steps than these, of turn and place, are jumps to somewhere else.
const TURN_STEP: i32 = 4096;
const PLACE_STEP: i32 = 8192;

const TWO_SIDED: u16 = 0x0200;
const SHADES: u16 = 0x0c00;
const SMOOTH: u16 = 0x1000;

struct Face {
    flags: u16,
    colour: i32,
    normal: usize,
    corners: Vec<usize>,
}

/// Faces in drawing order for one side of the object: used when `vertex` is
/// the nearest of all lists' vertices.
struct Order {
    vertex: usize,
    faces: Vec<usize>,
}

struct Object {
    name: Vec<u8>,
    vertices: Vec<[f32; 3]>,
    /// Normal of each vertex, for smooth shading.
    vertex_normals: Vec<usize>,
    normals: Vec<[f32; 3]>,
    faces: Vec<Face>,
    orders: Vec<Order>,
    centre: usize,
}

fn int(d: &[u8], at: usize) -> i32 {
    i32::from(i16::from_le_bytes([d[at], d[at + 1]]))
}

fn long(d: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([d[at], d[at + 1], d[at + 2], d[at + 3]])
}

impl Object {
    fn load(d: &[u8]) -> Self {
        let mut object = Self {
            name: Vec::new(),
            vertices: Vec::new(),
            vertex_normals: Vec::new(),
            normals: Vec::new(),
            faces: Vec::new(),
            orders: Vec::new(),
            centre: 0,
        };
        let (mut at, mut polygons): (usize, &[u8]) = (0, &[]);
        while at + 8 <= d.len() && &d[at..at + 4] != b"END " {
            let tag = &d[at..at + 4];
            let size = long(d, at + 4) as usize;
            let c = &d[at + 8..at + 8 + size];
            at += 8 + size;
            match tag {
                b"NAME" => object.name = c.iter().copied().take_while(|b| *b != 0).collect(),
                b"VERT" => {
                    for v in c[4..].chunks_exact(16).take(int(c, 0) as usize) {
                        object.vertices.push([0, 4, 8].map(|i| long(v, i) as f32));
                        object.vertex_normals.push(int(v, 12) as usize);
                    }
                }
                b"NORM" => {
                    for n in c[4..].chunks_exact(8).take(int(c, 0) as usize) {
                        object.normals.push([0, 2, 4].map(|i| int(n, i) as f32));
                    }
                }
                b"POLY" => polygons = c,
                b"ORD0" => object.centre = int(c, 2) as usize,
                b"ORDE" => {
                    let mut faces = Vec::new();
                    for offset in c[4..].chunks_exact(2).map(|w| int(w, 0) as u16) {
                        if offset == 0 {
                            break;
                        }
                        faces.push(object.faces.len());
                        object
                            .faces
                            .push(Face::load(&polygons[usize::from(offset)..]));
                    }
                    object.orders.push(Order {
                        vertex: int(c, 2) as usize,
                        faces,
                    });
                }
                _ => {}
            }
        }
        object
    }
}

impl Face {
    fn load(d: &[u8]) -> Self {
        let sides = usize::from(d[0]);
        Self {
            flags: u16::from(d[1]) << 8,
            colour: i32::from(d[2]),
            normal: int(d, 4) as usize,
            corners: (0..sides).map(|i| int(d, 6 + 2 * i) as usize).collect(),
        }
    }
}

/// Turn (rows of the matrix) and place of an object or the camera.
#[derive(Clone, Copy, Default)]
struct Pose {
    turn: [i32; 9],
    place: [i32; 3],
}

impl Pose {
    fn rotate(&self, v: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|row| {
            (0..3)
                .map(|i| self.turn[row * 3 + i] as f32 * v[i])
                .sum::<f32>()
                / UNIT
        })
    }

    /// A pose between this one and the next: at `part` 0 this one.
    fn toward(&self, next: &Self, part: f32) -> Self {
        let far = |a: &[i32], b: &[i32], most: i32| {
            a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > most as u32)
        };
        if far(&self.turn, &next.turn, TURN_STEP) || far(&self.place, &next.place, PLACE_STEP) {
            return *self;
        }
        let mix = |a: i32, b: i32| a + ((b - a) as f32 * part).round() as i32;
        Self {
            turn: std::array::from_fn(|i| mix(self.turn[i], next.turn[i])),
            place: std::array::from_fn(|i| mix(self.place[i], next.place[i])),
        }
    }

    fn apply(&self, v: [f32; 3]) -> [f32; 3] {
        let turned = self.rotate(v);
        std::array::from_fn(|i| turned[i] + self.place[i] as f32)
    }
}

pub struct Scene {
    palette: [Rgb; 256],
    objects: Vec<Object>,
    /// Which object each actor of the animation shows; actor 0 is the camera.
    cast: Vec<usize>,
    animation: &'static [u8],
    city: bool,
    // State of the animation.
    poses: Vec<Pose>,
    on: Vec<bool>,
    fov: f32,
    /// The same one frame earlier, which is the frame shown.
    before: Vec<Pose>,
    on_before: Vec<bool>,
    fov_before: f32,
    /// How far the shown moment is on the way to the next frame.
    part: f32,
    at: usize,
    frame: usize,
    over: bool,
}

impl Scene {
    pub fn new(
        main: &'static [u8],
        files: &[&'static [u8]],
        animation: &'static [u8],
        city: bool,
    ) -> Self {
        let list = long(main, 4) as usize;
        let count = int(main, list) as usize;
        let cast: Vec<usize> = (0..count)
            .map(|i| {
                if i == 0 {
                    0
                } else {
                    int(main, list + 2 * i) as usize - 1
                }
            })
            .collect();
        let mut palette = [[0; 3]; 256];
        for (entry, rgb) in palette.iter_mut().zip(main[16..784].as_chunks::<3>().0) {
            *entry = rgb.map(|v| vga(i32::from(v)));
        }
        palette[255] = [0; 3];
        let mut scene = Self {
            palette,
            objects: files.iter().map(|d| Object::load(d)).collect(),
            poses: vec![Pose::default(); count],
            on: vec![false; count],
            cast,
            animation,
            city,
            fov: 0.0,
            before: vec![Pose::default(); count],
            on_before: vec![false; count],
            fov_before: 0.0,
            part: 0.0,
            at: 0,
            frame: 0,
            over: false,
        };
        scene.rewind();
        scene
    }

    fn rewind(&mut self) {
        self.poses.fill(Pose::default());
        self.on.fill(false);
        (self.at, self.frame, self.over) = (0, 0, false);
        self.advance();
    }

    /// Frames in the whole recording.
    pub fn length(&mut self) -> usize {
        self.rewind();
        while !self.over {
            self.advance();
        }
        let frames = self.frame;
        self.rewind();
        frames
    }

    /// Goes to a moment of the recording, counted in frames. Between two
    /// frames everything is on its way from one to the other.
    pub fn seek(&mut self, moment: f64) {
        let frame = moment.max(0.0) as usize;
        if frame + 2 < self.frame {
            self.rewind();
        }
        while self.frame < frame + 2 && !self.over {
            self.before.copy_from_slice(&self.poses);
            self.on_before.copy_from_slice(&self.on);
            self.fov_before = self.fov;
            self.advance();
        }
        self.part = moment.max(0.0).fract() as f32;
    }

    fn byte(&mut self) -> u8 {
        self.at += 1;
        self.animation[self.at - 1]
    }

    /// A step stored in 0, 1, 2 or 4 bytes.
    fn delta(&mut self, size: u32) -> i32 {
        match size & 3 {
            0 => 0,
            1 => i32::from(self.byte() as i8),
            2 => i32::from(i16::from_le_bytes([self.byte(), self.byte()])),
            _ => i32::from_le_bytes([self.byte(), self.byte(), self.byte(), self.byte()]),
        }
    }

    /// Reads the changes up to the next frame.
    fn advance(&mut self) {
        let mut actor = 0;
        loop {
            let mut a = self.byte();
            if a == 0xff {
                a = self.byte();
                if a <= 0x7f {
                    self.fov = f32::from(a) * 256.0;
                    self.frame += 1;
                    return;
                }
                if a == 0xff {
                    self.over = true;
                    return;
                }
            }
            if a & 0xc0 == 0xc0 {
                actor = usize::from(a & 0x3f) << 4;
                a = self.byte();
            }
            actor = actor & 0xff0 | usize::from(a & 15);
            match a & 0xc0 {
                0x80 => self.on[actor] = true,
                0x40 => self.on[actor] = false,
                _ => {}
            }
            let mut flags = 0;
            for i in 0..u32::from(a >> 4 & 3) {
                flags |= u32::from(self.byte()) << (8 * i);
            }
            for i in 0..3 {
                let step = self.delta(flags >> (2 * i));
                let place = &mut self.poses[actor].place[i as usize];
                *place = place.wrapping_add(step);
            }
            let size = if flags & 0x40 != 0 { 2 } else { 1 };
            for i in 0..9 {
                if flags & (0x80 << i) != 0 {
                    let step = self.delta(size);
                    self.poses[actor].turn[i] += step;
                }
            }
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, view: View) {
        let poses: Vec<Pose> = self
            .before
            .iter()
            .zip(&self.poses)
            .map(|(before, next)| before.toward(next, self.part))
            .collect();
        let camera = poses[0];
        let mut shown: Vec<(f32, usize, Pose)> = Vec::new();
        for (actor, pose) in poses.iter().enumerate().skip(1) {
            if !self.on_before[actor] {
                continue;
            }
            let object = &self.objects[self.cast[actor]];
            let mut seen = Pose::default();
            for row in 0..3 {
                for col in 0..3 {
                    let sum: i64 = (0..3)
                        .map(|i| {
                            i64::from(camera.turn[row * 3 + i]) * i64::from(pose.turn[i * 3 + col])
                        })
                        .sum();
                    seen.turn[row * 3 + col] = (sum >> 14) as i32;
                }
            }
            seen.place = camera.apply(pose.place.map(|v| v as f32)).map(|v| v as i32);
            let depth = if self.city && object.name.get(1) == Some(&b'_') {
                1.0e9
            } else if self.city
                && (1800..2200).contains(&((self.frame - 1) * 2))
                && object.name.get(1..4) == Some(b"s01")
            {
                1.0
            } else {
                seen.apply(object.vertices[object.centre])[2]
            };
            shown.push((depth, actor, seen));
        }
        shown.sort_by(|a, b| b.0.total_cmp(&a.0));
        let half = self.fov_before / 65536.0 * std::f32::consts::PI;
        let zoom = [160.0 / half.tan(), 160.0 / half.tan() * 225.0 / 256.0];
        for (_, actor, pose) in shown {
            let object = &self.objects[self.cast[actor]];
            self.draw_object(object, &pose, &poses[actor], zoom, canvas, view);
        }
    }

    fn draw_object(
        &self,
        object: &Object,
        pose: &Pose,
        world: &Pose,
        zoom: [f32; 2],
        canvas: &mut Canvas,
        view: View,
    ) {
        let vertices: Vec<[f32; 3]> = object.vertices.iter().map(|v| pose.apply(*v)).collect();
        let Some(order) = object
            .orders
            .iter()
            .min_by(|a, b| vertices[a.vertex][2].total_cmp(&vertices[b.vertex][2]))
        else {
            return;
        };
        let bright = |normal: usize| {
            let n = pose.rotate(object.normals[normal]);
            let light = (0..3).map(|i| n[i] * LIGHT[i]).sum::<f32>() / 2_097_152.0 + 128.0;
            light.clamp(0.0, 255.0)
        };
        let clip = [view.at(0.0, TOP), view.at(320.0, BOTTOM)];
        let mut corners: Vec<([f32; 3], f32)> = Vec::new();
        let mut near: Vec<([f32; 3], f32)> = Vec::new();
        let mut flat: Vec<[f32; 2]> = Vec::new();
        for face in order.faces.iter().map(|i| &object.faces[*i]) {
            let v = vertices[face.corners[0]];
            let n = pose.rotate(object.normals[face.normal]);
            if face.flags & TWO_SIDED == 0 && (0..3).map(|i| n[i] * v[i]).sum::<f32>() >= 0.0 {
                continue;
            }
            // Shades of the face's colour: 8, 16 or 32 of them.
            let step = match face.flags & SHADES {
                0 => None,
                0x400 => Some(32.0),
                0x800 => Some(16.0),
                _ => Some(8.0),
            };
            let shade = |normal: usize| step.map_or(1.0, |s| (bright(normal) / s).clamp(1.0, 30.0));
            let smooth = face.flags & SMOOTH != 0 && step.is_some();
            let whole = shade(face.normal);
            corners.clear();
            corners.extend(face.corners.iter().map(|c| {
                let light = if smooth {
                    shade(object.vertex_normals[*c])
                } else {
                    whole
                };
                (vertices[*c], light)
            }));
            // Cut away what lies behind the camera.
            near.clear();
            for (i, (a, la)) in corners.iter().enumerate() {
                let (b, lb) = corners[(i + 1) % corners.len()];
                if a[2] >= NEAR {
                    near.push((*a, *la));
                }
                if (a[2] >= NEAR) != (b[2] >= NEAR) {
                    let part = (NEAR - a[2]) / (b[2] - a[2]);
                    near.push((
                        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part),
                        la + (lb - la) * part,
                    ));
                }
            }
            if near.len() < 3 {
                continue;
            }
            flat.clear();
            flat.extend(near.iter().map(|(v, _)| {
                view.at(
                    v[0] * zoom[0] / v[2] + CENTRE[0],
                    v[1] * zoom[1] / v[2] + CENTRE[1],
                )
            }));
            let slope = if smooth {
                slope(&flat, &near)
            } else {
                [0.0, 0.0, whole]
            };
            let colour = |light: f32| {
                self.palette[(face.colour + light.clamp(1.0, 30.0) as i32).clamp(0, 255) as usize]
            };
            let plain = colour(whole);
            let mark = mark(face, smooth, world.rotate(object.normals[face.normal]));
            let wide = canvas.w;
            let mut spans = std::mem::take(&mut canvas.px);
            let mut marks = std::mem::take(&mut canvas.marks);
            canvas.scan(&flat, |line, from, to| {
                let y = line as f32 + 0.5;
                if y < clip[0][1] || y > clip[1][1] {
                    return;
                }
                let from = from.max(clip[0][0].max(0.0) as usize);
                let to = to.min(clip[1][0] as usize);
                if from >= to {
                    return;
                }
                marks[line * wide + from..line * wide + to].fill(mark);
                let span = &mut spans[line * wide + from..line * wide + to];
                if smooth {
                    for (x, px) in span.iter_mut().enumerate() {
                        let x = (from + x) as f32 + 0.5;
                        *px = colour(slope[0] * x + slope[1] * y + slope[2]);
                    }
                } else {
                    span.fill(plain);
                }
            });
            canvas.px = spans;
            canvas.marks = marks;
        }
    }
}

/// What the surfaces of a scene are, for the characters they are made of:
/// which way they face (0 to 2, the axes of the world), 3 for round things,
/// times 256, and a number of the colour, never 0.
fn mark(face: &Face, smooth: bool, normal: [f32; 3]) -> u16 {
    let axis = (0..3)
        .max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs()))
        .unwrap_or(0);
    let way = if smooth { 3 } else { axis as u16 };
    way << 8 | (face.colour as u16 & 255).max(1)
}

/// The plane of light over the screen through a smooth face's corners.
fn slope(flat: &[[f32; 2]], corners: &[([f32; 3], f32)]) -> [f32; 3] {
    // The widest triangle from the first corner gives the steadiest plane.
    let mut best = (0.0, [0.0, 0.0, corners[0].1]);
    for i in 1..flat.len() - 1 {
        let (a, b, c) = (flat[0], flat[i], flat[i + 1]);
        let (la, lb, lc) = (corners[0].1, corners[i].1, corners[i + 1].1);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() > best.0 {
            let dx = ((lb - la) * (c[1] - a[1]) - (lc - la) * (b[1] - a[1])) / area;
            let dy = ((lc - la) * (b[0] - a[0]) - (lb - la) * (c[0] - a[0])) / area;
            best = (area.abs(), [dx, dy, la - dx * a[0] - dy * a[1]]);
        }
    }
    best.1
}
