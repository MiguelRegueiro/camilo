use std::{io, io::Write};

use super::{
    input::{CaptureMode, GalleryDeleteDialog, GalleryDeleteMode, GalleryDirection, SelfTimer},
    kitty_graphics::{
        KITTY_COUNTDOWN_IMAGE_ID, KITTY_COUNTDOWN_PLACEMENT_ID, KITTY_GALLERY_CLOSE_IMAGE_ID,
        KITTY_GALLERY_CLOSE_PLACEMENT_ID, KITTY_GALLERY_COUNTER_IMAGE_ID,
        KITTY_GALLERY_COUNTER_PLACEMENT_ID, KITTY_GALLERY_DATE_IMAGE_ID,
        KITTY_GALLERY_DATE_PLACEMENT_ID, KITTY_GALLERY_DELETE_DIALOG_IMAGE_IDS,
        KITTY_GALLERY_DELETE_DIALOG_PLACEMENT_ID, KITTY_GALLERY_DELETE_IMAGE_ID,
        KITTY_GALLERY_DELETE_PLACEMENT_ID, KITTY_GALLERY_NEXT_IMAGE_ID,
        KITTY_GALLERY_NEXT_PLACEMENT_ID, KITTY_GALLERY_PREVIOUS_IMAGE_ID,
        KITTY_GALLERY_PREVIOUS_PLACEMENT_ID, KITTY_MODE_IMAGE_ID, KITTY_MODE_PLACEMENT_ID,
        KITTY_NO_MIC_IMAGE_ID, KITTY_NO_MIC_PLACEMENT_ID, KITTY_SELF_TIMER_IMAGE_ID,
        KITTY_SELF_TIMER_PLACEMENT_ID, KITTY_SHUTTER_IMAGE_ID, KITTY_SHUTTER_PLACEMENT_ID,
        KITTY_TIMER_PLACEMENT_ID, KittyFramePlacement, write_kitty_image,
    },
    layout::{
        GALLERY_DIALOG_CONTENT_ROWS, ImageArea, Rect, UiLayout, gallery_delete_dialog_buttons,
        image_area_pixel_size, rect_image_area,
    },
    raster::*,
};

const SHUTTER_SIZE: u32 = 128;
const MODE_PILL_WIDTH: u32 = 128;
const MODE_PILL_HEIGHT: u32 = 160;
const SELF_TIMER_WIDTH: u32 = 128;
const SELF_TIMER_HEIGHT: u32 = 96;
const RECORDING_TIMER_WIDTH: u32 = 224;
const RECORDING_TIMER_HEIGHT: u32 = 48;
const NO_MIC_PILL_WIDTH: u32 = 72;
const NO_MIC_PILL_HEIGHT: u32 = 48;
const COUNTDOWN_WIDTH: u32 = 128;
const COUNTDOWN_HEIGHT: u32 = 96;
const GALLERY_BUTTON_SIZE: u32 = 72;
const GALLERY_COUNTER_WIDTH: u32 = 192;
const GALLERY_DATE_WIDTH: u32 = 256;
const GALLERY_LABEL_HEIGHT: u32 = 64;
const SHUTTER_Z_INDEX: i32 = 1_000_000_001;
const MODE_PILL_Z_INDEX: i32 = 1_000_000_002;
const TIMER_Z_INDEX: i32 = 1_000_000_003;
const NO_MIC_Z_INDEX: i32 = 1_000_000_004;
const SELF_TIMER_Z_INDEX: i32 = 1_000_000_005;
const COUNTDOWN_Z_INDEX: i32 = 1_000_000_006;
const GALLERY_CONTROL_Z_INDEX: i32 = 1_000_000_010;

pub(crate) fn draw_sidebar(out: &mut impl Write, layout: UiLayout) -> io::Result<()> {
    if layout.sidebar.cols == 0 {
        return Ok(());
    }

    out.write_all(b"\x1b[0m")
}

