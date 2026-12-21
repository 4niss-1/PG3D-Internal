use image::{Rgba, RgbaImage};

const PREVIEW_WIDTH: u32 = 208;
const PREVIEW_HEIGHT: u32 = 168;
const CAMERA_DISTANCE: f32 = 58.0;
const FOCAL_LENGTH: f32 = 258.0;

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

#[derive(Clone, Copy)]
struct UvRect {
    u0: f32,
    v0: f32,
    u1: f32,
    v1: f32,
}

#[derive(Clone, Copy)]
struct BoxFaces {
    top: UvRect,
    bottom: UvRect,
    right: UvRect,
    front: UvRect,
    back: UvRect,
    left: UvRect,
}

#[derive(Clone, Copy)]
struct Vertex {
    position: Vec3,
    uv: [f32; 2],
    shade: f32,
}

#[derive(Clone, Copy)]
struct ProjectedVertex {
    x: f32,
    y: f32,
    inv_z: f32,
    u_over_z: f32,
    v_over_z: f32,
    shade: f32,
}

fn rect(u: u32, v: u32, width: u32, height: u32) -> UvRect {
    UvRect {
        u0: u as f32 / 64.0,
        v0: v as f32 / 32.0,
        u1: (u + width) as f32 / 64.0,
        v1: (v + height) as f32 / 32.0,
    }
}

fn flip_u(face: UvRect) -> UvRect {
    UvRect {
        u0: face.u1,
        v0: face.v0,
        u1: face.u0,
        v1: face.v1,
    }
}

fn box_uv(u: u32, v: u32, width: u32, height: u32, depth: u32) -> BoxFaces {
    BoxFaces {
        top: rect(u + depth, v, width, depth),
        bottom: rect(u + depth + width, v, width, depth),
        right: rect(u, v + depth, depth, height),
        front: rect(u + depth, v + depth, width, height),
        left: rect(u + depth + width, v + depth, depth, height),
        back: rect(u + depth + width + depth, v + depth, width, height),
    }
}

fn mirror_faces(faces: BoxFaces) -> BoxFaces {
    BoxFaces {
        top: flip_u(faces.top),
        bottom: flip_u(faces.bottom),
        right: flip_u(faces.left),
        left: flip_u(faces.right),
        front: flip_u(faces.front),
        back: flip_u(faces.back),
    }
}

