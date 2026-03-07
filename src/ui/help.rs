use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;

use crate::app::App;

pub fn draw_hint(f: &mut Frame, _app: &App, area: Rect) {
    let hint = Line::from(vec![
        Span::styled(" q", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" quit "),
        Span::styled("h/l", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" scroll "),
        Span::styled("j/k", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" up/down "),
        Span::styled("n/p", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" chrom "),
        Span::styled("g", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" goto "),
        Span::styled("?", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" help"),
    ]);

    let paragraph = Paragraph::new(hint).style(Style::default().fg(Color::DarkGray));
    f.render_widget(paragraph, area);
}

pub fn draw_overlay(f: &mut Frame) {
    let area = centered_rect(60, 70, f.area());

    f.render_widget(Clear, area);

    let help_text = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Navigation", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("  h / Left         Scroll left 1bp"),
        Line::from("  l / Right        Scroll right 1bp"),
        Line::from("  H / Shift+Left   Scroll left 10bp"),
        Line::from("  L / Shift+Right  Scroll right 10bp"),
        Line::from("  Ctrl+F / PgDn    Scroll right one screen"),
        Line::from("  Ctrl+B / PgUp    Scroll left one screen"),
        Line::from("  j / Down         Scroll reads down"),
        Line::from("  k / Up           Scroll reads up"),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Commands", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("  n                Next chromosome"),
        Line::from("  p                Previous chromosome"),
        Line::from("  g                Go to position"),
        Line::from("  ?                Toggle this help"),
        Line::from("  q / Ctrl+C       Quit"),
        Line::from(""),
    ];

    let block = Block::default()
        .title(" Help ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .style(Style::default().bg(Color::Black));

    let paragraph = Paragraph::new(help_text).block(block);
    f.render_widget(paragraph, area);
}

pub fn draw_goto_input(f: &mut Frame, app: &App) {
    let area = centered_rect(40, 10, f.area());
    f.render_widget(Clear, area);

    let input = app.goto_input.as_deref().unwrap_or("");
    let text = vec![
        Line::from(""),
        Line::from(vec![
            Span::raw("  Position: "),
            Span::styled(
                input,
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            ),
            Span::styled("_", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(""),
    ];

    let block = Block::default()
        .title(" Go to Position ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .style(Style::default().bg(Color::Black));

    let paragraph = Paragraph::new(text).block(block);
    f.render_widget(paragraph, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
