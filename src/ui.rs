use crate::app::{App, Topic};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph, Tabs, Wrap},
    Frame,
};

#[cfg(feature = "web")]
use crate::app::KeypadAction;

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    let is_compact = area.width < 85;

    #[cfg(feature = "web")]
    {
        app.keypad_rects.clear();
    }

    if is_compact {
        draw_mobile(f, app);
    } else {
        draw_widescreen(f, app);
    }
}

// ==========================================
// COMPACT PHONE LAYOUT (< 65 columns wide)
// ==========================================
fn draw_mobile(f: &mut Frame, app: &mut App) {
    #[cfg(feature = "web")]
    let constraints = vec![
        Constraint::Length(3),  // 0: Compact Topic Selector (< Topic >)
        Constraint::Length(2),  // 1: Compact Pressure Timer Bar
        Constraint::Length(6),  // 2: Flight Data
        Constraint::Length(5),  // 3: Question (line 1) + Visible Input (line 2)
        Constraint::Min(3),     // 4: Debrief
        Constraint::Length(1),  // 5: Footer
        Constraint::Length(11), // 6: Empty spacer so HTML #mobile-keypad doesn't cover UI
    ];

    #[cfg(not(feature = "web"))]
    let constraints = vec![
        Constraint::Length(3), // 0: Compact Topic Selector
        Constraint::Length(2), // 1: Compact Pressure Timer Bar
        Constraint::Length(6), // 2: Flight Data
        Constraint::Length(4), // 3: Question & Input
        Constraint::Min(3),    // 4: Debrief
        Constraint::Length(1), // 5: Footer
    ];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(f.area());

    // 0. Compact Header: [ ◀ ]  Topic (1/9) [MIX]  [ ▶ ]
    let nav_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![
            Constraint::Length(5),
            Constraint::Min(10),
            Constraint::Length(5),
        ])
        .split(chunks[0]);

    f.render_widget(
        Paragraph::new(" ◀ ")
            .alignment(Alignment::Center)
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .block(Block::default().borders(Borders::ALL)),
        nav_chunks[0],
    );

    let header_text = format!(
        "{} ({}/{}) [{}]",
        app.topic.label(),
        app.topic.index() + 1,
        Topic::ALL.len(),
        if app.mix_mode { "MIX" } else { "1x" }
    );

    f.render_widget(
        Paragraph::new(header_text)
            .alignment(Alignment::Center)
            .style(
                Style::default()
                    .fg(if app.mix_mode {
                        Color::Magenta
                    } else {
                        Color::Cyan
                    })
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" Streak: {} ", app.streak)),
            ),
        nav_chunks[1],
    );

    f.render_widget(
        Paragraph::new(" ▶ ")
            .alignment(Alignment::Center)
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .block(Block::default().borders(Borders::ALL)),
        nav_chunks[2],
    );

    #[cfg(feature = "web")]
    {
        app.keypad_rects
            .push((nav_chunks[0], KeypadAction::PrevTopic));
        app.keypad_rects
            .push((nav_chunks[1], KeypadAction::ToggleMix));
        app.keypad_rects
            .push((nav_chunks[2], KeypadAction::NextTopic));
    }

    // 1. Borderless Compact Timer Gauge (saves 2 rows!)
    let ratio = app.remaining_ratio();
    let timer_color = if app.feedback.is_some() {
        Color::DarkGray
    } else if ratio > 0.5 {
        Color::Green
    } else if ratio > 0.25 {
        Color::Yellow
    } else {
        Color::Red
    };
    let timer_label = if app.feedback.is_some() {
        "STOPPED".to_string()
    } else {
        format!("{:.1}s ({})", app.remaining_secs(), app.workload_label())
    };
    f.render_widget(
        Gauge::default()
            .gauge_style(Style::default().fg(timer_color))
            .ratio(ratio)
            .label(timer_label),
        chunks[1],
    );

    // 2. Flight Data (Full width, 4 data lines + 2 border lines = 6 rows)
    if app.topic == Topic::CloudTypes {
        let art_lines: Vec<Line> = app
            .scenario
            .instrument_art
            .iter()
            .map(|l| Line::from(Span::styled(l, Style::default().fg(Color::Yellow))))
            .collect();
        f.render_widget(
            Paragraph::new(art_lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" 1:Ci 2:Cs 3:As 4:Ac 5:Cu 6:Sc 7:St 8:Cb "),
            ),
            chunks[2],
        );
    } else {
        let data_lines: Vec<Line> = app
            .scenario
            .prompt_lines
            .iter()
            .map(|l| Line::from(Span::styled(l, Style::default().fg(Color::Green))))
            .collect();
        f.render_widget(
            Paragraph::new(data_lines).wrap(Wrap { trim: true }).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Flight Data "),
            ),
            chunks[2],
        );
    }

    // 3. Visible Input (Line 1) + Wrapped Question (Lines 2-3)
    let q_and_a = vec![
        Line::from(Span::styled(
            format!("> {}_", app.input),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            &app.scenario.question,
            Style::default().add_modifier(Modifier::BOLD),
        )),
    ];
    f.render_widget(
        Paragraph::new(q_and_a).wrap(Wrap { trim: true }).block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Pilot Entry [{}] ", app.input)),
        ),
        chunks[3],
    );

    // 4. Debrief & 5. Footer
    render_debrief(f, app, chunks[4]);
    render_footer(f, chunks[5]);
}

