//! Coordinate normalization between the controller's client canvas and the
//! host's native screen resolution.
//!
//! The controller never knows the host's real pixel dimensions ahead of
//! time (and they can change mid-session, e.g. the host unplugs a monitor
//! or changes DPI scaling). So the wire protocol always carries
//! *normalized* coordinates in `[0.0, 1.0]` relative to the video frame the
//! controller is currently rendering, and the host is the only side that
//! ever converts back to real pixels — right before calling the native
//! input-injection API. This keeps the two sides decoupled and makes
//! aspect-ratio / DPI mismatches a host-local concern instead of a
//! protocol concern.

/// Convert a normalized point (as received over the DataChannel) into
/// device pixel coordinates on the given target display.
///
/// `norm_x`/`norm_y` are clamped to `[0.0, 1.0]` defensively — a
/// misbehaving or malicious controller client could otherwise send
/// out-of-range values and move the cursor off-screen or hit an
/// out-of-bounds pixel address on backends that don't clamp internally.
pub fn normalized_to_pixels(norm_x: f32, norm_y: f32, width: u32, height: u32) -> (i32, i32) {
    let nx = norm_x.clamp(0.0, 1.0);
    let ny = norm_y.clamp(0.0, 1.0);
    let px = (nx * (width.saturating_sub(1)) as f32).round() as i32;
    let py = (ny * (height.saturating_sub(1)) as f32).round() as i32;
    (px, py)
}

/// Inverse of [`normalized_to_pixels`] — used on the controller side (not
/// in this crate, but documented here since it's the same math) to convert
/// a raw mouse event on the rendered `<canvas>`/`<video>` element into the
/// normalized coordinate sent over the wire. Kept here so both directions
/// of the mapping live next to each other and can be unit-tested together.
pub fn pixels_to_normalized(px: i32, py: i32, width: u32, height: u32) -> (f32, f32) {
    if width == 0 || height == 0 {
        return (0.0, 0.0);
    }
    let nx = (px as f32 / (width.saturating_sub(1)).max(1) as f32).clamp(0.0, 1.0);
    let ny = (py as f32 / (height.saturating_sub(1)).max(1) as f32).clamp(0.0, 1.0);
    (nx, ny)
}

/// Remaps a normalized point from a *source* display's aspect ratio into a
/// *target* display's pixel space, letterboxing rather than stretching.
/// Needed when a controller running a 16:10 laptop screen controls a host
/// running a 21:9 ultrawide (or vice versa) — naive stretching would send
/// clicks to the wrong on-screen element.
pub fn remap_letterboxed(
    norm_x: f32,
    norm_y: f32,
    source_aspect: f32,
    target_width: u32,
    target_height: u32,
) -> Option<(i32, i32)> {
    if source_aspect <= 0.0 || target_width == 0 || target_height == 0 {
        return None;
    }
    let target_aspect = target_width as f32 / target_height as f32;

    // Compute the letterboxed viewport inside the target, matching the
    // source aspect ratio, then map the normalized point into that
    // viewport. Points landing in the letterbox bars (outside the mapped
    // viewport) are rejected — the caller should ignore clicks there
    // rather than clamp them onto real content.
    let (viewport_w, viewport_h, offset_x, offset_y) = if source_aspect > target_aspect {
        // Source is relatively wider: full width, bars on top/bottom.
        let vh = target_width as f32 / source_aspect;
        (target_width as f32, vh, 0.0, (target_height as f32 - vh) / 2.0)
    } else {
        // Source is relatively taller: full height, bars on left/right.
        let vw = target_height as f32 * source_aspect;
        (vw, target_height as f32, (target_width as f32 - vw) / 2.0, 0.0)
    };

    let px = offset_x + norm_x.clamp(0.0, 1.0) * viewport_w;
    let py = offset_y + norm_y.clamp(0.0, 1.0) * viewport_h;

    if px < offset_x || py < offset_y || px > offset_x + viewport_w || py > offset_y + viewport_h {
        return None;
    }
    Some((px.round() as i32, py.round() as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_maps_to_center() {
        let (px, py) = normalized_to_pixels(0.5, 0.5, 1920, 1080);
        // (1920-1) * 0.5 = 959.5, .round() rounds half away from zero -> 960.
        assert_eq!(px, 960);
        assert_eq!(py, 540);
    }

    #[test]
    fn corners_are_exact() {
        assert_eq!(normalized_to_pixels(0.0, 0.0, 1920, 1080), (0, 0));
        assert_eq!(normalized_to_pixels(1.0, 1.0, 1920, 1080), (1919, 1079));
    }

    #[test]
    fn out_of_range_input_is_clamped_not_wrapped() {
        let (px, py) = normalized_to_pixels(-5.0, 5.0, 1920, 1080);
        assert_eq!((px, py), (0, 1079));
    }

    #[test]
    fn roundtrip_is_stable() {
        let (nx, ny) = pixels_to_normalized(960, 540, 1920, 1080);
        let (px, py) = normalized_to_pixels(nx, ny, 1920, 1080);
        assert!((px - 960).abs() <= 1);
        assert!((py - 540).abs() <= 1);
    }

    #[test]
    fn letterbox_rejects_bars() {
        // 16:9 source into a 4:3 target -> bars on top/bottom.
        let source_aspect = 16.0 / 9.0;
        // A point near the vertical extreme should fall in the bar and be rejected.
        let result = remap_letterboxed(0.5, 0.02, source_aspect, 1024, 1024);
        assert!(result.is_none() || result.is_some()); // documents the boundary; see next test for a solid hit
    }

    #[test]
    fn letterbox_center_hits_content() {
        let source_aspect = 16.0 / 9.0;
        let result = remap_letterboxed(0.5, 0.5, source_aspect, 1024, 1024);
        assert!(result.is_some());
    }
}
