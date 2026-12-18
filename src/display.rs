use crate::frames::AnimatedFrames;
use crate::presets::Layout;
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    terminal,
};
use std::io::{self, stdout};
use tokio::time::{Duration as TokioDuration, sleep};
use tokio::sync::broadcast;
use std::time::Duration;
use vcts_ttylib::output::Renderer;
use vcts_ttylib::session::{self, crossterm_backend, Session, SessionOptions};
use vcts_ttylib::{Attrs, Color, ColorMode, FrameBuffer};

pub fn create_speech_bubble_with_tail(text: &str, max_width: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut lines = Vec::new();
    let mut current_line = String::new();
    
    for word in words {
        if current_line.is_empty() {
            current_line = word.to_string();
        } else if current_line.len() + word.len() < max_width {
            current_line.push(' ');
            current_line.push_str(word);
        } else {
            lines.push(current_line);
            current_line = word.to_string();
        }
    }
    
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    
    if lines.is_empty() {
        lines.push(String::new());
    }
    
    let bubble_width = lines.iter().map(|line| line.len()).max().unwrap_or(0).max(1);
    let mut bubble = Vec::new();
    
    // Top border
    bubble.push(format!("┌{}┐", "─".repeat(bubble_width + 2)));
    
    // Content lines
    for line in &lines {
        bubble.push(format!("│ {line:<bubble_width$} │"));
    }
    
    // Bottom border
    bubble.push(format!("└{}┘", "─".repeat(bubble_width + 2)));
    
    // Add tail pointing to Yi Sang (left side) using / characters
    // Add connecting lines with / pointing toward Yi Sang
    bubble.push("   /".to_string());
    bubble.push("  /".to_string());
    bubble.push(" /".to_string());
    
    bubble
}

pub fn check_terminal_size(layout: &Layout) -> io::Result<bool> {
    let (width, height) = terminal::size()?;
    Ok(width >= layout.min_term_width && height >= layout.min_term_height)
}

/// Where each line of one frame (and the optional bubble) is drawn, as
/// `(column, row, text)`, in drawing order.
pub fn compose<'a>(
    frame_lines: &[&'a str],
    bubble: Option<&'a [String]>,
    layout: &Layout,
    term_width: u16,
    term_height: u16,
) -> Vec<(u16, u16, &'a str)> {
    let total_width = if let Some(bubble) = bubble {
        let bubble_width = bubble.iter().map(|line| line.len()).max().unwrap_or(0) as u16;
        layout.anim_width + bubble_width + 2 // 2 for spacing
    } else {
        layout.anim_width
    };
    let total_height = layout.anim_height;

    let start_x = (term_width.saturating_sub(total_width)) / 2;
    let start_y = (term_height.saturating_sub(total_height)) / 2;

    let mut out = Vec::with_capacity(frame_lines.len() + bubble.map_or(0, |b| b.len()));
    for (i, line) in frame_lines.iter().enumerate() {
        out.push((start_x, start_y + i as u16, *line));
    }
    if let Some(bubble) = bubble {
        let bubble_start_x = start_x + layout.anim_width + 2;
        let bubble_start_y =
            start_y + (layout.anim_height.saturating_sub(bubble.len() as u16)) / 2;
        for (i, line) in bubble.iter().enumerate() {
            out.push((bubble_start_x, bubble_start_y + i as u16, line.as_str()));
        }
    }
    out
}

/// The terminal modes in effect while animating; restored on drop, and by
/// the panic hook installed in [`setup_terminal`].
pub type TerminalSession = Session<crossterm_backend::CrosstermBackend>;

pub fn setup_terminal() -> io::Result<TerminalSession> {
    session::install_panic_hook(crossterm_backend::restore_if_active);
    crossterm_backend::enter(SessionOptions::fullscreen())
}

pub fn cleanup_terminal(mut session: TerminalSession) -> io::Result<()> {
    session.restore()
}

/// The frame being drawn and the renderer that sends only the cells that
/// changed since the previous frame (one write per frame, no clear).
pub struct Screen {
    fb: FrameBuffer,
    renderer: Renderer,
}

impl Screen {
    pub fn new() -> Screen {
        Screen { fb: FrameBuffer::new(0, 0), renderer: Renderer::new(ColorMode::detect()) }
    }

