//! The `Block` component.
//! 
//! Here I define the main component of this game, the `Block`.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::WidgetRef,
};

use crate::color_list::COLOR_LIST;

/// The struct implementation of `Block` component.
/// 
/// `Block` is a rectangle in the game that can be controlled by the player. Size of a block is defined by `start` and `end` 
/// tuple, which describe the top-left and bottom-right coordinate of the block. The move direction 
/// is defined by `direction`, `1` if block moves to the right and `-1` if moves to the left. A block also has 
/// its own color (defined by `color`), which will be determined at the first time a block is created. Block's color will be determined 
/// randomly.
/// 
/// As you can see, `GameBlock` is used for struct's name instead of `Block` in the actual implementation. 
/// This is to avoid name conflict with `Block` from Ratatui. If you read this game documentation 
/// and found term `Block`, it refers to `GameBlock`.
#[derive(Debug, Clone, Copy)]
pub struct GameBlock {
    /// The top-left coordinate of the block.
    start: (u16, u16),

    /// The bottom-right coordinate of the block.
    end: (u16, u16),

    /// The move direction of the block.
    direction: i16,

    /// The color of the block.
    color: Color,
}

impl GameBlock {
    /// A constructor. Return a new block.
    /// 
    /// The `start` and `end` coordinate for the block is provided via method's parameter. So, you must 
    /// explicitly define those coordinates everytime you create a new block. The `direction` is set to `1` 
    /// by default, it means a new block always move to the right. The block's `color` will be determined randomly 
    /// using `COLOR_LIST` array, which contains all available colors.
    pub fn new(start: (u16, u16), end: (u16, u16)) -> Self {
        let color_index = fastrand::usize(..COLOR_LIST.len());
        let color = COLOR_LIST[color_index];

        GameBlock {
            start,
            end,
            direction: 1,
            color,
        }
    }

    /// A method to move a block one character to its direction.
    /// 
    /// Everytime this method is called, it will move the block one character to its direction. If 
    /// a block is touching the board edges, it will invert its direction, so it will never go outside 
    /// of the board.
    pub fn shift(&mut self, board_width: u16) {
        let start_x = self.start.0;
        let end_x = self.end.0;
        let direction = self.direction;

        if (start_x == 0 && direction == -1) || (end_x == board_width - 1 && direction == 1) {
            self.direction *= -1;
        }

        self.start.0 = (start_x as i16 + self.direction) as u16;
        self.end.0 = (end_x as i16 + self.direction) as u16;
    }

    /// A method to get value of `start`coordinate
    pub fn start(&self) -> (u16, u16) {
        self.start
    }

    /// A method to get value of `end`coordinate
    pub fn end(&self) -> (u16, u16) {
        self.end
    }

    /// A method to get mutable reference to the `start`coordinate
    pub fn start_mut(&mut self) -> &mut (u16, u16) {
        &mut self.start
    }

    /// A method to get mutable reference to the `end`coordinate
    pub fn end_mut(&mut self) -> &mut (u16, u16) {
        &mut self.start
    }
}

impl WidgetRef for GameBlock {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        let (start_x, start_y) = self.start;
        let (end_x, end_y) = self.end;

        let style = Style::new().bg(self.color);

        for x in start_x..=end_x {
            for y in start_y..=end_y {
                buf.set_string(area.x + x, area.y + y, " ", style);
            }
        }
    }
}
