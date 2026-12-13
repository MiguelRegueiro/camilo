use crossterm::terminal;

const SIDEBAR_COLS: u16 = 16;
const MIN_PREVIEW_COLS: u16 = 20;
const MIN_SIDEBAR_COLS: u16 = 12;
const SIDEBAR_CONTROL_COLS: u16 = 8;
const MODE_PILL_Y: u16 = 1;
const MODE_PILL_ROWS: u16 = 5;
const SELF_TIMER_Y: u16 = 6;
const SELF_TIMER_ROWS: u16 = 3;
const SHUTTER_SLOT_ROWS: u16 = 5;
const CONTROL_GAP_ROWS: u16 = 1;
const MIN_THUMBNAIL_ROWS: u16 = 2;
const GALLERY_DIALOG_CONTENT_COLS: u16 = 30;
pub(super) const GALLERY_DIALOG_CONTENT_ROWS: u16 = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Rect {
    pub(crate) x: u16,
    pub(crate) y: u16,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
}

impl Rect {
    pub(super) fn contains(self, x: u16, y: u16) -> bool {
        x >= self.x
            && x < self.x.saturating_add(self.cols)
            && y >= self.y
            && y < self.y.saturating_add(self.rows)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ImageArea {
    pub(crate) x: u16,
    pub(crate) y: u16,
    pub(crate) cols: u16,
    pub(crate) rows: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct UiLayout {
    pub(crate) preview_area: ImageArea,
    pub(crate) sidebar: Rect,
    pub(crate) capture_button: Option<Rect>,
    pub(crate) shutter_area: Option<ImageArea>,
    pub(crate) mode_toggle: Option<Rect>,
    pub(crate) mode_pill_area: Option<ImageArea>,
    pub(crate) self_timer_toggle: Option<Rect>,
    pub(crate) self_timer_area: Option<ImageArea>,
    pub(crate) countdown_area: Option<ImageArea>,
    pub(crate) recording_timer_area: Option<ImageArea>,
    pub(crate) no_mic_area: Option<ImageArea>,
    pub(crate) thumbnail_area: Option<ImageArea>,
    pub(crate) thumbnail_button: Option<Rect>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GalleryLayout {
    pub(crate) image_area: ImageArea,
    pub(crate) previous_button: Option<Rect>,
    pub(crate) previous_area: Option<ImageArea>,
    pub(crate) next_button: Option<Rect>,
    pub(crate) next_area: Option<ImageArea>,
    pub(crate) close_button: Option<Rect>,
    pub(crate) close_area: Option<ImageArea>,
    pub(crate) delete_button: Option<Rect>,
    pub(crate) delete_dialog_area: ImageArea,
    pub(crate) counter_area: Option<ImageArea>,
    pub(crate) date_area: Option<ImageArea>,
}

pub(crate) fn ui_layout(source_width: u32, source_height: u32) -> UiLayout {
    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    let (pixel_width, pixel_height) = terminal_pixel_size(cols, rows);
    let cell_width = f64::from(pixel_width) / f64::from(cols.max(1));
    let cell_height = f64::from(pixel_height) / f64::from(rows.max(1));
    let sidebar_cols = if cols >= MIN_PREVIEW_COLS + MIN_SIDEBAR_COLS {
        SIDEBAR_COLS.min(cols.saturating_sub(MIN_PREVIEW_COLS))
    } else {
        0
    };
    let preview_cols = cols.saturating_sub(sidebar_cols).max(1);
    let sidebar = Rect {
        x: preview_cols,
        y: 0,
        cols: sidebar_cols,
        rows,
    };
    let preview_bounds = Rect {
        x: 0,
        y: 0,
        cols: preview_cols,
        rows,
    };

    let (mode_toggle, mode_pill_area) = mode_pill_area(sidebar);
    let (self_timer_toggle, self_timer_area) = self_timer_area(sidebar);
    let countdown_area = countdown_area(preview_bounds, cell_width, cell_height);
    let recording_timer_area = recording_timer_area(preview_bounds);
    let no_mic_area = no_mic_area(preview_bounds);
    let shutter_slot = shutter_slot(sidebar, rows, self_timer_area);
    let shutter_area = shutter_slot.and_then(|slot| shutter_area(slot, cell_width, cell_height));
    let capture_button = shutter_area.map(capture_hitbox);
    let thumbnail_area = thumbnail_area(sidebar, rows, cell_width, cell_height, shutter_area);
    let thumbnail_button = thumbnail_area.map(image_hitbox);

    UiLayout {
        preview_area: fit_image_area(
            source_width,
            source_height,
            preview_bounds,
            cell_width,
            cell_height,
        ),
        sidebar,
        capture_button,
        shutter_area,
        mode_toggle,
        mode_pill_area,
        self_timer_toggle,
        self_timer_area,
        countdown_area,
        recording_timer_area,
        no_mic_area,
        thumbnail_area,
        thumbnail_button,
    }
}

pub(crate) fn gallery_layout() -> GalleryLayout {
    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    gallery_layout_for_size(cols, rows)
}

pub(super) fn gallery_delete_dialog_buttons(area: ImageArea) -> (Rect, Rect) {
    let cols = area.cols.min(GALLERY_DIALOG_CONTENT_COLS);
    let rows = area.rows.min(GALLERY_DIALOG_CONTENT_ROWS);
    let x = area.x + (area.cols - cols) / 2;
    let y = area.y + (area.rows - rows) / 2;
    let mid = cols / 2;
    let top = rows.div_ceil(2);
    let delete = Rect {
        x: x + 1,
        y: y + top,
        cols: mid.saturating_sub(2),
        rows: rows.saturating_sub(top + 1),
    };
    let cancel = Rect {
        x: x + mid + 1,
        cols: (cols - mid).saturating_sub(2),
        ..delete
    };
    (delete, cancel)
}

fn gallery_layout_for_size(cols: u16, rows: u16) -> GalleryLayout {
    let image_area = ImageArea {
        x: 0,
        y: 0,
        cols: cols.max(1),
        rows: rows.max(1),
    };

    let side_inset = (cols / 60).clamp(1, 3);
    let navigation_rows = 3.min(rows);
    let navigation_cols = 6.min(cols / 3);
    let show_navigation = cols >= 18 && rows >= 6;
    let previous_button = show_navigation.then_some(Rect {
        x: side_inset,
        y: rows.saturating_sub(navigation_rows) / 2,
        cols: navigation_cols,
        rows: navigation_rows,
    });
    let next_button = show_navigation.then_some(Rect {
        x: cols.saturating_sub(navigation_cols + side_inset),
        y: rows.saturating_sub(navigation_rows) / 2,
        cols: navigation_cols,
        rows: navigation_rows,
    });

    let close_cols = 6.min(cols);
    let close_rows = 3.min(rows);
    let close_button = (cols >= 9 && rows >= 4).then_some(Rect {
        x: cols.saturating_sub(close_cols + side_inset),
        y: 1,
        cols: close_cols,
        rows: close_rows,
    });
    let delete_button = (cols >= 18 && rows >= 6).then_some(Rect {
        x: side_inset,
        y: 1,
        cols: close_cols,
        rows: close_rows,
    });
    let dialog_cols = image_area.cols.min(GALLERY_DIALOG_CONTENT_COLS + 4);
    let dialog_rows = image_area.rows.min(GALLERY_DIALOG_CONTENT_ROWS + 2);
    let delete_dialog_area = ImageArea {
        x: (image_area.cols - dialog_cols) / 2,
        y: (image_area.rows - dialog_rows) / 2,
        cols: dialog_cols,
        rows: dialog_rows,
    };

    let counter_cols = 12.min(cols.saturating_sub(2));
    let counter_area = (cols >= 12 && rows >= 4).then_some(ImageArea {
        x: cols.saturating_sub(counter_cols) / 2,
        y: rows.saturating_sub(3),
        cols: counter_cols,
        rows: 2,
    });

    let date_cols = 16;
    let date_x = cols.saturating_sub(date_cols) / 2;
    let date_fits = date_x >= navigation_cols + side_inset
        && cols - date_x >= date_cols + close_cols + side_inset;
    let date_area = (date_fits && rows >= 6).then_some(ImageArea {
        x: date_x,
        y: 1,
        cols: date_cols,
        rows: 2,
    });

    GalleryLayout {
        image_area,
        previous_button,
        previous_area: previous_button.map(rect_image_area),
        next_button,
        next_area: next_button.map(rect_image_area),
        close_button,
        close_area: close_button.map(rect_image_area),
        delete_button,
        delete_dialog_area,
        counter_area,
        date_area,
    }
}

pub(crate) fn image_area_pixel_size(area: ImageArea) -> (u32, u32) {
    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    let (pixel_width, pixel_height) = terminal_pixel_size(cols, rows);
    let cell_width = f64::from(pixel_width) / f64::from(cols.max(1));
    let cell_height = f64::from(pixel_height) / f64::from(rows.max(1));
    (
        ((f64::from(area.cols.max(1)) * cell_width).round() as u32).max(1),
        ((f64::from(area.rows.max(1)) * cell_height).round() as u32).max(1),
    )
}

fn fit_image_area(
    source_width: u32,
    source_height: u32,
    bounds: Rect,
    cell_width: f64,
    cell_height: f64,
) -> ImageArea {
    let cols = bounds.cols.max(1);
    let rows = bounds.rows.max(1);
    let max_width_px = f64::from(cols) * cell_width;
    let max_height_px = f64::from(rows) * cell_height;
    let source_aspect = f64::from(source_width) / f64::from(source_height.max(1));

    let (display_width_px, display_height_px) = if max_width_px / max_height_px > source_aspect {
        (max_height_px * source_aspect, max_height_px)
    } else {
        (max_width_px, max_width_px / source_aspect)
    };

    let display_cols = ((display_width_px / cell_width).floor() as u16).clamp(1, cols.max(1));
    let display_rows = ((display_height_px / cell_height).floor() as u16).clamp(1, rows.max(1));

    ImageArea {
        x: bounds.x + cols.saturating_sub(display_cols) / 2,
        y: bounds.y + rows.saturating_sub(display_rows) / 2,
        cols: display_cols,
        rows: display_rows,
    }
}

fn mode_pill_area(sidebar: Rect) -> (Option<Rect>, Option<ImageArea>) {
    if sidebar.cols < 6 || sidebar.rows < 10 {
        return (None, None);
    }

    let cols = SIDEBAR_CONTROL_COLS.min(sidebar.cols);
    let rect = Rect {
        x: sidebar.x + sidebar.cols.saturating_sub(cols) / 2,
        y: sidebar.y + MODE_PILL_Y,
        cols,
        rows: MODE_PILL_ROWS,
    };
    let area = ImageArea {
        x: rect.x,
        y: rect.y,
        cols: rect.cols,
        rows: rect.rows,
    };

    (Some(rect), Some(area))
}

fn self_timer_area(sidebar: Rect) -> (Option<Rect>, Option<ImageArea>) {
    if sidebar.cols < 6 || sidebar.rows < 12 {
        return (None, None);
    }

    let cols = SIDEBAR_CONTROL_COLS.min(sidebar.cols);
    let rect = Rect {
        x: sidebar.x + sidebar.cols.saturating_sub(cols) / 2,
        y: sidebar.y + SELF_TIMER_Y,
        cols,
        rows: SELF_TIMER_ROWS,
    };
    let area = ImageArea {
        x: rect.x,
        y: rect.y,
        cols: rect.cols,
        rows: rect.rows,
    };

    (Some(rect), Some(area))
}

fn shutter_slot(
    sidebar: Rect,
    terminal_rows: u16,
    self_timer_area: Option<ImageArea>,
) -> Option<Rect> {
    if sidebar.cols == 0 || terminal_rows == 0 {
        return None;
    }

    let rows = SHUTTER_SLOT_ROWS.min(terminal_rows.max(1));
    let ideal_y = terminal_rows.saturating_sub(rows) / 2;
    let min_y = self_timer_area
        .map(|area| {
            area.y
                .saturating_add(area.rows)
                .saturating_add(CONTROL_GAP_ROWS)
        })
        .unwrap_or(0);
    let max_y = terminal_rows.saturating_sub(rows);

    Some(Rect {
        x: sidebar.x,
        y: ideal_y.max(min_y).min(max_y),
        cols: sidebar.cols,
        rows,
    })
}

fn countdown_area(preview: Rect, cell_width: f64, cell_height: f64) -> Option<ImageArea> {
    const COUNTDOWN_ASPECT_RATIO: f64 = 4.0 / 3.0;

    if preview.cols < 8 || preview.rows < 6 {
        return None;
    }

    let max_cols = 8.min(preview.cols.saturating_sub(2));
    let max_rows = 5.min(preview.rows.saturating_sub(2));
    let max_width_px = f64::from(max_cols) * cell_width;
    let max_height_px = f64::from(max_rows) * cell_height;
    let (width_px, height_px) = if max_width_px / max_height_px > COUNTDOWN_ASPECT_RATIO {
        (max_height_px * COUNTDOWN_ASPECT_RATIO, max_height_px)
    } else {
        (max_width_px, max_width_px / COUNTDOWN_ASPECT_RATIO)
    };
    let cols = ((width_px / cell_width).round() as u16).clamp(1, max_cols);
    let rows = ((height_px / cell_height).round() as u16).clamp(1, max_rows);
    Some(ImageArea {
        x: preview.x + preview.cols.saturating_sub(cols) / 2,
        y: preview.y + preview.rows.saturating_sub(rows) / 2,
        cols,
        rows,
    })
}

fn recording_timer_area(preview: Rect) -> Option<ImageArea> {
    if preview.cols < 12 || preview.rows < 4 {
        return None;
    }

    let cols = 16.min(preview.cols.saturating_sub(2));
    let rect = Rect {
        x: preview.x + preview.cols.saturating_sub(cols) / 2,
        y: preview.y + 1,
        cols,
        rows: 3,
    };

    Some(ImageArea {
        x: rect.x,
        y: rect.y,
        cols: rect.cols,
        rows: rect.rows,
    })
}

fn no_mic_area(preview: Rect) -> Option<ImageArea> {
    if preview.cols < 10 || preview.rows < 4 {
        return None;
    }

    let cols = 5.min(preview.cols.saturating_sub(2));
    Some(ImageArea {
        x: preview.x + preview.cols.saturating_sub(cols + 1),
        y: preview.y + 1,
        cols,
        rows: 3,
    })
}

fn thumbnail_area(
    sidebar: Rect,
    terminal_rows: u16,
    cell_width: f64,
    cell_height: f64,
    shutter_area: Option<ImageArea>,
) -> Option<ImageArea> {
    if sidebar.cols < 4 || terminal_rows < 4 {
        return None;
    }

    let max_y = shutter_area
        .map(|shutter| {
            shutter
                .y
                .saturating_add(shutter.rows)
                .saturating_add(CONTROL_GAP_ROWS)
        })
        .unwrap_or(1);
    let available_rows = terminal_rows.saturating_sub(max_y.saturating_add(1));
    if available_rows < MIN_THUMBNAIL_ROWS {
        return None;
    }

    let max_cols_by_sidebar = sidebar.cols.saturating_sub(2).max(1);
    let max_cols_by_height =
        ((f64::from(available_rows) * cell_height / cell_width).floor() as u16).max(1);
    let thumb_cols = max_cols_by_sidebar.min(max_cols_by_height);
    let thumb_rows = ((f64::from(thumb_cols) * cell_width / cell_height).round() as u16)
        .clamp(1, available_rows);

    let area = ImageArea {
        x: sidebar.x + sidebar.cols.saturating_sub(thumb_cols) / 2,
        y: terminal_rows.saturating_sub(thumb_rows + 1),
        cols: thumb_cols,
        rows: thumb_rows,
    };

    Some(area)
}

fn shutter_area(button: Rect, cell_width: f64, cell_height: f64) -> Option<ImageArea> {
    if button.cols == 0 || button.rows == 0 {
        return None;
    }

    let max_width_px = f64::from(button.cols) * cell_width;
    let max_height_px = f64::from(button.rows) * cell_height;
    let size_px = max_width_px.min(max_height_px) * 0.82;
    let cols = ((size_px / cell_width).round() as u16).clamp(1, button.cols);
    let rows = ((size_px / cell_height).round() as u16).clamp(1, button.rows);

    Some(ImageArea {
        x: button.x + button.cols.saturating_sub(cols) / 2,
        y: button.y + button.rows.saturating_sub(rows) / 2,
        cols,
        rows,
    })
}

fn capture_hitbox(area: ImageArea) -> Rect {
    image_hitbox(area)
}

fn image_hitbox(area: ImageArea) -> Rect {
    Rect {
        x: area.x,
        y: area.y,
        cols: area.cols,
        rows: area.rows,
    }
}

pub(super) fn rect_image_area(rect: Rect) -> ImageArea {
    ImageArea {
        x: rect.x,
        y: rect.y,
        cols: rect.cols,
        rows: rect.rows,
    }
}

fn terminal_pixel_size(cols: u16, rows: u16) -> (u32, u32) {
    let mut size = std::mem::MaybeUninit::<libc::winsize>::zeroed();
    let ok = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, size.as_mut_ptr()) } == 0;
    if ok {
        let size = unsafe { size.assume_init() };
        if size.ws_xpixel > 0 && size.ws_ypixel > 0 {
            return (u32::from(size.ws_xpixel), u32::from(size.ws_ypixel));
        }
    }

    // Conservative fallback for terminal emulators that do not expose pixel size.
    (u32::from(cols.max(1)) * 8, u32::from(rows.max(1)) * 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gallery_side_controls_have_more_room_in_wide_terminals() {
        for (cols, expected_inset) in [(18, 1), (100, 1), (150, 2), (210, 3), (300, 3)] {
            let layout = gallery_layout_for_size(cols, 40);
            let previous = layout.previous_button.unwrap();
            let next = layout.next_button.unwrap();
            let close = layout.close_button.unwrap();

            assert_eq!(previous.x, expected_inset);
            assert_eq!(cols - next.x - next.cols, expected_inset);
            assert_eq!(cols - close.x - close.cols, expected_inset);
            assert_eq!(layout.previous_area, Some(rect_image_area(previous)));
            assert_eq!(layout.next_area, Some(rect_image_area(next)));
            assert_eq!(layout.close_area, Some(rect_image_area(close)));
        }
    }

    #[test]
    fn gallery_date_mirrors_the_counter_without_overlapping_controls() {
        let layout = gallery_layout_for_size(30, 6);
        let date = layout.date_area.unwrap();
        let counter = layout.counter_area.unwrap();
        let close = layout.close_button.unwrap();
        let previous = layout.previous_button.unwrap();

        assert_eq!(date.x * 2 + date.cols, counter.x * 2 + counter.cols);
        assert_eq!(date.y, 6 - counter.y - counter.rows);
        assert!(date.x + date.cols <= close.x);
        assert!(previous.x + previous.cols <= date.x);
        assert!(gallery_layout_for_size(29, 6).date_area.is_none());
        assert!(gallery_layout_for_size(30, 5).date_area.is_none());
    }

    #[test]
    fn capture_hitbox_matches_shutter_image_area() {
        let area = ImageArea {
            x: 18,
            y: 7,
            cols: 4,
            rows: 3,
        };

        assert_eq!(
            capture_hitbox(area),
            Rect {
                x: 18,
                y: 7,
                cols: 4,
                rows: 3,
            }
        );
    }

    #[test]
    fn countdown_area_preserves_raster_aspect_ratio_for_tall_terminal_cells() {
        let preview = Rect {
            x: 0,
            y: 0,
            cols: 80,
            rows: 24,
        };

        let area = countdown_area(preview, 8.0, 16.0).unwrap();

        assert_eq!(area.cols, 8);
        assert_eq!(area.rows, 3);
        assert_eq!(
            f64::from(area.cols) * 8.0 / (f64::from(area.rows) * 16.0),
            4.0 / 3.0
        );
    }

    #[test]
    fn compact_sidebar_moves_shutter_below_full_height_timer() {
        let sidebar = Rect {
            x: 20,
            y: 0,
            cols: 16,
            rows: 20,
        };
        let (_, timer) = self_timer_area(sidebar);
        let timer = timer.unwrap();

        let shutter = shutter_slot(sidebar, 20, Some(timer)).unwrap();

        assert_eq!(shutter.rows, 5);
        assert_eq!(shutter.y, 10);
        assert!(timer.y + timer.rows < shutter.y);
    }

    #[test]
    fn shutter_wins_over_thumbnail_when_sidebar_is_cramped() {
        let sidebar = Rect {
            x: 20,
            y: 0,
            cols: 16,
            rows: 16,
        };
        let (_, timer) = self_timer_area(sidebar);
        let timer = timer.unwrap();

        let shutter = shutter_slot(sidebar, 16, Some(timer)).unwrap();
        let thumbnail = thumbnail_area(
            sidebar,
            16,
            8.0,
            16.0,
            Some(ImageArea {
                x: 24,
                y: shutter.y,
                cols: 8,
                rows: shutter.rows,
            }),
        );

        assert_eq!(shutter.y, 10);
        assert!(thumbnail.is_none());
    }

    #[test]
    fn thumbnail_shrinks_to_remaining_space_below_shutter() {
        let sidebar = Rect {
            x: 20,
            y: 0,
            cols: 16,
            rows: 20,
        };
        let shutter = ImageArea {
            x: 24,
            y: 10,
            cols: 8,
            rows: 5,
        };

        let thumbnail = thumbnail_area(sidebar, 20, 8.0, 16.0, Some(shutter)).unwrap();

        assert!(thumbnail.rows <= 3);
        assert!(thumbnail.y > shutter.y + shutter.rows);
        assert!(thumbnail.cols < sidebar.cols.saturating_sub(2));
    }
}
