use std::{sync::mpsc, thread};

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};

use super::layout::{GalleryLayout, UiLayout, gallery_delete_dialog_buttons};

const GALLERY_PAGE_STEP: isize = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CaptureMode {
    Photo,
    Video,
}

impl CaptureMode {
    pub(crate) fn toggle(&mut self) {
        *self = match self {
            Self::Photo => Self::Video,
            Self::Video => Self::Photo,
        };
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SelfTimer {
    Off,
    Seconds3,
    Seconds5,
    Seconds10,
}

impl SelfTimer {
    pub(crate) fn cycle(&mut self) {
        *self = match self {
            Self::Off => Self::Seconds3,
            Self::Seconds3 => Self::Seconds5,
            Self::Seconds5 => Self::Seconds10,
            Self::Seconds10 => Self::Off,
        };
    }

    pub(crate) fn seconds(self) -> Option<u64> {
        match self {
            Self::Off => None,
            Self::Seconds3 => Some(3),
            Self::Seconds5 => Some(5),
            Self::Seconds10 => Some(10),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum InputEvent {
    Quit,
    Capture,
    ToggleCaptureMode,
    CycleSelfTimer,
    OpenGallery,
    Navigate(GalleryNavigation),
    Horizontal(GalleryDirection),
    Close,
    Delete(GalleryDeleteMode),
    Confirm,
    Click { x: u16, y: u16 },
    Resize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GalleryNavigation {
    Step(isize),
    First,
    Last,
}

impl GalleryNavigation {
    fn apply(self, index: &mut usize, last_index: usize) {
        *index = match self {
            Self::Step(offset) => index.saturating_add_signed(offset).min(last_index),
            Self::First => 0,
            Self::Last => last_index,
        };
    }
}

pub(crate) fn spawn_input_thread() -> mpsc::Receiver<InputEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        loop {
            let input = match event::read() {
                Ok(Event::Key(key)) => match key.code {
                    KeyCode::Char('q') => Some(InputEvent::Quit),
                    KeyCode::Char(' ')
                        if key.kind == KeyEventKind::Press && key.modifiers.is_empty() =>
                    {
                        Some(InputEvent::Capture)
                    }
                    KeyCode::Tab if key.kind == KeyEventKind::Press && key.modifiers.is_empty() => {
                        Some(InputEvent::ToggleCaptureMode)
                    }
                    KeyCode::Char('t')
                        if key.kind == KeyEventKind::Press && key.modifiers.is_empty() =>
                    {
                        Some(InputEvent::CycleSelfTimer)
                    }
                    KeyCode::Char('g')
                        if key.kind == KeyEventKind::Press && key.modifiers.is_empty() =>
                    {
                        Some(InputEvent::OpenGallery)
                    }
                    KeyCode::Left => Some(InputEvent::Horizontal(GalleryDirection::Left)),
                    KeyCode::Right => Some(InputEvent::Horizontal(GalleryDirection::Right)),
                    KeyCode::Home => Some(InputEvent::Navigate(GalleryNavigation::First)),
                    KeyCode::End => Some(InputEvent::Navigate(GalleryNavigation::Last)),
                    KeyCode::PageUp => Some(InputEvent::Navigate(GalleryNavigation::Step(
                        -GALLERY_PAGE_STEP,
                    ))),
                    KeyCode::PageDown => Some(InputEvent::Navigate(GalleryNavigation::Step(
                        GALLERY_PAGE_STEP,
                    ))),
                    KeyCode::Esc => Some(InputEvent::Close),
                    KeyCode::Char('d' | 'D') | KeyCode::Delete => {
                        gallery_delete_mode(key).map(InputEvent::Delete)
                    }
                    KeyCode::Enter => Some(InputEvent::Confirm),
                    _ => None,
                },
                Ok(Event::Mouse(mouse)) => match mouse.kind {
                    MouseEventKind::Down(MouseButton::Left) => Some(InputEvent::Click {
                        x: mouse.column,
                        y: mouse.row,
                    }),
                    MouseEventKind::ScrollUp => {
                        Some(InputEvent::Navigate(GalleryNavigation::Step(-1)))
                    }
                    MouseEventKind::ScrollDown => {
                        Some(InputEvent::Navigate(GalleryNavigation::Step(1)))
                    }
                    _ => None,
                },
                Ok(Event::Resize(_, _)) => Some(InputEvent::Resize),
                Ok(_) => None,
                Err(_) => Some(InputEvent::Quit),
            };
            if let Some(input) = input
                && (tx.send(input).is_err() || input == InputEvent::Quit)
            {
                break;
            }
        }
    });
    rx
}

pub(crate) struct InputTargets<'a> {
    pub(crate) capture_mode: &'a mut CaptureMode,
    pub(crate) self_timer: &'a mut SelfTimer,
    pub(crate) controls_locked: bool,
    pub(crate) capture_requested: &'a mut bool,
    pub(crate) open_gallery_requested: &'a mut bool,
    pub(crate) chrome_dirty: &'a mut bool,
    pub(crate) layout_dirty: &'a mut bool,
}

impl InputTargets<'_> {
    fn toggle_capture_mode(&mut self) {
        if !self.controls_locked {
            self.capture_mode.toggle();
            *self.chrome_dirty = true;
        }
    }

    fn cycle_self_timer(&mut self) {
        if !self.controls_locked {
            self.self_timer.cycle();
            *self.chrome_dirty = true;
        }
    }

    fn open_gallery(&mut self) {
        if !self.controls_locked {
            *self.open_gallery_requested = true;
        }
    }
}

pub(crate) fn drain_input_events(
    rx: &mpsc::Receiver<InputEvent>,
    layout: Option<UiLayout>,
    mut targets: InputTargets<'_>,
) -> bool {
    let mut should_quit = false;
    while let Ok(event) = rx.try_recv() {
        match event {
            InputEvent::Quit => should_quit = true,
            InputEvent::Capture => *targets.capture_requested = true,
            InputEvent::ToggleCaptureMode => targets.toggle_capture_mode(),
            InputEvent::CycleSelfTimer => targets.cycle_self_timer(),
            InputEvent::OpenGallery => targets.open_gallery(),
            InputEvent::Resize => *targets.layout_dirty = true,
            InputEvent::Navigate(_)
            | InputEvent::Horizontal(_)
            | InputEvent::Close
            | InputEvent::Delete(_)
            | InputEvent::Confirm => {}
            InputEvent::Click { x, y } => {
                if layout
                    .and_then(|layout| layout.capture_button)
                    .is_some_and(|button| button.contains(x, y))
                {
                    *targets.capture_requested = true;
                } else if layout
                    .and_then(|layout| layout.mode_toggle)
                    .is_some_and(|toggle| toggle.contains(x, y))
                {
                    targets.toggle_capture_mode();
                } else if layout
                    .and_then(|layout| layout.self_timer_toggle)
                    .is_some_and(|toggle| toggle.contains(x, y))
                {
                    targets.cycle_self_timer();
                } else if layout
                    .and_then(|layout| layout.thumbnail_button)
                    .is_some_and(|thumbnail| thumbnail.contains(x, y))
                {
                    targets.open_gallery();
                }
            }
        }
    }
    should_quit
}

pub(crate) struct GalleryInputTargets<'a> {
    pub(crate) index: &'a mut usize,
    pub(crate) last_index: usize,
    pub(crate) close_requested: &'a mut bool,
    pub(crate) layout_dirty: &'a mut bool,
    pub(crate) delete_dialog: &'a mut Option<GalleryDeleteDialog>,
    pub(crate) delete_action: &'a mut Option<GalleryDeleteAction>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GalleryDeleteMode {
    Trash,
    Permanent,
}

