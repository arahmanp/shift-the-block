//! # Shift the Block!
//! 
//! This is a game where you need to place blocks to create a tower of blocks as high as possible! 
//! But it's not as easy as you think, the block moves faster everytime you placed a block! 
//! In other words, higher tower you made, harder for you to place new block. Beat this game if 
//! you're a Pro 😏.
//! 
//! This is a terminal-based game, so the game run entirely in your terminal! No GUI at all. So it 
//! becomes very lightweight even the oldest computer can run this game, I guarantee it! Especially 
//! this game is built 100% in Rust, make it much safer and faster.
//! 
//! This game is built by an unexperienced, noob, and boring programmer, Andhika Rahman, in his 
//! free time. He built this game mainly to improve his Rust programming skill (yes, he's still learning now). 
//! So, you may find bugs or feel bad experience in this game. But don't worry! Just send your feedback 
//! and he will (probably, mostly won't) fix all of them.
//! 
//! Oh ya, last note, since this is basically a learning project, **I don't use AI at all in this project.** 
//! I want to improve my programming skill, not my prompting skill.
//! 
//! Happy playing!!

use std::{io, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute, terminal,
};
use ratatui::{Terminal, backend::CrosstermBackend, widgets::Paragraph};

mod color_list;
mod block;
mod board;
mod player;
mod game;

fn main() -> io::Result<()> {
    terminal::enable_raw_mode()?;

    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|frame| {
            let area = frame.area();

            let widget = Paragraph::new("Hello, world!");

            frame.render_widget(widget, area);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(k) = event::read()?
                && k.kind == KeyEventKind::Press
                && k.code == KeyCode::Char('q')
            {
                break;
            }
        }
    }

    terminal::disable_raw_mode()?;

    execute!(terminal.backend_mut(), terminal::LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
