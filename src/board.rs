//! The `Board` component.
//!
//! Here I implement the `Board` component.

use std::cmp;

use ratatui::{buffer::Buffer, layout::Rect, widgets::WidgetRef};

use crate::block::GameBlock;

/// A fixed value that will be used for all blocks' height.
const BLOCK_HEIGHT: u16 = 2;

/// The struct implementation of `Board` component.
///
/// `Board` is a component that contains all blocks in the game. It has fixed width and height, and cannot be changed from
/// inside the game. `Board` also has a vector that contains all blocks (`Vec<GameBlock>`).
pub struct Board {
    /// Width of the board.
    width: u16,

    /// Height of the board.
    height: u16,

    /// A vector that contains all blocks.
    blocks: Vec<GameBlock>,
}

impl Board {
    /// A constructor. Return a new board.
    ///
    /// It returns a new board with width and height provided by the parameter. It also creates the first
    /// block with width equal to board width divided by 2 and height defined by `BLOCK_HEIGHT`, and
    /// places it to the bottom of the board.
    pub fn new(width: u16, height: u16) -> Self {
        let mut blocks: Vec<GameBlock> = Vec::new();
        let first_block = GameBlock::new((0, height - BLOCK_HEIGHT), (width / 2 - 1, height - 1));

        blocks.push(first_block);

        Board {
            width,
            height,
            blocks,
        }
    }

    /// A method to do shift operation to the most top block.
    pub fn shift_block(&mut self) {
        self.blocks.last_mut().unwrap().shift(self.width);
    }

    /// A method to do block placement operation. Returns the penalty of this operation.
    ///
    /// There are 3 possibilities of placement operation:
    /// - **If there is only 1 block in the board:** Returns `penalty = 0.0`.
    /// - **If there are 2 or more blocks, and the most top block intersects with block below it:**
    /// Returns `penalty = Loss / len(B)`, where `len(B)` is the width of the most top block and
    /// `Loss = len(B) - len(intersection)`.
    /// - **If there are 2 or more blocks, and the most top block doesn't intersect with block below it:**
    /// Returns `penalty = 1.0` and player is lost.
    ///
    /// If penalty is not 1.0 (aka. player is not lost), the part of the most top block which is outside the
    /// intersection will be erased, and the new block will be created with width equal to the intersection length.
    pub fn place_block(&mut self) -> f64 {
        if self.blocks.len() == 1 {
            let current_block = self.blocks.last().unwrap();

            let new_block = GameBlock::new(
                (0, current_block.start().1 + BLOCK_HEIGHT),
                (current_block.end().0, current_block.end().1 + BLOCK_HEIGHT),
            );

            self.blocks.push(new_block);
            
            return 0.0;
        }

        let current_block = self.blocks.last().unwrap();
        let prev_block = self.blocks.iter().rev().nth(1).unwrap();

        let (start_current_block, end_current_block) =
            (current_block.start().0, current_block.end().0);
        let (start_prev_block, end_prev_block) = (prev_block.start().0, prev_block.end().0);

        let left = cmp::max(start_current_block, start_prev_block);
        let right = cmp::min(end_current_block, end_prev_block);

        if right < left {
            return 1.0;
        }

        let current_block_len = end_current_block - start_current_block + 1;
        let intersection_len = right - left + 1;
        let loss = current_block_len - intersection_len;
        let penalty = loss as f64 / current_block_len as f64;

        let current_block = self.blocks.last_mut().unwrap();

        current_block.start_mut().0 = left;
        current_block.end_mut().0 = right;

        let new_block = GameBlock::new(
            (0, current_block.start().1 + BLOCK_HEIGHT),
            (intersection_len - 1, current_block.end().1 + BLOCK_HEIGHT),
        );

        self.blocks.push(new_block);

        penalty
    }
}

impl WidgetRef for Board {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        for block in self.blocks.iter() {
            block.render_ref(area, buf);
        }
    }
}
