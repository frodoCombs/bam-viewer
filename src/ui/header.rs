use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chrom = app.current_chrom();
    let start = app.viewport_start;
    let end = app.viewport_end();

    let line = Line::from(vec![
        Span::styled(
            " BamView ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            format!("{}:{}-{}", chrom, format_number(start), format_number(end)),
            Style::default().fg(Color::White),
        ),
    ]);

    let header = Paragraph::new(line).style(Style::default().bg(Color::DarkGray));
    f.render_widget(header, area);
}

fn format_number(n: usize) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}
