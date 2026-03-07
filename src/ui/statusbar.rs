use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let chrom = app.current_chrom();
    let depth = app
        .pileup
        .as_ref()
        .map(|p| p.rows.len())
        .unwrap_or(0);

    let line1 = Line::from(vec![
        Span::styled(
            format!(" Chrom: {} ", chrom),
            Style::default().fg(Color::Cyan),
        ),
        Span::styled("| ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("Pos: {} ", app.viewport_start),
            Style::default().fg(Color::White),
        ),
        Span::styled("| ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("Depth: {} ", depth),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled("| ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!(
                "Chrom {}/{} ",
                app.chrom_idx + 1,
                app.num_chroms()
            ),
            Style::default().fg(Color::Green),
        ),
        Span::styled("| ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("Scroll: {} ", app.scroll_y),
            Style::default().fg(Color::White),
        ),
    ]);

    let chrom_len = app.current_chrom_len();
    let line2 = Line::from(vec![
        Span::styled(
            format!(" Length: {} ", chrom_len),
            Style::default().fg(Color::DarkGray),
        ),
        Span::styled("| ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!(
                "View: {}-{} ",
                app.viewport_start,
                app.viewport_end()
            ),
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let paragraph = Paragraph::new(vec![line1, line2])
        .style(Style::default().bg(Color::DarkGray));
    f.render_widget(paragraph, area);
}
