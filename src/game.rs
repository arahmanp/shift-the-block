use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame,
    layout::Constraint,
    widgets::{Block, BorderType, WidgetRef},
};

use crate::{board::Board, player::Player};

const BOARD_WIDTH: u16 = 40;
const BOARD_HEIGHT: u16 = 32;

pub struct Game {
    board: Board,
    player: Player,
    frame_delay: u64,
    is_running: bool,
}

impl Game {
    pub fn init() -> Self {
        Game {
            board: Board::new(BOARD_WIDTH, BOARD_HEIGHT),
            player: Player::new(),
            frame_delay: 512,
            is_running: true,
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn frame_delay(&self) -> u64 {
        self.frame_delay
    }

    pub fn update_state(&mut self) {
        self.board.shift_block();
    }

    pub fn handle_event(&mut self, event: Event) {
        if let Event::Key(k) = event
            && k.kind == KeyEventKind::Press
        {
            match k.code {
                KeyCode::Char('q') => self.is_running = false,
                KeyCode::Enter => {
                    self.board.place_block();
                    self.frame_delay /= 2;
                }
                _ => {}
            }
        }
    }

    pub fn ui(&self, frame: &mut Frame) {
        let area = frame
            .area()
            .centered_vertically(Constraint::Length(BOARD_HEIGHT + 2))
            .centered_horizontally(Constraint::Length(BOARD_WIDTH + 2));

        let block = Block::bordered().border_type(BorderType::Rounded);
        let inner_area = block.inner(area);

        frame.render_widget(block, area);
        self.board.render_ref(inner_area, frame.buffer_mut());
    }
}