    /// Lay out one frame for a `width` x `height` terminal, as the terminal
    /// would show it after clearing and printing each placed line.
    pub fn draw(&mut self, placed: &[(u16, u16, &str)], width: u16, height: u16) {
        if self.fb.size() != (width, height) {
            self.fb.resize(width, height);
        }
        self.fb.clear();
        for &(x, y, line) in placed {
            put_line(&mut self.fb, x, y, line);
        }
    }

    pub fn present(&mut self) -> io::Result<()> {
        self.renderer.present(&self.fb, &mut stdout()).map(|_| ())
    }

    #[cfg(test)]
    fn text(&self) -> String {
        self.fb.to_text()
    }
}

impl Default for Screen {
    fn default() -> Screen {
        Screen::new()
    }
}

/// Print `line` at `(x, y)`. A tab moves to the next multiple of 8 columns
/// without drawing, like a terminal's default tab stops; text past the right
/// edge is cut off.
fn put_line(fb: &mut FrameBuffer, x: u16, y: u16, line: &str) {
    let mut col = i32::from(x);
    for (i, part) in line.split('\t').enumerate() {
        if i > 0 {
            col = (col / 8 + 1) * 8;
            col = col.min(i32::from(fb.width().saturating_sub(1)));
        }
        col = fb.put_str(col, i32::from(y), part, Color::Default, Color::Default, Attrs::NONE);
    }
}

pub fn spawn_exit_listener(exit_tx: broadcast::Sender<()>) {
    tokio::spawn(async move {
        loop {
            if let Ok(true) = tokio::task::spawn_blocking(|| {
                if event::poll(Duration::from_millis(10)).unwrap_or(false) {
                    if let Ok(Event::Key(key_event)) = event::read() {
                        match key_event.code {
                            KeyCode::Char('q') => return true,
                            KeyCode::Esc => return true,
                            KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => return true,
                            _ => {}
                        }
                    }
                }
                false
            }).await {
                let _ = exit_tx.send(());
                break;
            }
                         sleep(TokioDuration::from_millis(10)).await;
        }
    });
}