fn add_quad(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    points: [Vec3; 4],
    uv: UvRect,
    shade: f32,
) {
    let base = vertices.len() as u32;
    let coordinates = [
        [uv.u0, uv.v1],
        [uv.u1, uv.v1],
        [uv.u1, uv.v0],
        [uv.u0, uv.v0],
    ];
    for index in 0..4 {
        vertices.push(Vertex {
            position: points[index],
            uv: coordinates[index],
            shade,
        });
    }
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn add_box(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
    min: Vec3,
    max: Vec3,
    faces: BoxFaces,
) {
    let x0 = min.x;
    let y0 = min.y;
    let z0 = min.z;
    let x1 = max.x;
    let y1 = max.y;
    let z1 = max.z;

    add_quad(
        vertices,
        indices,
        [
            Vec3 {
                x: x0,
                y: y1,
                z: z1,
            },
            Vec3 {
                x: x1,
                y: y1,
                z: z1,
            },
            Vec3 {
                x: x1,
                y: y1,
                z: z0,
            },
            Vec3 {
                x: x0,
                y: y1,
                z: z0,
            },
        ],
        faces.top,
        1.0,
    );
    add_quad(
        vertices,
        indices,
        [
            Vec3 {
                x: x0,
                y: y0,
                z: z0,
            },
            Vec3 {
                x: x1,
                y: y0,
                z: z0,
            },
            Vec3 {
                x: x1,
                y: y0,
                z: z1,
            },
            Vec3 {
                x: x0,
                y: y0,
                z: z1,
            },
        ],
        faces.bottom,
        0.50,
    );
    add_quad(
        vertices,
        indices,
        [
            Vec3 {
                x: x0,
                y: y0,
                z: z1,
            },
            Vec3 {
                x: x1,
                y: y0,
                z: z1,
            },
            Vec3 {
                x: x1,
                y: y1,
                z: z1,
            },
            Vec3 {
                x: x0,
                y: y1,
                z: z1,
            },
        ],
        faces.front,
        0.85,
    );
    add_quad(
        vertices,
        indices,
        [
            Vec3 {
                x: x1,
                y: y0,
                z: z0,
            },
            Vec3 {
                x: x0,
                y: y0,
                z: z0,
            },
            Vec3 {
                x: x0,
                y: y1,
                z: z0,
            },
            Vec3 {
                x: x1,
                y: y1,
                z: z0,
            },
        ],
        faces.back,
        0.60,
    );
    add_quad(
        vertices,
        indices,
        [
            Vec3 {
                x: x0,
                y: y0,
                z: z0,
            },
            Vec3 {
                x: x0,
                y: y0,
                z: z1,
            },
            Vec3 {
                x: x0,
                y: y1,
                z: z1,
            },
            Vec3 {
                x: x0,
                y: y1,
                z: z0,
            },
        ],
        faces.right,
        0.70,
    );
    add_quad(
        vertices,
        indices,
        [
            Vec3 {
                x: x1,
                y: y0,
                z: z1,
            },
            Vec3 {
                x: x1,
                y: y0,
                z: z0,
            },
            Vec3 {
                x: x1,
                y: y1,
                z: z0,
            },
            Vec3 {
                x: x1,
                y: y1,
                z: z1,
            },
        ],
        faces.left,
        0.70,
    );
}

fn build_humanoid() -> (Vec<Vertex>, Vec<u32>) {
    let mut vertices = Vec::with_capacity(144);
    let mut indices = Vec::with_capacity(216);

    let head = box_uv(0, 0, 8, 8, 8);
    let body = box_uv(16, 16, 8, 12, 4);
    let mut right_arm = box_uv(40, 16, 4, 12, 4);
    let mut left_arm = mirror_faces(right_arm);
    let right_leg = box_uv(0, 16, 4, 12, 4);
    let left_leg = mirror_faces(right_leg);

    // The game displays the arm top face mirrored. Match the upstream viewer.
    right_arm.top = flip_u(right_arm.top);
    left_arm.top = flip_u(left_arm.top);

    // Feet at y=0; the torso is centered around y=18.
    add_box(
        &mut vertices,
        &mut indices,
        Vec3 {
            x: -4.0,
            y: 24.0,
            z: -4.0,
        },
        Vec3 {
            x: 4.0,
            y: 32.0,
            z: 4.0,
        },
        head,
    );
    add_box(
        &mut vertices,
        &mut indices,
        Vec3 {
            x: -4.0,
            y: 12.0,
            z: -2.0,
        },
        Vec3 {
            x: 4.0,
            y: 24.0,
            z: 2.0,
        },
        body,
    );
    add_box(
        &mut vertices,
        &mut indices,
        Vec3 {
            x: -8.0,
            y: 12.0,
            z: -2.0,
        },
        Vec3 {
            x: -4.0,
            y: 24.0,
            z: 2.0,
        },
        right_arm,
    );
    add_box(
        &mut vertices,
        &mut indices,
        Vec3 {
            x: 4.0,
            y: 12.0,
            z: -2.0,
        },
        Vec3 {
            x: 8.0,
            y: 24.0,
            z: 2.0,
        },
        left_arm,
    );
    add_box(
        &mut vertices,
        &mut indices,
        Vec3 {
            x: -4.0,
            y: 0.0,
            z: -2.0,
        },
        Vec3 {
            x: 0.0,
            y: 12.0,
            z: 2.0,
        },
        right_leg,
    );
    add_box(
        &mut vertices,
        &mut indices,
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: -2.0,
        },
        Vec3 {
            x: 4.0,
            y: 12.0,
            z: 2.0,
        },
        left_leg,
    );

    (vertices, indices)
}