fn gallery_delete_mode(key: KeyEvent) -> Option<GalleryDeleteMode> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    match (key.code, key.modifiers) {
        (KeyCode::Char('d') | KeyCode::Delete, KeyModifiers::NONE) => {
            Some(GalleryDeleteMode::Trash)
        }
        (KeyCode::Char('D'), KeyModifiers::NONE)
        | (KeyCode::Char('d' | 'D') | KeyCode::Delete, KeyModifiers::SHIFT) => {
            Some(GalleryDeleteMode::Permanent)
        }
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GalleryDeleteDialog {
    Confirm(GalleryDeleteMode, GalleryDirection),
    Failed(GalleryDeleteMode),
}

impl GalleryDeleteDialog {
    pub(crate) fn confirm(mode: GalleryDeleteMode) -> Self {
        Self::Confirm(mode, GalleryDirection::Left)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GalleryDirection {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GalleryDeleteAction {
    Open(GalleryDeleteMode),
    Dismiss,
    Confirm(GalleryDeleteMode),
}

pub(crate) fn drain_gallery_input_events(
    rx: &mpsc::Receiver<InputEvent>,
    layout: Option<GalleryLayout>,
    targets: GalleryInputTargets<'_>,
) -> bool {
    let mut should_quit = false;
    while let Ok(event) = rx.try_recv() {
        if let Some(dialog) = *targets.delete_dialog {
            match event {
                InputEvent::Quit => should_quit = true,
                InputEvent::Resize => {
                    *targets.layout_dirty = true;
                    if matches!(
                        *targets.delete_action,
                        Some(GalleryDeleteAction::Confirm(_))
                    ) {
                        *targets.delete_action = None;
                    }
                }
                InputEvent::Close => *targets.delete_action = Some(GalleryDeleteAction::Dismiss),
                InputEvent::Horizontal(direction) if targets.delete_action.is_none() => {
                    if let GalleryDeleteDialog::Confirm(mode, _) = dialog {
                        *targets.delete_dialog =
                            Some(GalleryDeleteDialog::Confirm(mode, direction));
                    }
                }
                InputEvent::Confirm
                    if !*targets.layout_dirty && targets.delete_action.is_none() =>
                {
                    *targets.delete_action = Some(match dialog {
                        GalleryDeleteDialog::Confirm(mode, GalleryDirection::Left) => {
                            GalleryDeleteAction::Confirm(mode)
                        }
                        _ => GalleryDeleteAction::Dismiss,
                    });
                }
                InputEvent::Click { x, y }
                    if !*targets.layout_dirty && targets.delete_action.is_none() =>
                {
                    if let Some(layout) = layout {
                        let (delete, cancel) =
                            gallery_delete_dialog_buttons(layout.delete_dialog_area);
                        if delete.contains(x, y)
                            && let GalleryDeleteDialog::Confirm(mode, _) = dialog
                        {
                            *targets.delete_action = Some(GalleryDeleteAction::Confirm(mode));
                        } else if cancel.contains(x, y) {
                            *targets.delete_action = Some(GalleryDeleteAction::Dismiss);
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        match event {
            InputEvent::Quit => should_quit = true,
            InputEvent::Navigate(navigation) => navigation.apply(targets.index, targets.last_index),
            InputEvent::Horizontal(GalleryDirection::Left) => {
                GalleryNavigation::Step(-1).apply(targets.index, targets.last_index);
            }
            InputEvent::Horizontal(GalleryDirection::Right) => {
                GalleryNavigation::Step(1).apply(targets.index, targets.last_index);
            }
            InputEvent::Close => *targets.close_requested = true,
            InputEvent::Delete(mode)
                if targets.delete_action.is_none()
                    && layout.is_some_and(|layout| layout.delete_button.is_some()) =>
            {
                *targets.delete_action = Some(GalleryDeleteAction::Open(mode));
            }
            InputEvent::Capture
            | InputEvent::ToggleCaptureMode
            | InputEvent::CycleSelfTimer
            | InputEvent::OpenGallery
            | InputEvent::Delete(_)
            | InputEvent::Confirm => {}
            InputEvent::Resize => *targets.layout_dirty = true,
            InputEvent::Click { x, y } => {
                if layout
                    .and_then(|layout| layout.close_button)
                    .is_some_and(|button| button.contains(x, y))
                {
                    *targets.close_requested = true;
                } else if layout
                    .and_then(|layout| layout.delete_button)
                    .is_some_and(|button| button.contains(x, y))
                {
                    targets
                        .delete_action
                        .get_or_insert(GalleryDeleteAction::Open(GalleryDeleteMode::Trash));
                } else if layout
                    .and_then(|layout| layout.previous_button)
                    .is_some_and(|button| button.contains(x, y))
                {
                    GalleryNavigation::Step(-1).apply(targets.index, targets.last_index);
                } else if layout
                    .and_then(|layout| layout.next_button)
                    .is_some_and(|button| button.contains(x, y))
                {
                    GalleryNavigation::Step(1).apply(targets.index, targets.last_index);
                }
            }
        }
    }
    should_quit
}

#[cfg(test)]
mod tests {
    use super::super::layout::{GalleryLayout, ImageArea, Rect, UiLayout};
    use super::*;

    #[test]
    fn gallery_delete_keys_distinguish_trash_from_permanent_deletion() {
        use GalleryDeleteMode::{Permanent, Trash};
        use KeyModifiers as Mod;

        for (code, modifiers, expected) in [
            (KeyCode::Char('d'), Mod::NONE, Some(Trash)),
            (KeyCode::Delete, Mod::NONE, Some(Trash)),
            (KeyCode::Char('D'), Mod::NONE, Some(Permanent)),
            (KeyCode::Char('D'), Mod::SHIFT, Some(Permanent)),
            (KeyCode::Char('d'), Mod::SHIFT, Some(Permanent)),
            (KeyCode::Delete, Mod::SHIFT, Some(Permanent)),
            (KeyCode::Delete, Mod::SHIFT | Mod::CONTROL, None),
        ] {
            assert_eq!(
                gallery_delete_mode(KeyEvent::new(code, modifiers)),
                expected
            );
        }
    }

    #[test]
    fn mode_toggle_supports_clicks_and_keyboard_and_respects_the_lock() {
        let (tx, rx) = mpsc::channel();
        let mut mode = CaptureMode::Photo;
        let mut self_timer = SelfTimer::Off;
        let mut capture_requested = false;
        let mut open_gallery_requested = false;
        let mut chrome_dirty = false;
        let mut layout_dirty = false;
        let layout = UiLayout {
            preview_area: ImageArea {
                x: 0,
                y: 0,
                cols: 20,
                rows: 20,
            },
            sidebar: Rect {
                x: 20,
                y: 0,
                cols: 0,
                rows: 20,
            },
            capture_button: None,
            shutter_area: None,
            mode_toggle: Some(Rect {
                x: 1,
                y: 1,
                cols: 6,
                rows: 8,
            }),
            mode_pill_area: None,
            self_timer_toggle: None,
            self_timer_area: None,
            countdown_area: None,
            recording_timer_area: None,
            no_mic_area: None,
            thumbnail_area: None,
            thumbnail_button: None,
        };

        tx.send(InputEvent::Click { x: 3, y: 3 }).unwrap();

        assert!(!drain_input_events(
            &rx,
            Some(layout),
            InputTargets {
                capture_mode: &mut mode,
                self_timer: &mut self_timer,
                controls_locked: false,
                capture_requested: &mut capture_requested,
                open_gallery_requested: &mut open_gallery_requested,
                chrome_dirty: &mut chrome_dirty,
                layout_dirty: &mut layout_dirty,
            },
        ));
        assert_eq!(mode, CaptureMode::Video);
        assert!(!capture_requested);
        assert!(chrome_dirty);

        for (controls_locked, expected_mode) in
            [(true, CaptureMode::Video), (false, CaptureMode::Photo)]
        {
            chrome_dirty = false;
            tx.send(InputEvent::ToggleCaptureMode).unwrap();
            assert!(!drain_input_events(
                &rx,
                None,
                InputTargets {
                    capture_mode: &mut mode,
                    self_timer: &mut self_timer,
                    controls_locked,
                    capture_requested: &mut capture_requested,
                    open_gallery_requested: &mut open_gallery_requested,
                    chrome_dirty: &mut chrome_dirty,
                    layout_dirty: &mut layout_dirty,
                },
            ));
            assert_eq!(mode, expected_mode);
            assert_eq!(chrome_dirty, !controls_locked);
        }
    }

    #[test]
    fn timer_cycles_with_clicks_and_keyboard_and_respects_the_lock() {
        let (tx, rx) = mpsc::channel();
        let mut mode = CaptureMode::Photo;
        let mut self_timer = SelfTimer::Off;
        let mut capture_requested = false;
        let mut open_gallery_requested = false;
        let mut chrome_dirty = false;
        let mut layout_dirty = false;
        let layout = UiLayout {
            preview_area: ImageArea {
                x: 0,
                y: 0,
                cols: 20,
                rows: 20,
            },
            sidebar: Rect {
                x: 20,
                y: 0,
                cols: 0,
                rows: 20,
            },
            capture_button: None,
            shutter_area: None,
            mode_toggle: None,
            mode_pill_area: None,
            self_timer_toggle: Some(Rect {
                x: 1,
                y: 7,
                cols: 6,
                rows: 4,
            }),
            self_timer_area: None,
            countdown_area: None,
            recording_timer_area: None,
            no_mic_area: None,
            thumbnail_area: None,
            thumbnail_button: None,
        };

        tx.send(InputEvent::Click { x: 3, y: 8 }).unwrap();

        assert!(!drain_input_events(
            &rx,
            Some(layout),
            InputTargets {
                capture_mode: &mut mode,
                self_timer: &mut self_timer,
                controls_locked: false,
                capture_requested: &mut capture_requested,
                open_gallery_requested: &mut open_gallery_requested,
                chrome_dirty: &mut chrome_dirty,
                layout_dirty: &mut layout_dirty,
            },
        ));
        assert_eq!(self_timer, SelfTimer::Seconds3);
        assert!(!capture_requested);
        assert!(chrome_dirty);

        for (controls_locked, expected_timer) in [
            (true, SelfTimer::Seconds3),
            (false, SelfTimer::Seconds5),
            (false, SelfTimer::Seconds10),
            (false, SelfTimer::Off),
        ] {
            chrome_dirty = false;
            tx.send(InputEvent::CycleSelfTimer).unwrap();
            assert!(!drain_input_events(
                &rx,
                None,
                InputTargets {
                    capture_mode: &mut mode,
                    self_timer: &mut self_timer,
                    controls_locked,
                    capture_requested: &mut capture_requested,
                    open_gallery_requested: &mut open_gallery_requested,
                    chrome_dirty: &mut chrome_dirty,
                    layout_dirty: &mut layout_dirty,
                },
            ));
            assert_eq!(self_timer, expected_timer);
            assert_eq!(chrome_dirty, !controls_locked);
        }
    }

    #[test]
    fn thumbnail_click_and_shortcut_request_gallery_when_unlocked() {
        let (tx, rx) = mpsc::channel();
        let mut mode = CaptureMode::Photo;
        let mut self_timer = SelfTimer::Off;
        let mut capture_requested = false;
        let mut chrome_dirty = false;
        let mut layout_dirty = false;
        let thumbnail = Rect {
            x: 30,
            y: 16,
            cols: 8,
            rows: 5,
        };
        let layout = UiLayout {
            preview_area: ImageArea {
                x: 0,
                y: 0,
                cols: 30,
                rows: 24,
            },
            sidebar: Rect {
                x: 30,
                y: 0,
                cols: 10,
                rows: 24,
            },
            capture_button: None,
            shutter_area: None,
            mode_toggle: None,
            mode_pill_area: None,
            self_timer_toggle: None,
            self_timer_area: None,
            countdown_area: None,
            recording_timer_area: None,
            no_mic_area: None,
            thumbnail_area: None,
            thumbnail_button: Some(thumbnail),
        };
        for (event, layout, controls_locked) in [
            (InputEvent::Click { x: 34, y: 18 }, Some(layout), false),
            (InputEvent::OpenGallery, None, true),
            (InputEvent::OpenGallery, None, false),
        ] {
            let mut open_gallery_requested = false;
            tx.send(event).unwrap();
            assert!(!drain_input_events(
                &rx,
                layout,
                InputTargets {
                    capture_mode: &mut mode,
                    self_timer: &mut self_timer,
                    controls_locked,
                    capture_requested: &mut capture_requested,
                    open_gallery_requested: &mut open_gallery_requested,
                    chrome_dirty: &mut chrome_dirty,
                    layout_dirty: &mut layout_dirty,
                },
            ));
            assert_eq!(open_gallery_requested, !controls_locked);
            assert!(!capture_requested);
        }
    }

    #[test]
    fn gallery_input_combines_navigation_and_close_actions() {
        let (tx, rx) = mpsc::channel();
        let previous = Rect {
            x: 1,
            y: 8,
            cols: 5,
            rows: 3,
        };
        let next = Rect {
            x: 34,
            y: 8,
            cols: 5,
            rows: 3,
        };
        let close = Rect {
            x: 34,
            y: 1,
            cols: 5,
            rows: 3,
        };
        let layout = GalleryLayout {
            image_area: ImageArea {
                x: 0,
                y: 0,
                cols: 40,
                rows: 20,
            },
            previous_button: Some(previous),
            previous_area: None,
            next_button: Some(next),
            next_area: None,
            close_button: Some(close),
            close_area: None,
            delete_button: Some(Rect {
                x: 1,
                y: 1,
                cols: 5,
                rows: 3,
            }),
            delete_dialog_area: ImageArea {
                x: 5,
                y: 7,
                cols: 30,
                rows: 6,
            },
            counter_area: None,
            date_area: None,
        };
        let mut index = 1;
        let mut close_requested = false;
        let mut layout_dirty = false;
        tx.send(InputEvent::Navigate(GalleryNavigation::Step(-1)))
            .unwrap();
        tx.send(InputEvent::Click { x: 36, y: 9 }).unwrap();
        tx.send(InputEvent::Click { x: 36, y: 2 }).unwrap();
        tx.send(InputEvent::Resize).unwrap();

        assert!(!drain_gallery_input_events(
            &rx,
            Some(layout),
            GalleryInputTargets {
                index: &mut index,
                last_index: 2,
                close_requested: &mut close_requested,
                layout_dirty: &mut layout_dirty,
                delete_dialog: &mut None,
                delete_action: &mut None,
            },
        ));
        assert_eq!(index, 1);
        assert!(close_requested);
        assert!(layout_dirty);

        let mut delete_action = None;
        tx.send(InputEvent::Click { x: 2, y: 2 }).unwrap();
        tx.send(InputEvent::Confirm).unwrap();
        assert!(!drain_gallery_input_events(
            &rx,
            Some(layout),
            GalleryInputTargets {
                index: &mut index,
                last_index: 2,
                close_requested: &mut false,
                layout_dirty: &mut false,
                delete_dialog: &mut None,
                delete_action: &mut delete_action,
            },
        ));
        assert_eq!(
            delete_action,
            Some(GalleryDeleteAction::Open(GalleryDeleteMode::Trash))
        );
    }

    #[test]
    fn gallery_navigation_applies_jumps_in_order_and_stops_at_each_end() {
        use GalleryNavigation::{First, Last, Step};

        let (tx, rx) = mpsc::channel();
        let mut index = 15;
        for (events, expected) in [
            (&[Step(-GALLERY_PAGE_STEP)][..], 5),
            (&[First, Step(-1), Step(1)], 1),
            (&[Step(GALLERY_PAGE_STEP)], 11),
            (&[Last, Step(1), Step(-1)], 19),
            (&[Step(GALLERY_PAGE_STEP)], 20),
        ] {
            for &navigation in events {
                tx.send(InputEvent::Navigate(navigation)).unwrap();
            }
            assert!(!drain_gallery_input_events(
                &rx,
                None,
                GalleryInputTargets {
                    index: &mut index,
                    last_index: 20,
                    close_requested: &mut false,
                    layout_dirty: &mut false,
                    delete_dialog: &mut None,
                    delete_action: &mut None,
                },
            ));
            assert_eq!(index, expected);
        }
    }

    #[test]
    fn pending_delete_ignores_navigation_and_escape_cancels_confirmation() {
        let (tx, rx) = mpsc::channel();
        tx.send(InputEvent::Navigate(GalleryNavigation::Step(1)))
            .unwrap();
        tx.send(InputEvent::Close).unwrap();
        tx.send(InputEvent::Confirm).unwrap();

        let mut index = 1;
        let mut close_requested = false;
        let mut delete_action = None;
        assert!(!drain_gallery_input_events(
            &rx,
            None,
            GalleryInputTargets {
                index: &mut index,
                last_index: 2,
                close_requested: &mut close_requested,
                layout_dirty: &mut false,
                delete_dialog: &mut Some(GalleryDeleteDialog::Confirm(
                    GalleryDeleteMode::Permanent,
                    GalleryDirection::Left,
                )),
                delete_action: &mut delete_action,
            },
        ));
        assert_eq!(index, 1);
        assert_eq!(delete_action, Some(GalleryDeleteAction::Dismiss));
        assert!(!close_requested);
    }

    #[test]
    fn resizing_keeps_delete_confirmation_pending_for_the_new_layout() {
        let (tx, rx) = mpsc::channel();
        tx.send(InputEvent::Confirm).unwrap();
        tx.send(InputEvent::Resize).unwrap();
        tx.send(InputEvent::Confirm).unwrap();

        let mut layout_dirty = false;
        let original_dialog =
            GalleryDeleteDialog::Confirm(GalleryDeleteMode::Permanent, GalleryDirection::Left);
        let mut delete_dialog = Some(original_dialog);
        let mut delete_action = None;
        drain_gallery_input_events(
            &rx,
            None,
            GalleryInputTargets {
                index: &mut 1,
                last_index: 2,
                close_requested: &mut false,
                layout_dirty: &mut layout_dirty,
                delete_dialog: &mut delete_dialog,
                delete_action: &mut delete_action,
            },
        );
        assert!(layout_dirty);
        assert_eq!(delete_action, None);
        assert_eq!(delete_dialog, Some(original_dialog));
    }

    #[test]
    fn arrows_select_the_delete_dialog_button_and_enter_activates_it() {
        use GalleryDirection::{Left, Right};

        let (tx, rx) = mpsc::channel();
        let mode = GalleryDeleteMode::Trash;
        for (directions, selected, expected) in [
            (&[][..], Left, GalleryDeleteAction::Confirm(mode)),
            (&[Right][..], Right, GalleryDeleteAction::Dismiss),
            (&[Right, Left][..], Left, GalleryDeleteAction::Confirm(mode)),
        ] {
            let mut delete_dialog = Some(GalleryDeleteDialog::confirm(mode));
            let mut delete_action = None;
            let mut index = 1;
            for &direction in directions {
                tx.send(InputEvent::Horizontal(direction)).unwrap();
            }
            tx.send(InputEvent::Confirm).unwrap();
            assert!(!drain_gallery_input_events(
                &rx,
                None,
                GalleryInputTargets {
                    index: &mut index,
                    last_index: 2,
                    close_requested: &mut false,
                    layout_dirty: &mut false,
                    delete_dialog: &mut delete_dialog,
                    delete_action: &mut delete_action,
                },
            ));
            assert_eq!(
                delete_dialog,
                Some(GalleryDeleteDialog::Confirm(mode, selected))
            );
            assert_eq!(delete_action, Some(expected));
            assert_eq!(index, 1);
        }
    }
}
