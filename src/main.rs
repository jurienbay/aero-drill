mod app;
mod drills;
mod instruments;
mod ui;

use app::App;

// ==========================================
// 1. NATIVE TERMINAL ENTRYPOINT (Crossterm)
// ==========================================
#[cfg(feature = "native")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use crossterm::{
        event::{self, Event, KeyCode, KeyEventKind},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    };
    use ratatui::{backend::CrosstermBackend, Terminal};
    use std::{io, time::Duration};

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    loop {
        app.tick();
        terminal.draw(|f| ui::draw(f, &mut app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Esc => break,
                    KeyCode::Tab | KeyCode::Right => app.switch_topic(app.topic.next()),
                    KeyCode::BackTab | KeyCode::Left => app.switch_topic(app.topic.prev()),
                    KeyCode::Char('m') | KeyCode::Char('M') => app.toggle_mix_mode(),
                    KeyCode::Char(c) if c.is_ascii_digit() || c == '-' => {
                        if app.feedback.is_none() {
                            app.input.push(c);
                        }
                    }
                    KeyCode::Backspace => {
                        if app.feedback.is_none() {
                            app.input.pop();
                        }
                    }
                    KeyCode::Enter => {
                        if app.feedback.is_some() {
                            app.next_question();
                        } else if !app.input.is_empty() {
                            app.submit();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

// ==========================================
// 2. WASM / IPAD SAFARI ENTRYPOINT (Ratzilla)
// ==========================================
#[cfg(feature = "web")]
fn main() -> std::io::Result<()> {
    use app::{KeypadAction, Topic};
    use ratatui::Terminal;
    use ratzilla::{
        event::{KeyCode, MouseButton, MouseEventKind},
        DomBackend, WebRenderer,
    };
    use std::{cell::RefCell, rc::Rc};

    let app = Rc::new(RefCell::new(App::new()));
    app.borrow_mut().switch_topic(Topic::OneInSixty);

    let backend = DomBackend::new()?;
    let mut terminal = Terminal::new(backend)?;

    // Keyboard Input
    let _ = terminal.on_key_event({
        let app = app.clone();
        move |key_event| {
            let mut app = app.borrow_mut();
            match key_event.code {
                KeyCode::Tab | KeyCode::Right => {
                    let next = app.topic.next();
                    app.switch_topic(next);
                }
                KeyCode::Left => {
                    let prev = app.topic.prev();
                    app.switch_topic(prev);
                }
                KeyCode::Char('m') | KeyCode::Char('M') => app.toggle_mix_mode(),
                KeyCode::Char(c) if c.is_ascii_digit() || c == '-' => {
                    if app.feedback.is_none() {
                        app.input.push(c);
                    }
                }
                KeyCode::Backspace => {
                    if app.feedback.is_none() {
                        app.input.pop();
                    }
                }
                KeyCode::Enter => {
                    if app.feedback.is_some() {
                        app.next_question();
                    } else if !app.input.is_empty() {
                        app.submit();
                    }
                }
                _ => {}
            }
        }
    });

    // Mouse & Touch Tap Input
    let _ = terminal.on_mouse_event({
        let app = app.clone();
        move |mouse_event| {
            if mouse_event.kind != MouseEventKind::ButtonDown(MouseButton::Left) {
                return;
            }
            let mut app = app.borrow_mut();
            let col = mouse_event.col;
            let row = mouse_event.row;

            // 1. Check On-Screen Keypad & Mobile Nav Hitboxes
            let mut hit_action = None;
            for (rect, action) in &app.keypad_rects {
                if col >= rect.x
                    && col < rect.x + rect.width
                    && row >= rect.y
                    && row < rect.y + rect.height
                {
                    hit_action = Some(*action);
                    break;
                }
            }

            if let Some(action) = hit_action {
                match action {
                    KeypadAction::Digit(c) => {
                        if app.feedback.is_none() {
                            app.input.push(c);
                        }
                    }
                    KeypadAction::Minus => {
                        if app.feedback.is_none() && app.input.is_empty() {
                            app.input.push('-');
                        }
                    }
                    KeypadAction::Backspace => {
                        if app.feedback.is_none() {
                            app.input.pop();
                        }
                    }
                    KeypadAction::Enter => {
                        if app.feedback.is_some() {
                            app.next_question();
                        } else if !app.input.is_empty() {
                            app.submit();
                        }
                    }
                    KeypadAction::PrevTopic => {
                        let prev = app.topic.prev();
                        app.switch_topic(prev);
                    }
                    KeypadAction::NextTopic => {
                        let next = app.topic.next();
                        app.switch_topic(next);
                    }
                    KeypadAction::ToggleMix => {
                        app.toggle_mix_mode();
                    }
                }
                return;
            }

            // 2. Widescreen Row 1: Top border title -> Toggle Checkride Mix Mode
            if row == 1 {
                app.toggle_mix_mode();
                return;
            }

            // 3. Widescreen Row 2: Tab labels row -> Jump directly to clicked tab
            if row == 2 && col >= 2 {
                let titles = Topic::titles();
                let mut cursor_x: u16 = 2; // 1 for outer margin + 1 for left border
                for (idx, title) in titles.iter().enumerate() {
                    let width = title.chars().count() as u16;
                    if col >= cursor_x && col < cursor_x + width {
                        let selected = match idx {
                            0 => Topic::OneInSixty,
                            1 => Topic::Crosswind,
                            2 => Topic::DensityAlt,
                            3 => Topic::Tod,
                            4 => Topic::Fuel,
                            5 => Topic::Tsd,
                            6 => Topic::Tas,
                            7 => Topic::CloudBase,
                            _ => Topic::Drift,
                        };
                        app.switch_topic(selected);
                        return;
                    }
                    // +1 for the "|" divider between tabs in ratatui Tabs widget
                    cursor_x += width + 1;
                }
            }

            // Tap lower area after answering to advance to next question
            if row >= 12 && app.feedback.is_some() {
                app.next_question();
            }
        }
    });

    // Browser Animation Frame Render Loop
    terminal.draw_web(move |f| {
        let mut app = app.borrow_mut();
        app.tick();
        ui::draw(f, &mut app);
    });

    Ok(())
}