fn project(vertex: Vertex, yaw: f32, pitch: f32, zoom: f32) -> Option<ProjectedVertex> {
    let x = vertex.position.x;
    let y = vertex.position.y - 16.0;
    let z = vertex.position.z;

    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    let yaw_x = x * cos_yaw + z * sin_yaw;
    let yaw_z = -x * sin_yaw + z * cos_yaw;

    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    let pitch_y = y * cos_pitch - yaw_z * sin_pitch;
    let pitch_z = y * sin_pitch + yaw_z * cos_pitch;

    let camera_z = CAMERA_DISTANCE - pitch_z;
    if camera_z <= 1.0 {
        return None;
    }

    let focal = FOCAL_LENGTH * zoom.clamp(0.72, 1.65);
    let center_x = PREVIEW_WIDTH as f32 * 0.5;
    let center_y = PREVIEW_HEIGHT as f32 * 0.53;

    Some(ProjectedVertex {
        x: center_x + yaw_x * focal / camera_z,
        y: center_y - pitch_y * focal / camera_z,
        inv_z: 1.0 / camera_z,
        u_over_z: vertex.uv[0] / camera_z,
        v_over_z: vertex.uv[1] / camera_z,
        shade: vertex.shade,
    })
}

fn edge(a: &ProjectedVertex, b: &ProjectedVertex, x: f32, y: f32) -> f32 {
    (x - a.x) * (b.y - a.y) - (y - a.y) * (b.x - a.x)
}

fn raster_triangle(
    output: &mut RgbaImage,
    depth_buffer: &mut [f32],
    texture: &RgbaImage,
    a: ProjectedVertex,
    b: ProjectedVertex,
    c: ProjectedVertex,
) {
    let area = edge(&a, &b, c.x, c.y);
    if area.abs() < 0.0001 {
        return;
    }

    let raw_min_x = a.x.min(b.x).min(c.x).floor();
    let raw_max_x = a.x.max(b.x).max(c.x).ceil();
    let raw_min_y = a.y.min(b.y).min(c.y).floor();
    let raw_max_y = a.y.max(b.y).max(c.y).ceil();

    if raw_max_x < 0.0
        || raw_max_y < 0.0
        || raw_min_x >= output.width() as f32
        || raw_min_y >= output.height() as f32
    {
        return;
    }

    let min_x = raw_min_x.max(0.0) as u32;
    let max_x = raw_max_x.min((output.width() - 1) as f32) as u32;
    let min_y = raw_min_y.max(0.0) as u32;
    let max_y = raw_max_y.min((output.height() - 1) as f32) as u32;
    if min_x > max_x || min_y > max_y {
        return;
    }

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let wa = edge(&b, &c, px, py) / area;
            let wb = edge(&c, &a, px, py) / area;
            let wc = edge(&a, &b, px, py) / area;

            if wa < -0.0001 || wb < -0.0001 || wc < -0.0001 {
                continue;
            }

            let inv_z = wa * a.inv_z + wb * b.inv_z + wc * c.inv_z;
            if inv_z <= 0.0 {
                continue;
            }
            let z = 1.0 / inv_z;
            let buffer_index = (y * output.width() + x) as usize;
            if z >= depth_buffer[buffer_index] {
                continue;
            }

            let u = (wa * a.u_over_z + wb * b.u_over_z + wc * c.u_over_z) / inv_z;
            let v = (wa * a.v_over_z + wb * b.v_over_z + wc * c.v_over_z) / inv_z;
            let texture_x = ((u.clamp(0.0, 0.999_999) * texture.width() as f32).floor() as u32)
                .min(texture.width() - 1);
            let texture_y = ((v.clamp(0.0, 0.999_999) * texture.height() as f32).floor() as u32)
                .min(texture.height() - 1);
            let texel = texture.get_pixel(texture_x, texture_y);
            if texel.0[3] < 8 {
                continue;
            }

            let shade = (wa * a.shade + wb * b.shade + wc * c.shade).clamp(0.0, 1.0);
            let alpha = texel.0[3] as f32 / 255.0;
            let background = output.get_pixel(x, y).0;
            let mut color = [0u8; 4];
            for channel in 0..3 {
                let foreground = texel.0[channel] as f32 * shade;
                color[channel] = (foreground * alpha + background[channel] as f32 * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
            color[3] = 255;
            *output.get_pixel_mut(x, y) = Rgba(color);
            depth_buffer[buffer_index] = z;
        }
    }
}