pub(crate) fn write_kitty_shutter_button(
    out: &mut impl Write,
    area: ImageArea,
    capture_mode: CaptureMode,
    recording: bool,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = shutter_button_rgba(SHUTTER_SIZE, capture_mode, recording);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_SHUTTER_IMAGE_ID,
            placement_id: KITTY_SHUTTER_PLACEMENT_ID,
            z_index: SHUTTER_Z_INDEX,
            previous_image_id: None,
            width: SHUTTER_SIZE,
            height: SHUTTER_SIZE,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_mode_pill(
    out: &mut impl Write,
    area: ImageArea,
    capture_mode: CaptureMode,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = mode_pill_rgba(MODE_PILL_WIDTH, MODE_PILL_HEIGHT, capture_mode);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_MODE_IMAGE_ID,
            placement_id: KITTY_MODE_PLACEMENT_ID,
            z_index: MODE_PILL_Z_INDEX,
            previous_image_id: None,
            width: MODE_PILL_WIDTH,
            height: MODE_PILL_HEIGHT,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_self_timer_button(
    out: &mut impl Write,
    area: ImageArea,
    timer: SelfTimer,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = self_timer_button_rgba(SELF_TIMER_WIDTH, SELF_TIMER_HEIGHT, timer);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_SELF_TIMER_IMAGE_ID,
            placement_id: KITTY_SELF_TIMER_PLACEMENT_ID,
            z_index: SELF_TIMER_Z_INDEX,
            previous_image_id: None,
            width: SELF_TIMER_WIDTH,
            height: SELF_TIMER_HEIGHT,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_countdown(
    out: &mut impl Write,
    area: ImageArea,
    remaining_seconds: u64,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = countdown_rgba(COUNTDOWN_WIDTH, COUNTDOWN_HEIGHT, remaining_seconds);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_COUNTDOWN_IMAGE_ID,
            placement_id: KITTY_COUNTDOWN_PLACEMENT_ID,
            z_index: COUNTDOWN_Z_INDEX,
            previous_image_id: None,
            width: COUNTDOWN_WIDTH,
            height: COUNTDOWN_HEIGHT,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_recording_timer(
    out: &mut impl Write,
    area: ImageArea,
    elapsed: std::time::Duration,
    image_id: u32,
    previous_image_id: Option<u32>,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = recording_timer_rgba(RECORDING_TIMER_WIDTH, RECORDING_TIMER_HEIGHT, elapsed);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id,
            placement_id: KITTY_TIMER_PLACEMENT_ID,
            z_index: TIMER_Z_INDEX,
            previous_image_id,
            width: RECORDING_TIMER_WIDTH,
            height: RECORDING_TIMER_HEIGHT,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_no_mic_pill(
    out: &mut impl Write,
    area: ImageArea,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = no_mic_pill_rgba(NO_MIC_PILL_WIDTH, NO_MIC_PILL_HEIGHT);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_NO_MIC_IMAGE_ID,
            placement_id: KITTY_NO_MIC_PLACEMENT_ID,
            z_index: NO_MIC_Z_INDEX,
            previous_image_id: None,
            width: NO_MIC_PILL_WIDTH,
            height: NO_MIC_PILL_HEIGHT,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_gallery_previous_button(
    out: &mut impl Write,
    area: ImageArea,
    enabled: bool,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = gallery_navigation_rgba(GALLERY_BUTTON_SIZE, enabled, false);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_GALLERY_PREVIOUS_IMAGE_ID,
            placement_id: KITTY_GALLERY_PREVIOUS_PLACEMENT_ID,
            z_index: GALLERY_CONTROL_Z_INDEX,
            previous_image_id: None,
            width: GALLERY_BUTTON_SIZE,
            height: GALLERY_BUTTON_SIZE,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_gallery_next_button(
    out: &mut impl Write,
    area: ImageArea,
    enabled: bool,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = gallery_navigation_rgba(GALLERY_BUTTON_SIZE, enabled, true);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_GALLERY_NEXT_IMAGE_ID,
            placement_id: KITTY_GALLERY_NEXT_PLACEMENT_ID,
            z_index: GALLERY_CONTROL_Z_INDEX,
            previous_image_id: None,
            width: GALLERY_BUTTON_SIZE,
            height: GALLERY_BUTTON_SIZE,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_gallery_close_button(
    out: &mut impl Write,
    area: ImageArea,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let (width, height) = image_area_pixel_size(area);
    let frame = gallery_close_rgba(width, height);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_GALLERY_CLOSE_IMAGE_ID,
            placement_id: KITTY_GALLERY_CLOSE_PLACEMENT_ID,
            z_index: GALLERY_CONTROL_Z_INDEX,
            previous_image_id: None,
            width,
            height,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_gallery_delete_button(
    out: &mut impl Write,
    button: Rect,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let area = rect_image_area(button);
    let (width, height) = image_area_pixel_size(area);
    let mut frame = gallery_button_background(width, height, true);
    let scale = f64::from(width.min(height)) / f64::from(GALLERY_BUTTON_SIZE);
    let center = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let paths: [&[(f64, f64)]; 5] = [
        &[(-13.0, -7.0), (13.0, -7.0)],
        &[
            (-5.0, -7.0),
            (-5.0, -11.0),
            (-3.0, -13.0),
            (3.0, -13.0),
            (5.0, -11.0),
            (5.0, -7.0),
        ],
        &[
            (-10.0, -7.0),
            (-10.0, 9.0),
            (-9.0, 12.0),
            (-6.0, 13.0),
            (6.0, 13.0),
            (9.0, 12.0),
            (10.0, 9.0),
            (10.0, -7.0),
        ],
        &[(-3.0, -2.0), (-3.0, 7.0)],
        &[(3.0, -2.0), (3.0, 7.0)],
    ];
    let point = |(x, y)| (center.0 + x * scale, center.1 + y * scale);
    for path in paths {
        for pair in path.windows(2) {
            draw_soft_line(
                &mut frame,
                width,
                height,
                SoftLine {
                    from: point(pair[0]),
                    to: point(pair[1]),
                    radius: 1.8 * scale,
                    color: [250, 250, 250],
                    alpha: 240,
                },
            );
        }
    }
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_GALLERY_DELETE_IMAGE_ID,
            placement_id: KITTY_GALLERY_DELETE_PLACEMENT_ID,
            z_index: GALLERY_CONTROL_Z_INDEX,
            previous_image_id: None,
            width,
            height,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_gallery_delete_dialog(
    out: &mut impl Write,
    area: ImageArea,
    dialog: GalleryDeleteDialog,
    previous_image_id: Option<u32>,
    sequence: &mut Vec<u8>,
) -> io::Result<u32> {
    let [first, second] = KITTY_GALLERY_DELETE_DIALOG_IMAGE_IDS;
    let image_id = if previous_image_id == Some(first) {
        second
    } else {
        first
    };
    let (width, height) = image_area_pixel_size(area);
    let frame = gallery_delete_dialog_rgba(area, width, height, dialog);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id,
            placement_id: KITTY_GALLERY_DELETE_DIALOG_PLACEMENT_ID,
            z_index: GALLERY_CONTROL_Z_INDEX + 1,
            previous_image_id,
            width,
            height,
            area,
        },
        &frame,
        32,
        sequence,
    )?;
    Ok(image_id)
}

fn gallery_delete_dialog_rgba(
    area: ImageArea,
    width: u32,
    height: u32,
    dialog: GalleryDeleteDialog,
) -> Vec<u8> {
    let pixel_x = |col| u32::from(col) * width / u32::from(area.cols);
    let pixel_y = |row| u32::from(row) * height / u32::from(area.rows);
    let panel_inset = pixel_y(area.rows.saturating_sub(GALLERY_DIALOG_CONTENT_ROWS)) / 4;
    let panel_height = height - panel_inset * 2;
    let mut frame = vec![0; (width * height * 4) as usize];
    fill_rounded_rect(
        &mut frame,
        width,
        height,
        RoundedRect {
            x: 0.0,
            y: f64::from(panel_inset),
            width: f64::from(width),
            height: f64::from(panel_height),
            radius: 18.0_f64.min(f64::from(width.min(panel_height)) / 2.0),
        },
        [24, 24, 27],
        244,
    );
    let (delete, cancel) = gallery_delete_dialog_buttons(area);
    let (title, confirmation) = match dialog {
        GalleryDeleteDialog::Confirm(GalleryDeleteMode::Trash, focus) => (
            DeleteDialogLabel::TrashTitle,
            Some((DeleteDialogLabel::Trash, focus)),
        ),
        GalleryDeleteDialog::Confirm(GalleryDeleteMode::Permanent, focus) => (
            DeleteDialogLabel::Title,
            Some((DeleteDialogLabel::Delete, focus)),
        ),
        GalleryDeleteDialog::Failed(GalleryDeleteMode::Trash) => {
            (DeleteDialogLabel::TrashFailed, None)
        }
        GalleryDeleteDialog::Failed(GalleryDeleteMode::Permanent) => {
            (DeleteDialogLabel::Failed, None)
        }
    };
    let header_height = pixel_y(cancel.y - area.y);
    let text_scale = (f64::from(width) / 200.0)
        .min(f64::from(header_height) / 56.0)
        .min(1.0);
    draw_dialog_text(
        &mut frame,
        width,
        height,
        (width / 2, (header_height + panel_inset) / 2),
        title,
        [250, 250, 250],
        text_scale,
    );
    let cancel_label = if confirmation.is_some() {
        DeleteDialogLabel::Cancel
    } else {
        DeleteDialogLabel::Ok
    };
    let cancel_focused = !confirmation.is_some_and(|(_, focus)| focus == GalleryDirection::Left);
    let buttons = [(cancel, cancel_label, [76, 77, 84], cancel_focused)]
        .into_iter()
        .chain(confirmation.map(|(label, focus)| {
            (
                delete,
                label,
                [190, 32, 38],
                focus == GalleryDirection::Left,
            )
        }));
    for (button, label, background, focused) in buttons {
        if button.cols == 0 || button.rows == 0 {
            continue;
        }
        let x = pixel_x(button.x - area.x);
        let y = pixel_y(button.y - area.y);
        let w = pixel_x(button.x - area.x + button.cols) - x;
        let h = pixel_y(button.y - area.y + button.rows) - y;
        let mut shape = RoundedRect {
            x: f64::from(x),
            y: f64::from(y),
            width: f64::from(w),
            height: f64::from(h),
            radius: 12.0_f64.min(f64::from(w.min(h)) / 2.0),
        };
        if focused && w.min(h) >= 6 {
            fill_rounded_rect(&mut frame, width, height, shape, [225, 225, 230], 255);
            shape.x += 2.0;
            shape.y += 2.0;
            shape.width -= 4.0;
            shape.height -= 4.0;
            shape.radius -= 2.0;
        }
        fill_rounded_rect(&mut frame, width, height, shape, background, 255);
        draw_dialog_text(
            &mut frame,
            width,
            height,
            (x + w / 2, y + h / 2),
            label,
            [243, 244, 246],
            text_scale
                .min(f64::from(h) / 28.0)
                .min(f64::from(w) / label.button_width()),
        );
    }
    frame
}

// The atlas contains antialiased Roboto labels in this order at 200 × 28 pixels apiece.
#[derive(Clone, Copy)]
enum DeleteDialogLabel {
    Title,  // Delete permanently?
    Failed, // Couldn’t delete photo
    Cancel,
    Delete,
    Ok,
    TrashTitle,  // Move photo to Trash?
    TrashFailed, // Couldn’t move to Trash
    Trash,       // Move to Trash
}

impl DeleteDialogLabel {
    fn button_width(self) -> f64 {
        match self {
            Self::Trash => 128.0,
            _ => 64.0,
        }
    }
}

fn draw_dialog_text(
    frame: &mut [u8],
    width: u32,
    height: u32,
    center: (u32, u32),
    label: DeleteDialogLabel,
    color: [u8; 3],
    scale: f64,
) {
    const LABEL_WIDTH: u32 = 200;
    const LABEL_HEIGHT: u32 = 28;
    const LABEL_SIZE: usize = (LABEL_WIDTH * LABEL_HEIGHT) as usize;
    const ATLAS: &[u8; LABEL_SIZE * 8] = include_bytes!("../../assets/gallery-delete-labels.alpha");
    let start = label as usize * LABEL_SIZE;
    let label_width = (f64::from(LABEL_WIDTH) * scale).round() as u32;
    let label_height = (f64::from(LABEL_HEIGHT) * scale).round() as u32;
    let x = center.0 as i32 - label_width as i32 / 2;
    let y = center.1 as i32 - label_height as i32 / 2;
    for row in 0..label_height {
        let source_y = (row * LABEL_HEIGHT + LABEL_HEIGHT / 2) / label_height;
        for col in 0..label_width {
            let source_x = (col * LABEL_WIDTH + LABEL_WIDTH / 2) / label_width;
            let alpha = ATLAS[start + (source_y * LABEL_WIDTH + source_x) as usize];
            let px = (x + col as i32) as u32;
            let py = (y + row as i32) as u32;
            if alpha > 0 && px < width && py < height {
                blend_pixel(frame, rgba_offset(width, px, py), color, alpha);
            }
        }
    }
}

pub(crate) fn write_kitty_gallery_counter(
    out: &mut impl Write,
    area: ImageArea,
    current: usize,
    total: usize,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = gallery_label_rgba(GALLERY_COUNTER_WIDTH, &format!("{current}/{total}"));
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_GALLERY_COUNTER_IMAGE_ID,
            placement_id: KITTY_GALLERY_COUNTER_PLACEMENT_ID,
            z_index: GALLERY_CONTROL_Z_INDEX,
            previous_image_id: None,
            width: GALLERY_COUNTER_WIDTH,
            height: GALLERY_LABEL_HEIGHT,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

pub(crate) fn write_kitty_gallery_date(
    out: &mut impl Write,
    area: ImageArea,
    date: &str,
    sequence: &mut Vec<u8>,
) -> io::Result<()> {
    let frame = gallery_label_rgba(GALLERY_DATE_WIDTH, date);
    write_kitty_image(
        out,
        KittyFramePlacement {
            image_id: KITTY_GALLERY_DATE_IMAGE_ID,
            placement_id: KITTY_GALLERY_DATE_PLACEMENT_ID,
            z_index: GALLERY_CONTROL_Z_INDEX,
            previous_image_id: None,
            width: GALLERY_DATE_WIDTH,
            height: GALLERY_LABEL_HEIGHT,
            area,
        },
        &frame,
        32,
        sequence,
    )
}

fn gallery_navigation_rgba(size: u32, enabled: bool, points_right: bool) -> Vec<u8> {
    let mut frame = gallery_button_background(size, size, enabled);
    let center = f64::from(size) / 2.0;
    let direction = if points_right { 1.0 } else { -1.0 };
    let color = if enabled {
        [250, 250, 250]
    } else {
        [113, 113, 122]
    };
    let tip_x = center + 8.0 * direction;
    let tail_x = center - 7.0 * direction;
    for tail_y in [center - 13.0, center + 13.0] {
        draw_soft_line(
            &mut frame,
            size,
            size,
            SoftLine {
                from: (tail_x, tail_y),
                to: (tip_x, center),
                radius: 2.8,
                color,
                alpha: if enabled { 242 } else { 190 },
            },
        );
    }
    frame
}

fn gallery_close_rgba(width: u32, height: u32) -> Vec<u8> {
    let mut frame = gallery_button_background(width, height, true);
    let scale = f64::from(width.min(height)) / f64::from(GALLERY_BUTTON_SIZE);
    let center_x = f64::from(width) / 2.0;
    let center_y = f64::from(height) / 2.0;
    let arm = 11.0 * scale;
    for (from, to) in [
        (
            (center_x - arm, center_y - arm),
            (center_x + arm, center_y + arm),
        ),
        (
            (center_x + arm, center_y - arm),
            (center_x - arm, center_y + arm),
        ),
    ] {
        draw_soft_line(
            &mut frame,
            width,
            height,
            SoftLine {
                from,
                to,
                radius: 2.6 * scale,
                color: [250, 250, 250],
                alpha: 238,
            },
        );
    }
    frame
}

fn gallery_button_background(width: u32, height: u32, enabled: bool) -> Vec<u8> {
    let mut frame = vec![0_u8; width as usize * height as usize * 4];
    let scale = f64::from(width.min(height)) / f64::from(GALLERY_BUTTON_SIZE);
    let side = f64::from(GALLERY_BUTTON_SIZE - 10) * scale;
    fill_rounded_rect(
        &mut frame,
        width,
        height,
        RoundedRect {
            x: (f64::from(width) - side) / 2.0,
            y: (f64::from(height) - side) / 2.0,
            width: side,
            height: side,
            radius: 17.0 * scale,
        },
        [24, 24, 27],
        if enabled { 210 } else { 148 },
    );
    frame
}

fn gallery_label_rgba(width: u32, text: &str) -> Vec<u8> {
    let height = GALLERY_LABEL_HEIGHT;
    let mut frame = vec![0_u8; (width * height * 4) as usize];
    fill_rounded_rect(
        &mut frame,
        width,
        height,
        RoundedRect {
            x: 4.0,
            y: 4.0,
            width: f64::from(width - 8),
            height: f64::from(height - 8),
            radius: 20.0,
        },
        [24, 24, 27],
        205,
    );
    let text_width = timer_text_width(text);
    draw_timer_text(
        &mut frame,
        width,
        height,
        width.saturating_sub(text_width) / 2,
        18,
        text,
    );
    frame
}

fn recording_timer_rgba(width: u32, height: u32, elapsed: std::time::Duration) -> Vec<u8> {
    let mut frame = vec![0_u8; (width * height * 4) as usize];
    fill_rounded_rect(
        &mut frame,
        width,
        height,
        RoundedRect {
            x: 4.0,
            y: 4.0,
            width: f64::from(width - 8),
            height: f64::from(height - 8),
            radius: 24.0,
        },
        [24, 24, 27],
        168,
    );
    fill_ellipse(
        &mut frame,
        width,
        height,
        Ellipse {
            x: 44.0,
            y: f64::from(height) / 2.0,
            radius_x: 10.5,
            radius_y: 5.0,
        },
        [239, 68, 68],
        245,
    );

    let total_seconds = elapsed.as_secs().min(99 * 60 + 59);
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    let text = format!("{minutes:02}:{seconds:02}");
    draw_timer_text(&mut frame, width, height, 72, 11, &text);
    frame
}

fn no_mic_pill_rgba(width: u32, height: u32) -> Vec<u8> {
    let mut frame = vec![0_u8; (width * height * 4) as usize];
    fill_rounded_rect(
        &mut frame,
        width,
        height,
        RoundedRect {
            x: 8.0,
            y: 5.0,
            width: f64::from(width - 16),
            height: f64::from(height - 10),
            radius: 18.0,
        },
        [24, 24, 27],
        176,
    );
    draw_mic_glyph(&mut frame, width, height, [250, 250, 250]);
    draw_soft_line(
        &mut frame,
        width,
        height,
        SoftLine {
            from: (27.0, 33.0),
            to: (46.0, 15.0),
            radius: 3.0,
            color: [239, 68, 68],
            alpha: 245,
        },
    );
    frame
}

fn self_timer_button_rgba(width: u32, height: u32, timer: SelfTimer) -> Vec<u8> {
    let mut frame = vec![0_u8; (width * height * 4) as usize];
    let active = timer != SelfTimer::Off;
    let icon_color = if active {
        [250, 250, 250]
    } else {
        [161, 161, 170]
    };
    fill_rounded_rect(
        &mut frame,
        width,
        height,
        RoundedRect {
            x: 8.0,
            y: 10.0,
            width: f64::from(width - 16),
            height: f64::from(height - 20),
            radius: 25.0,
        },
        [24, 24, 27],
        if active { 190 } else { 158 },
    );
    draw_stopwatch_glyph(&mut frame, width, height, icon_color, active);

    if let Some(seconds) = timer.seconds() {
        draw_timer_badge(&mut frame, width, height, seconds);
    }

    frame
}

fn countdown_rgba(width: u32, height: u32, remaining_seconds: u64) -> Vec<u8> {
    let mut frame = vec![0_u8; (width * height * 4) as usize];
    fill_rounded_rect(
        &mut frame,
        width,
        height,
        RoundedRect {
            x: 12.0,
            y: 8.0,
            width: f64::from(width - 24),
            height: f64::from(height - 16),
            radius: 34.0,
        },
        [24, 24, 27],
        176,
    );
    let digit = remaining_seconds.clamp(1, 9) as u8;
    draw_large_digit(&mut frame, width, height, digit);
    frame
}

fn draw_stopwatch_glyph(
    frame: &mut [u8],
    width: u32,
    height: u32,
    color: [u8; 3],
    leave_room_for_number: bool,
) {
    let center_x = f64::from(width) / 2.0 - if leave_room_for_number { 5.0 } else { 0.0 };
    let center_y = f64::from(height) / 2.0;
    fill_ellipse(
        frame,
        width,
        height,
        Ellipse {
            x: center_x,
            y: center_y,
            radius_x: 22.0,
            radius_y: 18.5,
        },
        color,
        230,
    );
    fill_ellipse(
        frame,
        width,
        height,
        Ellipse {
            x: center_x,
            y: center_y,
            radius_x: 16.0,
            radius_y: 13.2,
        },
        [24, 24, 27],
        245,
    );
    fill_rounded_rect(
        frame,
        width,
        height,
        RoundedRect {
            x: center_x - 5.5,
            y: center_y - 27.0,
            width: 11.0,
            height: 6.0,
            radius: 3.0,
        },
        color,
        230,
    );
    draw_soft_line(
        frame,
        width,
        height,
        SoftLine {
            from: (center_x, center_y),
            to: (center_x + 8.0, center_y - 7.5),
            radius: 2.0,
            color,
            alpha: 230,
        },
    );
    draw_soft_line(
        frame,
        width,
        height,
        SoftLine {
            from: (center_x, center_y),
            to: (center_x, center_y - 10.0),
            radius: 1.7,
            color,
            alpha: 200,
        },
    );
}

fn draw_timer_badge(frame: &mut [u8], width: u32, height: u32, seconds: u64) {
    let text = seconds.to_string();
    let x = if seconds >= 10 {
        width.saturating_sub(46)
    } else {
        width.saturating_sub(36)
    };
    let y = height.saturating_sub(45);
    draw_timer_text(frame, width, height, x, y, &text);
}

fn draw_large_digit(frame: &mut [u8], width: u32, height: u32, digit: u8) {
    const DIGITS: [u32; 10] = [
        0b111_101_101_101_101_101_111,
        0b010_110_010_010_010_010_111,
        0b111_001_001_111_100_100_111,
        0b111_001_001_111_001_001_111,
        0b101_101_101_111_001_001_001,
        0b111_100_100_111_001_001_111,
        0b111_100_100_111_101_101_111,
        0b111_001_001_010_010_010_010,
        0b111_101_101_111_101_101_111,
        0b111_101_101_111_001_001_111,
    ];
    let Some(mask) = DIGITS.get(digit as usize).copied() else {
        return;
    };
    let block_w = 11;
    let block_h = 7;
    let gap = 3;
    let total_w = 3 * block_w + 2 * gap;
    let total_h = 7 * block_h + 6 * gap;
    let start_x = width.saturating_sub(total_w) / 2;
    let start_y = height.saturating_sub(total_h) / 2;
    for row in 0..7 {
        for col in 0..3 {
            let bit = 20 - (row * 3 + col);
            if (mask & (1 << bit)) != 0 {
                fill_digit_block(
                    frame,
                    width,
                    height,
                    start_x + col * (block_w + gap),
                    start_y + row * (block_h + gap),
                    block_w,
                    block_h,
                );
            }
        }
    }
}

fn fill_digit_block(
    frame: &mut [u8],
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    cols: u32,
    rows: u32,
) {
    fill_rounded_rect(
        frame,
        width,
        height,
        RoundedRect {
            x: f64::from(x),
            y: f64::from(y),
            width: f64::from(cols),
            height: f64::from(rows),
            radius: 2.5,
        },
        [250, 250, 250],
        232,
    );
}

fn draw_mic_glyph(frame: &mut [u8], width: u32, height: u32, color: [u8; 3]) {
    let center_x = f64::from(width) / 2.0;
    fill_rounded_rect(
        frame,
        width,
        height,
        RoundedRect {
            x: center_x - 6.5,
            y: 12.0,
            width: 13.0,
            height: 15.0,
            radius: 6.5,
        },
        color,
        238,
    );
    draw_mic_arc(frame, width, height, center_x, color);
    fill_rounded_rect(
        frame,
        width,
        height,
        RoundedRect {
            x: center_x - 1.75,
            y: 30.0,
            width: 3.5,
            height: 4.0,
            radius: 2.0,
        },
        color,
        238,
    );
}

fn draw_mic_arc(frame: &mut [u8], width: u32, height: u32, center_x: f64, color: [u8; 3]) {
    let center_y = 23.0;
    let radius_x = 11.0;
    let radius_y = 6.5;
    for y in 0..height {
        for x in 0..width {
            let px = f64::from(x) + 0.5;
            let py = f64::from(y) + 0.5;
            let dx = (px - center_x) / radius_x;
            let dy = (py - center_y) / radius_y;
            if py < center_y || py > center_y + radius_y + 1.0 {
                continue;
            }
            let distance = (dx * dx + dy * dy).sqrt();
            let coverage = (1.65 - (distance - 1.0).abs() * radius_x.min(radius_y)).clamp(0.0, 1.0);
            if coverage > 0.0 {
                let offset = rgba_offset(width, x, y);
                blend_pixel(frame, offset, color, (coverage * 220.0).round() as u8);
            }
        }
    }
}

struct SoftLine {
    from: (f64, f64),
    to: (f64, f64),
    radius: f64,
    color: [u8; 3],
    alpha: u8,
}

fn draw_soft_line(frame: &mut [u8], width: u32, height: u32, line: SoftLine) {
    let (x0, y0) = line.from;
    let (x1, y1) = line.to;
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return;
    }
    for y in 0..height {
        for x in 0..width {
            let px = f64::from(x) + 0.5;
            let py = f64::from(y) + 0.5;
            let t = (((px - x0) * dx + (py - y0) * dy) / len_sq).clamp(0.0, 1.0);
            let nearest_x = x0 + t * dx;
            let nearest_y = y0 + t * dy;
            let distance = ((px - nearest_x).powi(2) + (py - nearest_y).powi(2)).sqrt();
            let coverage = (line.radius - distance).clamp(0.0, 1.0);
            if coverage > 0.0 {
                let offset = rgba_offset(width, x, y);
                blend_pixel(
                    frame,
                    offset,
                    line.color,
                    (coverage * f64::from(line.alpha)).round() as u8,
                );
            }
        }
    }
}

fn draw_timer_text(frame: &mut [u8], width: u32, height: u32, x: u32, y: u32, text: &str) {
    let mut cursor = x;
    for ch in text.bytes() {
        match ch {
            b'0'..=b'9' => {
                draw_timer_digit(frame, width, height, cursor, y, ch - b'0');
                cursor += 22;
            }
            b':' => {
                fill_timer_bar(frame, width, height, cursor + 3, y + 8, 4, 4);
                fill_timer_bar(frame, width, height, cursor + 3, y + 20, 4, 4);
                cursor += 12;
            }
            b'-' => {
                fill_timer_bar(frame, width, height, cursor + 2, y + 13, 10, 4);
                cursor += 14;
            }
            b'.' => {
                fill_timer_bar(frame, width, height, cursor + 3, y + 24, 4, 4);
                cursor += 10;
            }
            b' ' => cursor += 12,
            b'/' => {
                draw_soft_line(
                    frame,
                    width,
                    height,
                    SoftLine {
                        from: (f64::from(cursor + 12), f64::from(y + 2)),
                        to: (f64::from(cursor + 2), f64::from(y + 28)),
                        radius: 1.8,
                        color: [250, 250, 250],
                        alpha: 218,
                    },
                );
                cursor += 16;
            }
            _ => {}
        }
    }
}

fn timer_text_width(text: &str) -> u32 {
    text.bytes()
        .map(|ch| match ch {
            b'0'..=b'9' => 22,
            b':' => 12,
            b'-' => 14,
            b'.' => 10,
            b' ' => 12,
            b'/' => 16,
            _ => 0,
        })
        .sum()
}

fn draw_timer_digit(frame: &mut [u8], width: u32, height: u32, x: u32, y: u32, digit: u8) {
    const DIGITS: [u32; 10] = [
        0b111_101_101_101_101_101_111,
        0b010_110_010_010_010_010_111,
        0b111_001_001_111_100_100_111,
        0b111_001_001_111_001_001_111,
        0b101_101_101_111_001_001_001,
        0b111_100_100_111_001_001_111,
        0b111_100_100_111_101_101_111,
        0b111_001_001_010_010_010_010,
        0b111_101_101_111_101_101_111,
        0b111_101_101_111_001_001_111,
    ];
    let Some(mask) = DIGITS.get(digit as usize).copied() else {
        return;
    };
    for row in 0..7 {
        for col in 0..3 {
            let bit = 20 - (row * 3 + col);
            if (mask & (1 << bit)) != 0 {
                fill_timer_bar(frame, width, height, x + col * 6, y + row * 4, 4, 3);
            }
        }
    }
}

fn fill_timer_bar(frame: &mut [u8], width: u32, height: u32, x: u32, y: u32, cols: u32, rows: u32) {
    for py in y..y.saturating_add(rows).min(height) {
        for px in x..x.saturating_add(cols).min(width) {
            let offset = rgba_offset(width, px, py);
            blend_pixel(frame, offset, [250, 250, 250], 218);
        }
    }
}

fn shutter_button_rgba(size: u32, capture_mode: CaptureMode, recording: bool) -> Vec<u8> {
    let mut frame = vec![0_u8; (size * size * 4) as usize];
    let center = (f64::from(size) - 1.0) / 2.0;
    let outer_radius = f64::from(size) * 0.46;
    let inner_radius = f64::from(size) * 0.34;
    let gap_radius = f64::from(size) * 0.39;
    let inner_color = match capture_mode {
        CaptureMode::Photo => [250, 250, 251],
        CaptureMode::Video => [239, 68, 68],
    };
    let stop_square = RoundedRect {
        x: center - f64::from(size) * 0.20,
        y: center - f64::from(size) * 0.20,
        width: f64::from(size) * 0.40,
        height: f64::from(size) * 0.40,
        radius: f64::from(size) * 0.045,
    };

    for y in 0..size {
        for x in 0..size {
            let dx = f64::from(x) - center;
            let dy = f64::from(y) - center;
            let distance = (dx * dx + dy * dy).sqrt();
            let offset = rgba_offset(size, x, y);

            let stop_coverage = if recording {
                rounded_rect_coverage(f64::from(x) + 0.5, f64::from(y) + 0.5, stop_square)
            } else {
                0.0
            };
            let color = if stop_coverage > 0.0 {
                Some((inner_color, (stop_coverage * 255.0).round() as u8))
            } else if !recording && distance <= inner_radius {
                Some((inner_color, edge_alpha(distance, inner_radius)))
            } else if distance >= gap_radius && distance <= outer_radius {
                let edge = edge_alpha(distance, outer_radius);
                let inner_edge = edge_alpha(gap_radius, distance);
                Some(([244, 244, 245], edge.min(inner_edge)))
            } else {
                None
            };

            if let Some((color, alpha)) = color {
                put_pixel(&mut frame, offset, color, alpha);
            }
        }
    }

    frame
}

fn mode_pill_rgba(width: u32, height: u32, capture_mode: CaptureMode) -> Vec<u8> {
    let mut frame = vec![0_u8; (width * height * 4) as usize];
    let outer = RoundedRect {
        x: 8.0,
        y: 5.0,
        width: f64::from(width - 16),
        height: f64::from(height - 10),
        radius: 30.0,
    };
    let top_item = RoundedRect {
        x: 20.0,
        y: 19.0,
        width: f64::from(width - 40),
        height: 58.0,
        radius: 23.0,
    };
    let bottom_item = RoundedRect {
        x: 20.0,
        y: f64::from(height) - 77.0,
        width: f64::from(width - 40),
        height: 58.0,
        radius: 23.0,
    };

    fill_rounded_rect(&mut frame, width, height, outer, [24, 24, 27], 178);
    let selected = match capture_mode {
        CaptureMode::Photo => top_item,
        CaptureMode::Video => bottom_item,
    };
    fill_rounded_rect(&mut frame, width, height, selected, [63, 63, 70], 224);

    let photo_color = if capture_mode == CaptureMode::Photo {
        [250, 250, 250]
    } else {
        [161, 161, 170]
    };
    let video_color = if capture_mode == CaptureMode::Video {
        [250, 250, 250]
    } else {
        [161, 161, 170]
    };
    draw_photo_glyph(&mut frame, width, height, 48.0, photo_color);
    draw_video_glyph(&mut frame, width, height, 112.0, video_color);

    frame
}

fn draw_photo_glyph(frame: &mut [u8], width: u32, height: u32, center_y: f64, color: [u8; 3]) {
    let center_x = f64::from(width) / 2.0;
    fill_rounded_rect(
        frame,
        width,
        height,
        RoundedRect {
            x: center_x - 25.0,
            y: center_y - 10.0,
            width: 50.0,
            height: 28.0,
            radius: 8.0,
        },
        color,
        238,
    );
    fill_rounded_rect(
        frame,
        width,
        height,
        RoundedRect {
            x: center_x - 9.0,
            y: center_y - 17.0,
            width: 18.0,
            height: 9.0,
            radius: 4.0,
        },
        color,
        238,
    );
    fill_circle(
        frame,
        width,
        height,
        Circle {
            x: center_x,
            y: center_y + 3.0,
            radius: 10.5,
        },
        [24, 24, 27],
        225,
    );
    fill_circle(
        frame,
        width,
        height,
        Circle {
            x: center_x,
            y: center_y + 3.0,
            radius: 4.5,
        },
        color,
        238,
    );
}

fn draw_video_glyph(frame: &mut [u8], width: u32, height: u32, center_y: f64, color: [u8; 3]) {
    let center_x = f64::from(width) / 2.0;
    let body_right = center_x + 13.0;
    fill_rounded_rect(
        frame,
        width,
        height,
        RoundedRect {
            x: center_x - 25.0,
            y: center_y - 11.0,
            width: 38.0,
            height: 22.0,
            radius: 6.0,
        },
        color,
        238,
    );
    fill_quad(
        frame,
        width,
        height,
        [
            (body_right - 1.0, center_y - 6.0),
            (center_x + 23.0, center_y - 12.0),
            (center_x + 23.0, center_y + 12.0),
            (body_right - 1.0, center_y + 6.0),
        ],
        color,
        238,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shutter_button_uses_transparent_rgba_kitty_image() {
        let area = ImageArea {
            x: 2,
            y: 3,
            cols: 6,
            rows: 4,
        };
        let mut out = Vec::new();
        let mut scratch = Vec::new();

        write_kitty_shutter_button(&mut out, area, CaptureMode::Photo, false, &mut scratch)
            .expect("shutter button should encode");

        let text = String::from_utf8_lossy(&out);
        assert!(text.contains("\x1b[4;3H"));
        assert!(text.contains("a=T,q=2,f=32,s=128,v=128"));
        assert!(text.contains(&format!("i={KITTY_SHUTTER_IMAGE_ID}")));
        assert!(text.contains(&format!("p={KITTY_SHUTTER_PLACEMENT_ID}")));
    }

    #[test]
    fn shutter_button_rgba_has_transparent_corners_and_opaque_center() {
        let frame = shutter_button_rgba(16, CaptureMode::Photo, false);
        let corner_alpha = frame[3];
        let center = ((8 * 16 + 8) * 4) as usize;

        assert_eq!(frame.len(), 16 * 16 * 4);
        assert_eq!(corner_alpha, 0);
        assert_eq!(&frame[center..center + 3], &[250, 250, 251]);
        assert_eq!(frame[center + 3], 255);
    }

    #[test]
    fn video_mode_shutter_uses_red_inner_circle() {
        let frame = shutter_button_rgba(16, CaptureMode::Video, false);
        let center = ((8 * 16 + 8) * 4) as usize;

        assert_eq!(&frame[center..center + 3], &[239, 68, 68]);
        assert_eq!(frame[center + 3], 255);
    }

    #[test]
    fn recording_shutter_uses_red_stop_square() {
        let frame = shutter_button_rgba(32, CaptureMode::Video, true);
        let center = ((16 * 32 + 16) * 4) as usize;
        let outer_inner_circle_point = ((16 * 32 + 6) * 4) as usize;
        let outer_ring_point = ((16 * 32 + 3) * 4) as usize;

        assert_eq!(&frame[center..center + 3], &[239, 68, 68]);
        assert_eq!(frame[center + 3], 255);
        assert_eq!(frame[outer_inner_circle_point + 3], 0);
        assert!(frame[outer_ring_point + 3] > 0);
    }

    #[test]
    fn mode_pill_uses_transparent_rgba_kitty_image() {
        let area = ImageArea {
            x: 1,
            y: 2,
            cols: 6,
            rows: 8,
        };
        let mut out = Vec::new();
        let mut scratch = Vec::new();

        write_kitty_mode_pill(&mut out, area, CaptureMode::Video, &mut scratch)
            .expect("mode pill should encode");

        let text = String::from_utf8_lossy(&out);
        assert!(text.contains("\x1b[3;2H"));
        assert!(text.contains("a=T,q=2,f=32,s=128,v=160"));
        assert!(text.contains(&format!("i={KITTY_MODE_IMAGE_ID}")));
        assert!(text.contains(&format!("p={KITTY_MODE_PLACEMENT_ID}")));
    }

    #[test]
    fn recording_timer_uses_transparent_rgba_kitty_image() {
        let area = ImageArea {
            x: 3,
            y: 1,
            cols: 16,
            rows: 3,
        };
        let mut out = Vec::new();
        let mut scratch = Vec::new();
        let timer_ids = super::super::kitty_graphics::KITTY_TIMER_IMAGE_IDS;

        write_kitty_recording_timer(
            &mut out,
            area,
            std::time::Duration::from_secs(65),
            timer_ids[1],
            Some(timer_ids[0]),
            &mut scratch,
        )
        .expect("recording timer should encode");

        let text = String::from_utf8_lossy(&out);
        assert!(text.contains("\x1b[2;4H"));
        assert!(text.contains("a=T,q=2,f=32,s=224,v=48"));
        let transmit = text.find(&format!("i={}", timer_ids[1])).unwrap();
        let delete = text.rfind(&format!("i={}", timer_ids[0])).unwrap();
        assert!(text.contains(&format!("p={KITTY_TIMER_PLACEMENT_ID}")));
        assert!(transmit < delete);
    }

    #[test]
    fn no_mic_pill_uses_transparent_rgba_kitty_image() {
        let area = ImageArea {
            x: 3,
            y: 1,
            cols: 5,
            rows: 3,
        };
        let mut out = Vec::new();
        let mut scratch = Vec::new();

        write_kitty_no_mic_pill(&mut out, area, &mut scratch).expect("no mic pill should encode");

        let text = String::from_utf8_lossy(&out);
        assert!(text.contains("\x1b[2;4H"));
        assert!(text.contains("a=T,q=2,f=32,s=72,v=48"));
        assert!(text.contains(&format!("i={KITTY_NO_MIC_IMAGE_ID}")));
        assert!(text.contains(&format!("p={KITTY_NO_MIC_PLACEMENT_ID}")));
    }

    #[test]
    fn gallery_navigation_button_is_a_transparent_overlay() {
        let frame = gallery_navigation_rgba(GALLERY_BUTTON_SIZE, true, false);
        let center = (((GALLERY_BUTTON_SIZE / 2) * GALLERY_BUTTON_SIZE + GALLERY_BUTTON_SIZE / 2)
            * 4) as usize;

        assert_eq!(frame[3], 0);
        assert!(frame[center + 3] > 0);
        assert!(
            frame.as_chunks::<4>().0.iter().any(|pixel| {
                pixel[0] > 180 && pixel[1] > 180 && pixel[2] > 180 && pixel[3] > 180
            })
        );
    }

    #[test]
    fn gallery_close_button_keeps_its_shape_in_rectangular_areas() {
        for (width, height) in [(60, 68), (68, 60)] {
            let frame = gallery_close_rgba(width, height);
            let pixel = |x, y| {
                let offset = ((y * width + x) * 4) as usize;
                &frame[offset..offset + 4]
            };
            let center_row = (0..width).map(|x| pixel(x, height / 2));
            let center_col = (0..height).map(|y| pixel(width / 2, y));

            let background = |pixel: &&[u8]| pixel[3] > 128;
            assert_eq!(
                center_row.clone().filter(background).count(),
                center_col.clone().filter(background).count()
            );
            let icon = |pixel: &&[u8]| pixel[0] > 180;
            let icon_width = center_row.filter(icon).count();
            assert!(icon_width > 0);
            assert_eq!(icon_width, center_col.filter(icon).count());
        }
    }

    #[test]
    fn gallery_counter_draws_the_current_and_total_values() {
        let frame = gallery_label_rgba(GALLERY_COUNTER_WIDTH, "3/12");

        assert_eq!(
            frame.len(),
            (GALLERY_COUNTER_WIDTH * GALLERY_LABEL_HEIGHT * 4) as usize
        );
        assert_eq!(frame[3], 0);
        assert!(
            frame.as_chunks::<4>().0.iter().any(|pixel| {
                pixel[0] > 180 && pixel[1] > 180 && pixel[2] > 180 && pixel[3] > 180
            })
        );
    }
}
