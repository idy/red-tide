use glam::{EulerRot, Mat3, Mat4, Vec3};
use raylib_sys as rl;
use std::f32::consts::{PI, TAU};

type Point = [f32; 3];

#[derive(Default)]
pub struct Geo {
    vertices: Vec<[f32; 9]>,
}

pub fn rgb(color: u32) -> Point {
    [16, 8, 0].map(|shift| ((color >> shift) & 255) as f32 / 255.)
}

impl Geo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self) -> usize {
        self.vertices.len() / 3
    }

    pub fn attach(&mut self, other: &Geo, pose: Mat4) {
        self.vertices.extend(other.vertices.iter().map(|vertex| {
            let point = pose.transform_point3(Vec3::from_slice(vertex));
            let normal = pose.transform_vector3(Vec3::from_slice(&vertex[3..]));
            [
                point.x, point.y, point.z, normal.x, normal.y, normal.z, vertex[6], vertex[7],
                vertex[8],
            ]
        }));
    }

    fn push(&mut self, points: &[Vec3], color: u32) {
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero();
        if normal.length_squared() < 0.5 {
            return;
        }
        let [red, green, blue] = rgb(color);
        for step in 2..points.len() {
            for pos in [points[0], points[step - 1], points[step]] {
                self.vertices.push([
                    pos.x, pos.y, pos.z, normal.x, normal.y, normal.z, red, green, blue,
                ]);
            }
        }
    }

    pub fn tri(&mut self, first: Point, second: Point, third: Point, color: u32) {
        self.push(&[first, second, third].map(Vec3::from), color);
    }

    pub fn quad(&mut self, first: Point, second: Point, third: Point, fourth: Point, color: u32) {
        self.push(&[first, second, third, fourth].map(Vec3::from), color);
    }

    pub fn box3(&mut self, center: Point, size: Point, color: u32) {
        self.block(center, size, [0.; 3], color);
    }

    pub fn block(&mut self, center: Point, size: Point, angles: Point, color: u32) {
        let basis = Mat3::from_euler(EulerRot::ZYX, angles[2], angles[1], angles[0]);
        let corners: [Vec3; 8] = std::array::from_fn(|index| {
            let sign = Vec3::new(
                (index & 1) as f32,
                ((index >> 1) & 1) as f32,
                ((index >> 2) & 1) as f32,
            ) - Vec3::splat(0.5);
            Vec3::from(center) + basis * (Vec3::from(size) * sign)
        });
        for face in [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 4, 6, 2],
            [1, 3, 7, 5],
        ] {
            self.push(&face.map(|index| corners[index]), color);
        }
    }

    pub fn ell(&mut self, center: Point, radii: Point, sides: usize, rings: usize, color: u32) {
        let vertex = |side: usize, ring: usize| {
            let (height, width) = ((ring as f32 / rings as f32 - 0.5) * PI).sin_cos();
            let (east, north) = (TAU * (side % sides) as f32 / sides as f32).sin_cos();
            let width = width.max(0.);
            Vec3::from(center) + Vec3::from(radii) * Vec3::new(east * width, height, north * width)
        };
        for side in 0..sides {
            for ring in 0..rings {
                let coords = [
                    vertex(side, ring),
                    vertex(side + 1, ring),
                    vertex(side + 1, ring + 1),
                    vertex(side, ring + 1),
                ];
                let face = if ring == 0 {
                    &coords[1..]
                } else if ring + 1 == rings {
                    &coords[..3]
                } else {
                    &coords[..]
                };
                self.push(face, color);
            }
        }
    }

    pub fn tube(&mut self, from: Point, to: Point, base: f32, top: f32, sides: usize, color: u32) {
        let start = Vec3::from(from);
        let end = Vec3::from(to);
        let axis = (end - start).normalize_or_zero();
        if axis == Vec3::ZERO {
            return;
        }
        let (right, up) = axis.any_orthonormal_pair();
        let radial = |index: usize| {
            let (sine, cosine) = (TAU * (index % sides) as f32 / sides as f32).sin_cos();
            right * cosine + up * sine
        };
        for index in 0..sides {
            let first = radial(index);
            let second = radial(index + 1);
            let near = start + first * base;
            let next = start + second * base;
            let far = end + first * top;
            let last = end + second * top;
            if base > 0. {
                self.push(&[start, next, near], color)
            }
            if top > 0. {
                self.push(&[end, far, last], color)
            }
            if base == 0. {
                self.push(&[start, last, far], color)
            } else if top == 0. {
                self.push(&[near, next, end], color)
            } else {
                self.push(&[near, next, last, far], color)
            }
        }
    }
}

pub struct Mesh {
    array: u32,
    buffer: u32,
    pub triangles: usize,
}
impl Mesh {
    pub unsafe fn new(source: Geo) -> Self {
        let triangles = source.count();
        let array = rl::rlLoadVertexArray();
        if array != 0 {
            rl::rlEnableVertexArray(array);
        }
        let buffer = rl::rlLoadVertexBuffer(
            source.vertices.as_ptr().cast(),
            (triangles * 3 * 36) as i32,
            false,
        );
        assert!(buffer != 0);
        if array != 0 {
            Self::attributes();
            rl::rlDisableVertexArray();
        }
        rl::rlDisableVertexBuffer();
        Self {
            array,
            buffer,
            triangles,
        }
    }
    unsafe fn attributes() {
        for (attribute, offset) in [(0, 0), (2, 12), (3, 24)] {
            rl::rlSetVertexAttribute(attribute, 3, 0x1406, false, 36, offset);
            rl::rlEnableVertexAttribute(attribute);
        }
    }
    pub unsafe fn draw(&self) {
        if self.array == 0 || !rl::rlEnableVertexArray(self.array) {
            rl::rlEnableVertexBuffer(self.buffer);
            Self::attributes();
        }
        rl::rlDrawVertexArray(0, (self.triangles * 3) as i32);
    }
}
impl Drop for Mesh {
    fn drop(&mut self) {
        unsafe {
            if self.array != 0 {
                rl::rlUnloadVertexArray(self.array);
            }
            rl::rlUnloadVertexBuffer(self.buffer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_geometry() {
        let mut geo = Geo::new();
        geo.box3([0.; 3], [2.; 3], 0xff00ff);
        geo.ell([0.; 3], [1.; 3], 8, 4, 0xff00ff);
        geo.tube([0., -1., 0.], [0., 1., 0.], 1., 1., 8, 0xff00ff);
        assert_eq!(geo.count(), 12 + 48 + 32);
        for point in geo.vertices {
            let center = Vec3::from_slice(&point);
            let normal = Vec3::from_slice(&point[3..]);
            assert!(center.dot(normal) > 0.);
        }
    }
}
