//! Geometry of the ring: which slice the pointer points at.

/// Pointer distance from the center, in points, below which nothing is
/// selected: the radius of the ring's hub (`RING.inner - 6` in ui/ring.js),
/// so a slice is chosen once the pointer reaches it. Releasing inside keeps
/// the ring open instead of running a slice.
pub const DEAD_ZONE: f64 = 48.0;

/// Slice under the direction from the ring's center to the pointer, or
/// `None` inside the dead zone. Slice 0 is centered at the top and the rest
/// follow clockwise; screen y grows downwards. The pointer may be outside
/// the ring: only the direction counts, so a quick flick is enough.
pub fn slice_at(dx: f64, dy: f64, count: usize) -> Option<usize> {
    if count == 0 || dx.hypot(dy) < DEAD_ZONE {
        return None;
    }
    let turn = std::f64::consts::TAU;
    // Angle clockwise from straight up, in [0, 1) turns.
    let angle = (dx.atan2(-dy) / turn).rem_euclid(1.0);
    let slice = 1.0 / count as f64;
    Some(((angle + slice / 2.0) / slice) as usize % count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_zone_selects_nothing() {
        assert_eq!(slice_at(0.0, 0.0, 8), None);
        assert_eq!(slice_at(10.0, -10.0, 8), None);
        assert_eq!(slice_at(50.0, 0.0, 0), None);
    }

    #[test]
    fn eight_slices_clockwise_from_top() {
        let r = 100.0;
        let d = r / 2f64.sqrt();
        assert_eq!(slice_at(0.0, -r, 8), Some(0));
        assert_eq!(slice_at(d, -d, 8), Some(1));
        assert_eq!(slice_at(r, 0.0, 8), Some(2));
        assert_eq!(slice_at(d, d, 8), Some(3));
        assert_eq!(slice_at(0.0, r, 8), Some(4));
        assert_eq!(slice_at(-d, d, 8), Some(5));
        assert_eq!(slice_at(-r, 0.0, 8), Some(6));
        assert_eq!(slice_at(-d, -d, 8), Some(7));
    }

    #[test]
    fn top_slice_wraps_around() {
        // Slightly left of straight up is still the top slice.
        assert_eq!(slice_at(-5.0, -100.0, 8), Some(0));
        assert_eq!(slice_at(-5.0, -100.0, 4), Some(0));
    }

    #[test]
    fn two_slices_split_top_and_bottom() {
        assert_eq!(slice_at(60.0, -30.0, 2), Some(0));
        assert_eq!(slice_at(60.0, 30.0, 2), Some(1));
    }
}
