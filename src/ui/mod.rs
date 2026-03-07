mod header;
mod help;
mod pileup;
mod statusbar;

use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::Frame;

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),  // header
            Constraint::Min(3),    // pileup
            Constraint::Length(2), // statusbar
            Constraint::Length(1), // help hint
        ])
        .split(f.area());

    header::draw(f, app, chunks[0]);
    pileup::draw(f, app, chunks[1]);
    statusbar::draw(f, app, chunks[2]);
    help::draw_hint(f, app, chunks[3]);

    if app.show_help {
        help::draw_overlay(f);
    }

    if app.goto_input.is_some() {
        help::draw_goto_input(f, app);
    }
}
