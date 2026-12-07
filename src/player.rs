//! # The `Player` component.
//!
//! Here I implement the `Player` component.

/// The struct implementation of `Player` component.
///
/// `Player` is someone who is playing the game. It has only 1 property: a `score`, which represents current player's score.
pub struct Player {
    /// Current player's score.
    ///
    /// This score doesn't represent how *tall* the tower you made, but how *perfect* is it. Score will decrease if you have lost part
    /// of the current block in block placement operation, and will not decrease if you perfectly place current block in the exact
    /// same position with the block below it.
    score: f64,
}

impl Player {
    /// A constructor. Return a new player.
    ///
    /// This function returns a new player with initial value of score is `100.0`.
    pub fn new() -> Self {
        Player { score: 100.0 }
    }

    /// A method to update player's score based on penalty of block placement operation.
    pub fn update_score(&mut self, penalty: f64) {
        self.score -= self.score * penalty;
    }

    /// A method to get current player's score.
    pub fn score(&self) -> f64 {
        self.score
    }
}
