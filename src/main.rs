mod alignment;
mod app;
mod bam;
mod event;
mod reference;
mod ui;

use std::collections::HashMap;
use std::io;
use std::panic;
use std::time::Duration;

use anyhow::{bail, Result};
use clap::Parser;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use app::App;
use bam::BamReader;
use event::{Event, EventHandler};

#[derive(Parser)]
#[command(name = "bam_viewer", about = "Terminal BAM file viewer")]
struct Cli {
    /// Path to the BAM file (must be indexed)
    bam: String,

    /// Path to the reference FASTA file (optional, enables mismatch detection)
    #[arg(short, long)]
    reference: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Open BAM
    let bam_reader = BamReader::open(&cli.bam)?;
    if bam_reader.chrom_names().is_empty() {
        bail!("BAM file has no reference sequences in header");
    }

    // Load reference if provided
    let ref_seqs = match &cli.reference {
        Some(path) => reference::load_fasta(path)?,
        None => HashMap::new(),
    };

    let mut app = App::new(bam_reader, ref_seqs);

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Panic hook to restore terminal
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = io::stdout().execute(LeaveAlternateScreen);
        original_hook(panic_info);
    }));

    // Event handler
    let events = EventHandler::new(Duration::from_millis(100));

    // Initial viewport width from terminal size
    let size = terminal.size()?;
    app.set_viewport_width(size.width as usize);

    // Main loop
    loop {
        if !app.running {
            break;
        }

        // Reload pileup if dirty
        if app.dirty {
            app.reload_pileup()?;
        }

        // Draw
        terminal.draw(|f| {
            ui::draw(f, &app);
        })?;

        // Handle events
        match events.next()? {
            Event::Key(key) => handle_key(&mut app, key),
            Event::Resize(w, _h) => {
                app.set_viewport_width(w as usize);
            }
            Event::Tick => {}
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) {
    // If goto input is active, handle input mode
    if let Some(ref mut input) = app.goto_input.clone() {
        match key.code {
            KeyCode::Enter => {
                if let Ok(pos) = input.parse::<usize>() {
                    app.goto_position(pos);
                }
                app.goto_input = None;
            }
            KeyCode::Esc => {
                app.goto_input = None;
            }
            KeyCode::Backspace => {
                let mut s = input.clone();
                s.pop();
                app.goto_input = Some(s);
            }
            KeyCode::Char(c) if c.is_ascii_digit() => {
                let mut s = input.clone();
                s.push(c);
                app.goto_input = Some(s);
            }
            _ => {}
        }
        return;
    }

    // If help is shown, any key closes it
    if app.show_help {
        match key.code {
            KeyCode::Char('?') | KeyCode::Esc | KeyCode::Char('q') => {
                app.show_help = false;
            }
            _ => {}
        }
        return;
    }

    match key.code {
        // Quit
        KeyCode::Char('q') => app.running = false,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.running = false;
        }

        // Horizontal scroll
        KeyCode::Left if key.modifiers.contains(KeyModifiers::SHIFT) => app.scroll_left(10),
        KeyCode::Right if key.modifiers.contains(KeyModifiers::SHIFT) => app.scroll_right(10),
        KeyCode::Char('h') | KeyCode::Left => app.scroll_left(1),
        KeyCode::Char('l') | KeyCode::Right => app.scroll_right(1),
        KeyCode::Char('H') => app.scroll_left(10),
        KeyCode::Char('L') => app.scroll_right(10),

        // Page scroll
        KeyCode::Char('f') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let w = app.viewport_width;
            app.scroll_right(w);
        }
        KeyCode::Char('b') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let w = app.viewport_width;
            app.scroll_left(w);
        }
        KeyCode::PageDown => {
            let w = app.viewport_width;
            app.scroll_right(w);
        }
        KeyCode::PageUp => {
            let w = app.viewport_width;
            app.scroll_left(w);
        }

        // Vertical scroll
        KeyCode::Char('j') | KeyCode::Down => app.scroll_down(1),
        KeyCode::Char('k') | KeyCode::Up => app.scroll_up(1),

        // Chromosome navigation
        KeyCode::Char('n') => app.next_chrom(),
        KeyCode::Char('p') => app.prev_chrom(),

        // Goto position
        KeyCode::Char('g') => {
            app.goto_input = Some(String::new());
        }

        // Help
        KeyCode::Char('?') => {
            app.show_help = !app.show_help;
        }

        _ => {}
    }
}
