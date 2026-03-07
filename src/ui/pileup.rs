use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::alignment::ref_base_style;
use crate::app::App;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let width = area.width as usize;
    let pileup = match &app.pileup {
        Some(p) => p,
        None => {
            let empty = Paragraph::new("No data loaded");
            f.render_widget(empty, area);
            return;
        }
    };

    let mut lines: Vec<Line> = Vec::new();
    let vp_start = app.viewport_start; // 1-based
    let display_width = width.min(app.viewport_width);

    // --- Ruler line ---
    let mut ruler_spans = Vec::new();
    for i in 0..display_width {
        let pos = vp_start + i; // 1-based position
        let c = if pos % 10 == 0 {
            '|'
        } else if pos % 5 == 0 {
            ':'
        } else {
            ' '
        };
        ruler_spans.push(Span::styled(
            c.to_string(),
            Style::default().fg(Color::DarkGray),
        ));
    }
    lines.push(Line::from(ruler_spans));

    // --- Position number line ---
    let mut pos_line = vec![' '; display_width];
    for i in 0..display_width {
        let pos = vp_start + i;
        if pos % 10 == 0 {
            let label = pos.to_string();
            let start_col = if label.len() <= i {
                i - label.len() + 1
            } else {
                i
            };
            for (j, ch) in label.chars().enumerate() {
                let col = start_col + j;
                if col < display_width {
                    pos_line[col] = ch;
                }
            }
        }
    }
    let pos_spans: Vec<Span> = pos_line
        .iter()
        .map(|c| Span::styled(c.to_string(), Style::default().fg(Color::DarkGray)))
        .collect();
    lines.push(Line::from(pos_spans));

    // --- Reference sequence line ---
    if let Some(ref_seq) = &pileup.ref_sequence {
        let mut ref_spans = Vec::new();
        for i in 0..display_width {
            if let Some(&base) = ref_seq.get(i) {
                ref_spans.push(Span::styled(
                    (base as char).to_string(),
                    ref_base_style(base),
                ));
            } else {
                ref_spans.push(Span::raw(" "));
            }
        }
        lines.push(Line::from(ref_spans));
    } else {
        lines.push(Line::from(Span::styled(
            " ".repeat(display_width),
            Style::default(),
        )));
    }

    // --- Read rows ---
    let _available_rows = area.height as usize - lines.len();
    let start_row = app.scroll_y;

    for row_idx in start_row..pileup.rows.len() {
        if lines.len() >= area.height as usize {
            break;
        }

        let entry = &pileup.rows[row_idx];
        let mut row_spans = Vec::new();

        // The read's ref_start is 1-based
        let read_offset_in_viewport = if entry.ref_start >= vp_start {
            entry.ref_start - vp_start
        } else {
            0
        };

        // How many bases to skip from the beginning of the read
        // if the read starts before the viewport
        let bases_skip = if vp_start > entry.ref_start {
            vp_start - entry.ref_start
        } else {
            0
        };

        for i in 0..display_width {
            if i < read_offset_in_viewport {
                // Before the read starts
                row_spans.push(Span::raw(" "));
            } else {
                let base_idx = (i - read_offset_in_viewport) + bases_skip;
                if base_idx < entry.bases.len() {
                    let base = &entry.bases[base_idx];
                    let ch = base.display_char(entry.is_reverse);
                    let style = base.style(entry.is_reverse);
                    row_spans.push(Span::styled(ch.to_string(), style));
                } else {
                    row_spans.push(Span::raw(" "));
                }
            }
        }

        lines.push(Line::from(row_spans));
    }

    // Fill remaining space
    while lines.len() < area.height as usize {
        lines.push(Line::from(""));
    }

    let paragraph = Paragraph::new(lines);
    f.render_widget(paragraph, area);
}