// ==========================================
// WIDESCREEN IPAD / DESKTOP LAYOUT
// ==========================================
fn draw_widescreen(f: &mut Frame, app: &mut App) {
    #[cfg(feature = "web")]
    let constraints = vec![
        Constraint::Length(3), // 0: Tabs
        Constraint::Length(3), // 1: Cockpit Pressure Timer
        Constraint::Length(7), // 2: Flight Data + ASCII Instrument
        Constraint::Length(4), // 3: Prompt & Input
        Constraint::Min(4),    // 4: Formula / Feedback
        Constraint::Length(1), // 5: Bottom Author Bar
        Constraint::Length(9), // 6: Spacer for touch tablets (ignored on desktop)
    ];

    #[cfg(not(feature = "web"))]
    let constraints = vec![
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(7),
        Constraint::Length(4),
        Constraint::Min(4),
        Constraint::Length(1),
    ];

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(constraints)
        .split(f.area());

    let mode_tag = if app.mix_mode {
        "MODE: CHECKRIDE MIX [M]"
    } else {
        "MODE: SINGLE TOPIC [M]"
    };

    const PAGE_SIZE: usize = 8;
    let active_idx = app.topic.index();
    let page = active_idx / PAGE_SIZE;
    let total_pages = Topic::ALL.len().div_ceil(PAGE_SIZE);
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(Topic::ALL.len());

    let page_titles: Vec<String> = Topic::ALL[start..end]
        .iter()
        .map(|t| t.to_string())
        .collect();

    let tabs = Tabs::new(page_titles)
        .block(Block::default().borders(Borders::ALL).title(format!(
            " AERO-DRILL | Streak: {} | {} | Page {}/{} | [TAB/←/→] Nav ",
            app.streak,
            mode_tag,
            page + 1,
            total_pages
        )))
        .select(active_idx - start)
        .highlight_style(
            Style::default()
                .fg(if app.mix_mode {
                    Color::Magenta
                } else {
                    Color::Cyan
                })
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, main_chunks[0]);

    render_timer_gauge(f, app, main_chunks[1]);

    let mid_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![Constraint::Percentage(52), Constraint::Percentage(48)])
        .split(main_chunks[2]);

    let data_lines: Vec<Line> = app
        .scenario
        .prompt_lines
        .iter()
        .map(|l| Line::from(Span::styled(l, Style::default().fg(Color::Green))))
        .collect();
    f.render_widget(
        Paragraph::new(data_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Flight Deck Data "),
        ),
        mid_chunks[0],
    );

    let art_lines: Vec<Line> = app
        .scenario
        .instrument_art
        .iter()
        .map(|l| Line::from(Span::styled(l, Style::default().fg(Color::Yellow))))
        .collect();
    f.render_widget(
        Paragraph::new(art_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(app.scenario.instrument_title),
        ),
        mid_chunks[1],
    );

    let input_text = vec![
        Line::from(Span::styled(
            &app.scenario.question,
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("> {}_", app.input)),
    ];
    f.render_widget(
        Paragraph::new(input_text).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Pilot Entry "),
        ),
        main_chunks[3],
    );

    render_debrief(f, app, main_chunks[4]);
    render_footer(f, main_chunks[5]);
}

// ==========================================
// SHARED SUB-WIDGETS
// ==========================================
fn render_timer_gauge(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let ratio = app.remaining_ratio();
    let timer_color = if app.study_mode {
        Color::Cyan
    } else if app.feedback.is_some() {
        Color::DarkGray
    } else if ratio > 0.5 {
        Color::Green
    } else if ratio > 0.25 {
        Color::Yellow
    } else {
        Color::Red
    };

    let timer_label = if app.study_mode {
        "STUDY MODE — UNTIMED [S]".to_string()
    } else if app.feedback.is_some() {
        "CLOCK STOPPED".to_string()
    } else {
        format!("{:.1}s remaining", app.remaining_secs())
    };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" ATC Window — {} ", app.workload_label())),
        )
        .gauge_style(Style::default().fg(timer_color))
        .ratio(ratio)
        .label(timer_label);
    f.render_widget(gauge, area);
}

fn render_debrief(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let (fb_text, fb_color) = match &app.feedback {
        Some((true, msg)) => (msg.as_str(), Color::Green),
        Some((false, msg)) => (msg.as_str(), Color::Red),
        None => (
            "Type your numeric answer and press [Enter] before time expires.",
            Color::DarkGray,
        ),
    };
    let feedback = Paragraph::new(fb_text)
        .style(Style::default().fg(fb_color))
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Instructor Debrief "),
        );
    f.render_widget(feedback, area);
}
fn render_footer(f: &mut Frame, area: ratatui::layout::Rect) {
    let footer = Paragraph::new(" written by Edward O'Callaghan 🐕 ")
        .style(Style::default().fg(Color::Black).bg(Color::DarkGray))
        .alignment(Alignment::Center);
    f.render_widget(footer, area);
}
