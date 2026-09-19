//! Saved chess move history; rules and legality are delegated to the chess crate.
use chess::{Board, ChessMove, Color, Game, MoveGen, Piece};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct ChessGame {
    pub moves: Vec<String>,
    pub flipped: bool,
    pub computer: bool,
    pub draw_claimed: bool,
}
impl ChessGame {
    pub fn game(&self) -> Result<Game, String> {
        if self.moves.len() > 5000 {
            return Err("Game exceeds move limit".into());
        }
        let mut game = Game::new();
        for notation in &self.moves {
            let mv = ChessMove::from_str(notation).map_err(|e| e.to_string())?;
            if !game.make_move(mv) {
                return Err(format!("Illegal move: {notation}"));
            }
        }
        if self.draw_claimed && !game.declare_draw() {
            return Err("Draw cannot be claimed".into());
        }
        Ok(game)
    }
    pub fn play(&mut self, mv: ChessMove) -> Result<(), String> {
        let mut game = self.game()?;
        if game.result().is_some() || !game.make_move(mv) {
            return Err("Illegal move".into());
        }
        self.moves.push(mv.to_string());
        Ok(())
    }
    pub fn undo(&mut self) {
        self.moves.pop();
        self.draw_claimed = false;
    }
}
pub fn best_move(board: &Board) -> Option<ChessMove> {
    let side = board.side_to_move();
    MoveGen::new_legal(board).max_by_key(|mv| {
        let next = board.make_move_new(*mv);
        let replies: Vec<_> = MoveGen::new_legal(&next).collect();
        if replies.is_empty() {
            return if next.checkers().popcnt() > 0 {
                100_000
            } else {
                0
            };
        }
        replies
            .into_iter()
            .map(|reply| score(&next.make_move_new(reply), side))
            .min()
            .unwrap_or(0)
    })
}
fn score(board: &Board, side: Color) -> i32 {
    [
        (Piece::Pawn, 100),
        (Piece::Knight, 320),
        (Piece::Bishop, 330),
        (Piece::Rook, 500),
        (Piece::Queen, 900),
    ]
    .into_iter()
    .map(|(piece, value)| {
        let ours = (board.pieces(piece) & board.color_combined(side)).popcnt() as i32;
        let theirs = (board.pieces(piece) & board.color_combined(!side)).popcnt() as i32;
        (ours - theirs) * value
    })
    .sum()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_illegal_moves_detects_mate_and_undoes() {
        let mut game = ChessGame::default();
        assert!(game.play("e2e5".parse().unwrap()).is_err());
        for mv in ["f2f3", "e7e5", "g2g4", "d8h4"] {
            game.play(mv.parse().unwrap()).unwrap();
        }
        assert!(game.game().unwrap().result().is_some());
        game.undo();
        assert!(game.game().unwrap().result().is_none());
        assert!(game.play("d8h4".parse().unwrap()).is_ok());
        let copy: ChessGame = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
        assert_eq!(
            copy.game().unwrap().current_position(),
            game.game().unwrap().current_position()
        );
    }
    #[test]
    fn hint_is_legal_and_castling_is_supported() {
        let board = Board::default();
        assert!(MoveGen::new_legal(&board).any(|mv| Some(mv) == best_move(&board)));
        let mut game = ChessGame::default();
        for mv in ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6", "e1g1"] {
            game.play(mv.parse().unwrap()).unwrap();
        }
        assert_eq!(
            game.game()
                .unwrap()
                .current_position()
                .piece_on(chess::Square::F1),
            Some(Piece::Rook)
        );
    }
}
