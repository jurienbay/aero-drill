use crate::app::{App, Topic};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph, Tabs, Wrap},
    Frame,
};

pub fn draw(f: &mut Frame, app: &App) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(vec![
            Constraint::Length(3), // 0: Tabs
            Constraint::Length(3), // 1: Cockpit Pressure Timer
            Constraint::Length(7), // 2: Flight Data + ASCII Instrument
            Constraint::Length(4), // 3: Prompt & Input
            Constraint::Min(4),    // 4: Formula / Feedback
            Constraint::Length(1), // 5: Bottom Author Bar
        ])
        .split(f.area());

    // 1. Top Navigation Tabs
    let mode_tag = if app.mix_mode {
        "MODE: CHECKRIDE MIX [M]"
    } else {
        "MODE: SINGLE TOPIC [M]"
    };

    let tabs = Tabs::new(Topic::titles())
        .block(Block::default().borders(Borders::ALL).title(format!(
            " AERO-DRILL | Streak: {} | {} | [TAB/←/→] Nav | [ESC] Quit ",
            app.streak, mode_tag
        )))
        .select(app.topic.index())
        .highlight_style(
            Style::default()
                .fg(if app.mix_mode { Color::Magenta } else { Color::Cyan })
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, main_chunks[0]);

    // 2. Cockpit Pressure Timer Gauge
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
        "CLOCK STOPPED".to_string()
    } else {
        format!("{:.1}s remaining", app.remaining_secs())
    };

    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(format!(
            " ATC Response Window — {} ",
            app.workload_label()
        )))
        .gauge_style(Style::default().fg(timer_color))
        .ratio(ratio)
        .label(timer_label);
    f.render_widget(gauge, main_chunks[1]);

    // 3. Split Middle Row: Left = Flight Data, Right = ASCII Instrument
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
    let flight_data = Paragraph::new(data_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Flight Deck Data "),
    );
    f.render_widget(flight_data, mid_chunks[0]);

    let art_lines: Vec<Line> = app
        .scenario
        .instrument_art
        .iter()
        .map(|l| Line::from(Span::styled(l, Style::default().fg(Color::Yellow))))
        .collect();
    let instrument_box = Paragraph::new(art_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(app.scenario.instrument_title),
    );
    f.render_widget(instrument_box, mid_chunks[1]);

    // 4. Question & Input Box
    let input_text = vec![
        Line::from(Span::styled(
            &app.scenario.question,
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("> {}_", app.input)),
    ];
    let input_box = Paragraph::new(input_text).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Pilot Entry "),
    );
    f.render_widget(input_box, main_chunks[3]);

    // 5. Feedback & Mental Math Rule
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
    f.render_widget(feedback, main_chunks[4]);

    // 6. Bottom Footer Bar
    let footer = Paragraph::new(" written by Edward O'Callaghan 🐕 ")
        .style(Style::default().fg(Color::Black).bg(Color::DarkGray))
        .alignment(Alignment::Center);
    f.render_widget(footer, main_chunks[5]);
}
