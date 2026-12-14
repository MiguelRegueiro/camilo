use std::io::{self, Write};

use anyhow::{Context, Result};
use crossterm::{
    cursor::{Hide, Show},
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{
        Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode, window_size,
    },
};

use super::{
    env::{inside_tmux, looks_like_kitty},
    kitty_graphics::{clear_all_kitty_images, wrap_sequence_for_tmux},
};

const SET_CAMILO_VAR: &[u8] = b"\x1b]1337;SetUserVar=camilo=MQ==\x1b\\";
const CLEAR_CAMILO_VAR: &[u8] = b"\x1b]1337;SetUserVar=camilo\x1b\\";

pub(crate) struct TerminalGuard {
    kitty_var_active: bool,
    pub(crate) pixel_mouse: bool,
}

impl TerminalGuard {
    pub(crate) fn enter() -> Result<Self> {
        enable_raw_mode().context("failed to enable raw terminal mode")?;
        let mut guard = Self {
            kitty_var_active: false,
            pixel_mouse: false,
        };
        let mut stdout = io::stdout();
        // Send the notification before tmux switches to the alternate screen.
        if looks_like_kitty() {
            guard.kitty_var_active = true;
            write_kitty_var_sequence(&mut stdout, SET_CAMILO_VAR)
                .context("failed to mark the Camilo terminal session")?;
        }
        execute!(
            stdout,
            EnterAlternateScreen,
            Clear(ClearType::All),
            Hide,
            EnableMouseCapture
        )
        .context("failed to enter terminal preview mode")?;
        if looks_like_kitty()
            && !inside_tmux()
            && window_size().is_ok_and(|size| size.width > 0 && size.height > 0)
        {
            guard.pixel_mouse = true;
            stdout.write_all(b"\x1b[?1016h")?;
            stdout.flush()?;
        }
        Ok(guard)
    }
}

fn write_kitty_var_sequence(out: &mut impl Write, sequence: &[u8]) -> io::Result<()> {
    if inside_tmux() {
        let mut wrapped = Vec::with_capacity(sequence.len() + 16);
        wrap_sequence_for_tmux(sequence, &mut wrapped);
        out.write_all(&wrapped)?;
    } else {
        out.write_all(sequence)?;
    }
    out.flush()
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        if self.kitty_var_active {
            let _ = write_kitty_var_sequence(&mut stdout, CLEAR_CAMILO_VAR);
        }
        let _ = clear_all_kitty_images(&mut stdout);
        if self.pixel_mouse {
            let _ = stdout.write_all(b"\x1b[?1016l");
        }
        let _ = execute!(stdout, DisableMouseCapture, Show, LeaveAlternateScreen);
        let _ = stdout.flush();
        let _ = disable_raw_mode();
    }
}