/// Render a classic 64x32 PG3D skin atlas onto a rotatable block humanoid.
pub fn render(texture: &RgbaImage, yaw: f32, pitch: f32, zoom: f32) -> RgbaImage {
    let mut output = RgbaImage::from_pixel(PREVIEW_WIDTH, PREVIEW_HEIGHT, Rgba([17, 19, 25, 255]));
    if texture.width() != 64 || texture.height() != 32 {
        return output;
    }

    // Subtle center glow keeps transparent texture pixels readable.
    for y in 0..output.height() {
        for x in 0..output.width() {
            let dx = (x as f32 / output.width() as f32) - 0.5;
            let dy = (y as f32 / output.height() as f32) - 0.5;
            let glow = (1.0 - (dx * dx + dy * dy) * 1.8).clamp(0.0, 1.0);
            let lift = (glow * 5.0) as u8;
            *output.get_pixel_mut(x, y) = Rgba([17 + lift, 19 + lift, 25 + lift, 255]);
        }
    }

    let (vertices, indices) = build_humanoid();
    let projected: Vec<Option<ProjectedVertex>> = vertices
        .iter()
        .copied()
        .map(|vertex| project(vertex, yaw, pitch, zoom))
        .collect();
    let mut depth_buffer = vec![f32::INFINITY; (PREVIEW_WIDTH * PREVIEW_HEIGHT) as usize];

    for triangle in indices.as_chunks::<3>().0 {
        let Some(a) = projected[triangle[0] as usize] else {
            continue;
        };
        let Some(b) = projected[triangle[1] as usize] else {
            continue;
        };
        let Some(c) = projected[triangle[2] as usize] else {
            continue;
        };
        raster_triangle(&mut output, &mut depth_buffer, texture, a, b, c);
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_texture() -> RgbaImage {
        let mut image = RgbaImage::new(64, 32);
        for y in 0..32 {
            for x in 0..64 {
                let color = if x < 32 {
                    [235, (x * 5) as u8, (y * 7) as u8, 255]
                } else {
                    [30, (x * 2) as u8, 220, 255]
                };
                image.put_pixel(x, y, Rgba(color));
            }
        }
        image
    }

    #[test]
    fn preview_contains_rendered_skin_pixels() {
        let texture = test_texture();
        let rendered = render(&texture, 0.0, 0.12, 1.0);
        let changed = rendered
            .pixels()
            .filter(|pixel| pixel.0 != [17, 19, 25, 255])
            .count();
        assert!(
            changed > 1_000,
            "expected a visible humanoid, got {changed} lit pixels"
        );
    }

    #[test]
    fn yaw_changes_the_preview() {
        let texture = test_texture();
        let front = render(&texture, 0.0, 0.12, 1.0);
        let rotated = render(&texture, 0.8, 0.12, 1.0);
        assert_ne!(front.as_raw(), rotated.as_raw());
    }

    #[test]
    fn zoom_is_clamped_and_changes_scale() {
        let texture = test_texture();
        let normal = render(&texture, 0.0, 0.12, 1.0);
        let enlarged = render(&texture, 0.0, 0.12, 1.5);
        assert_ne!(normal.as_raw(), enlarged.as_raw());
    }
}