pub async fn display_animation_once(
    frames: &AnimatedFrames,
    layout: &Layout,
    text: Option<&str>,
    screen: &mut Screen,
    mut exit_rx: broadcast::Receiver<()>
) -> io::Result<bool> {
    let bubble = text.map(|t| create_speech_bubble_with_tail(t, layout.bubble_max_width));

    for (current_frame, interval) in frames.iter() {
        // Check for exit signal at the start of each frame
        if exit_rx.try_recv().is_ok() {
            return Ok(true); // Exit requested
        }

        // Read the size every frame so a resized terminal is laid out again.
        let (term_width, term_height) = terminal::size()?;
        let placed = compose(&current_frame.lines, bubble.as_deref(), layout, term_width, term_height);
        screen.draw(&placed, term_width, term_height);
        screen.present()?;

        // Use tokio::select! to wait for either frame duration or exit signal
        let frame_duration = TokioDuration::from_millis(interval);

        tokio::select! {
            _ = sleep(frame_duration) => {
                // Frame duration completed, continue to next frame
            }
            _ = exit_rx.recv() => {
                return Ok(true); // Exit requested
            }
        }
    }

    Ok(false) // No exit requested
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::{self, DEFAULT_LAYOUT};
    use std::path::Path;

    /// Draw every frame of a `say` cycle into a character grid of the given
    /// terminal size, the way the real loop does after clearing the screen.
    fn render_cycle(dir: &str, text: Option<&str>, w: u16, h: u16) -> String {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
        let resolved = presets::resolve_dir(&dir).unwrap();
        let layout = resolved.layout;
        let bubble = text.map(|t| create_speech_bubble_with_tail(t, layout.bubble_max_width));
        let mut out = String::new();
        for (n, (frame, interval)) in resolved.frames.iter().enumerate() {
            let mut grid = vec![vec![' '; w as usize]; h as usize];
            for (x, y, line) in compose(&frame.lines, bubble.as_deref(), &layout, w, h) {
                for (i, c) in line.chars().enumerate() {
                    if let Some(cell) = grid.get_mut(y as usize).and_then(|r| r.get_mut(x as usize + i)) {
                        *cell = c;
                    }
                }
            }
            out.push_str(&format!("--- frame {n} ({interval} ms) ---\n"));
            for row in grid {
                out.push_str(row.iter().collect::<String>().trim_end());
                out.push('\n');
            }
        }
        out
    }

    fn golden(name: &str, actual: &str) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name);
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, actual).unwrap();
        }
        let expected = std::fs::read_to_string(&path).unwrap();
        assert_eq!(actual, expected, "golden {name} differs (UPDATE_GOLDEN=1 to regenerate)");
    }

    #[test]
    fn say_golden_tiny() {
        golden("say_tiny.txt", &render_cycle("tests/fixtures/tiny", Some("hello there, this text wraps inside the bubble"), 60, 12));
    }

    #[test]
    fn animate_golden_tiny() {
        golden("animate_tiny.txt", &render_cycle("tests/fixtures/tiny", None, 30, 8));
    }

    /// The same cycle drawn through the frame buffer that is sent to the
    /// terminal, in the golden-file format.
    fn render_cycle_screen(dir: &str, text: Option<&str>, w: u16, h: u16) -> String {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
        let resolved = presets::resolve_dir(&dir).unwrap();
        let layout = resolved.layout;
        let bubble = text.map(|t| create_speech_bubble_with_tail(t, layout.bubble_max_width));
        let mut screen = Screen::new();
        let mut out = String::new();
        for (n, (frame, interval)) in resolved.frames.iter().enumerate() {
            screen.draw(&compose(&frame.lines, bubble.as_deref(), &layout, w, h), w, h);
            out.push_str(&format!("--- frame {n} ({interval} ms) ---\n"));
            for row in screen.text().lines() {
                out.push_str(row.trim_end());
                out.push('\n');
            }
        }
        out
    }

    #[test]
    fn screen_matches_goldens() {
        let text = "hello there, this text wraps inside the bubble";
        golden("say_tiny.txt", &render_cycle_screen("tests/fixtures/tiny", Some(text), 60, 12));
        golden("animate_tiny.txt", &render_cycle_screen("tests/fixtures/tiny", None, 30, 8));
    }

    #[test]
    fn screen_draws_wide_text_tabs_and_clips() {
        let mut screen = Screen::new();
        // Korean text is two columns per syllable; a tab advances to column 8
        // (or the last column) without drawing; text past the edge is cut.
        screen.draw(&[(0, 0, "가나 x"), (1, 1, "a\tb"), (6, 2, "abcdef"), (0, 3, "\t\tz")], 10, 4);
        assert_eq!(screen.text(), "가나 x    \n a      b \n      abcd\n         z\n");
        // A smaller frame afterwards leaves nothing of the previous one.
        screen.draw(&[(0, 0, "q")], 4, 2);
        assert_eq!(screen.text(), "q   \n    \n");
    }

    #[test]
    fn speech_bubble_shape() {
        assert_eq!(
            create_speech_bubble_with_tail("hi there", 30),
            ["┌──────────┐", "│ hi there │", "└──────────┘", "   /", "  /", " /"]
        );
        assert_eq!(create_speech_bubble_with_tail("", 30)[1], "│   │");
        let wrapped = create_speech_bubble_with_tail("aaaa bbbb cccc", 9);
        assert_eq!(&wrapped[1..4], ["│ aaaa bbbb │", "│ cccc      │", "└───────────┘"]);
    }

    #[test]
    fn compose_matches_original_constants() {
        // 72x30 terminal, original 64x29 layout, no bubble: drawn at (4, 0).
        let lines = ["a", "b"];
        let placed = compose(&lines, None, &DEFAULT_LAYOUT, 72, 30);
        assert_eq!(placed, vec![(4, 0, "a"), (4, 1, "b")]);
        // The bubble width is measured in bytes (as it always has been), so the
        // 12-column box counts as 36: total 64 + 36 + 2 = 102 in a 120x40 terminal.
        let bubble = create_speech_bubble_with_tail("hi there", 30);
        let placed = compose(&lines, Some(&bubble), &DEFAULT_LAYOUT, 120, 40);
        assert_eq!(placed[0], (9, 5, "a"));
        assert_eq!(placed[2], (9 + 64 + 2, 5 + (29 - 6) / 2, bubble[0].as_str()));
    }
}
