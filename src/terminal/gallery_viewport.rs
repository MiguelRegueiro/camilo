const ZOOM_STEP: f64 = 1.2;
const MAX_ZOOM_STEPS: u8 = 12;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GalleryCrop {
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) width: u32,
    pub(super) height: u32,
}

pub(crate) struct GalleryViewport {
    zoom_steps: u8,
    center: (f64, f64),
    drag_position: Option<(f64, f64)>,
}

impl Default for GalleryViewport {
    fn default() -> Self {
        Self {
            zoom_steps: 0,
            center: (0.5, 0.5),
            drag_position: None,
        }
    }
}

impl GalleryViewport {
    fn visible_fraction(&self) -> f64 {
        ZOOM_STEP.powi(-i32::from(self.zoom_steps))
    }

    pub(super) fn zoom(&mut self, inwards: bool, pointer: (f64, f64)) {
        let before = self.visible_fraction();
        self.zoom_steps = if inwards {
            (self.zoom_steps + 1).min(MAX_ZOOM_STEPS)
        } else {
            self.zoom_steps.saturating_sub(1)
        };
        let shift = before - self.visible_fraction();
        self.center.0 += (pointer.0 - 0.5) * shift;
        self.center.1 += (pointer.1 - 0.5) * shift;
        self.clamp_center();
        self.end_drag();
    }

    pub(super) fn start_drag(&mut self, pointer: (f64, f64)) {
        if self.zoom_steps > 0 {
            self.drag_position = Some(pointer);
        }
    }

    pub(super) fn drag(&mut self, pointer: (f64, f64)) {
        if let Some(previous) = self.drag_position {
            let fraction = self.visible_fraction();
            self.center.0 -= (pointer.0 - previous.0) * fraction;
            self.center.1 -= (pointer.1 - previous.1) * fraction;
            self.clamp_center();
            self.drag_position = Some(pointer);
        }
    }

    pub(super) fn end_drag(&mut self) {
        self.drag_position = None;
    }

    fn clamp_center(&mut self) {
        let half = self.visible_fraction() / 2.0;
        self.center.0 = self.center.0.clamp(half, 1.0 - half);
        self.center.1 = self.center.1.clamp(half, 1.0 - half);
    }

    pub(crate) fn crop(&self, width: u32, height: u32) -> GalleryCrop {
        let fraction = self.visible_fraction();
        let crop_width = (f64::from(width) * fraction).round().max(1.0) as u32;
        let crop_height = (f64::from(height) * fraction).round().max(1.0) as u32;
        let x = (self.center.0 * f64::from(width) - f64::from(crop_width) / 2.0).round() as u32;
        let y = (self.center.1 * f64::from(height) - f64::from(crop_height) / 2.0).round() as u32;
        GalleryCrop {
            x: x.min(width - crop_width),
            y: y.min(height - crop_height),
            width: crop_width,
            height: crop_height,
        }
    }
}

pub(crate) fn gallery_texture_size(width: u32, height: u32) -> (u32, u32) {
    let (width, height) = (f64::from(width), f64::from(height));
    let scale = 2.0_f64
        .min(4096.0 / width.max(height))
        .min((8_294_400.0 / (width * height)).sqrt());
    (
        (width * scale).floor().max(1.0) as u32,
        (height * scale).floor().max(1.0) as u32,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_the_pixel_under_the_pointer_and_returns_to_fit() {
        let mut viewport = GalleryViewport::default();
        let pointer = (0.25, 0.75);
        let fitted = viewport.crop(2400, 1200);
        viewport.zoom(true, pointer);
        let crop = viewport.crop(2400, 1200);
        assert_eq!((crop.width, crop.height), (2000, 1000));
        assert_eq!(f64::from(crop.x) + f64::from(crop.width) * pointer.0, 600.0);
        assert_eq!(
            f64::from(crop.y) + f64::from(crop.height) * pointer.1,
            900.0
        );
        viewport.zoom(false, pointer);
        assert_eq!(viewport.crop(2400, 1200), fitted);
    }

    #[test]
    fn dragging_stops_at_the_edges_and_ends_on_release() {
        let mut viewport = GalleryViewport::default();
        viewport.zoom(true, (0.5, 0.5));
        viewport.start_drag((0.5, 0.5));
        viewport.drag((1.0, 0.0));
        let edge = viewport.crop(2400, 1200);
        assert_eq!(edge.x, 0);
        assert_eq!(edge.y + edge.height, 1200);

        viewport.drag((0.99, 0.01));
        let moved = viewport.crop(2400, 1200);
        assert!(moved.x > edge.x && moved.y < edge.y);
        viewport.end_drag();
        viewport.drag((0.0, 1.0));
        assert_eq!(viewport.crop(2400, 1200), moved);
    }
}
