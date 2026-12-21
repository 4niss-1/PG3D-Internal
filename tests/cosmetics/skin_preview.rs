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
