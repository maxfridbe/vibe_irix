use super::*;
use ::chess::{ChessMove, Color, MoveGen, Piece, Square};
mod geometry;
mod scene;
#[derive(Clone, Default)]
struct Selection {
    square: Option<Square>,
    promotion: usize,
    camera: scene::Camera,
    orbit: bool,
}
pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow) {
    let state = w
        .chess
        .get_or_insert_with(crate::chess_game::ChessGame::default);
    let id = Id::new(("chess", w.id));
    let mut selection = ui.data(|d| d.get_temp::<Selection>(id)).unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        if button(ui, "New game").clicked() {
            *state = Default::default();
            selection.square = None;
        }
        if button(ui, "Undo").clicked() {
            state.undo();
            if state.computer {
                state.undo();
            }
            selection.square = None;
        }
        if button(ui, "Swap side").clicked() {
            state.flipped = !state.flipped;
        }
        checkbox(ui, &mut state.computer, "Computer purple");
        checkbox(ui, &mut selection.orbit, "Orbit camera");
        if button(ui, "Reset view").clicked() {
            selection.camera = Default::default();
        }
    });
    let game = match state.game() {
        Ok(game) => game,
        Err(error) => {
            ui.label(error);
            return;
        }
    };
    let board = game.current_position();
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Hint").clicked()
            && let Some(mv) = crate::chess_game::best_move(&board)
        {
            selection.square = Some(mv.get_source());
            w.status = format!("Hint: {mv}");
        }
        if button(ui, "Claim draw").clicked() {
            if game.can_declare_draw() {
                state.draw_claimed = true;
            } else {
                w.status = "No claimable repetition or 50-move draw".into();
            }
        }
        ui.label("Promotion:");
        ComboBox::from_id_salt(id.with("promotion"))
            .selected_text(["Queen", "Rook", "Bishop", "Knight"][selection.promotion])
            .show_ui(ui, |ui| {
                for (i, name) in ["Queen", "Rook", "Bishop", "Knight"].iter().enumerate() {
                    ui.selectable_value(&mut selection.promotion, i, *name);
                }
            });
    });
    let label = if let Some(result) = game.result() {
        format!("Game over: {result:?}")
    } else {
        format!(
            "{} to move{}",
            if board.side_to_move() == Color::White {
                "Gold"
            } else {
                "Purple"
            },
            if board.checkers().popcnt() > 0 {
                " — check"
            } else {
                ""
            }
        )
    };
    section_label(ui, &label);
    let height = (ui.available_height() - status_height(ui) - ui.spacing().item_spacing.y).max(60.);
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width().max(1.), height), Sense::click());
    let response = ui.interact(rect, id.with("board"), Sense::click_and_drag());
    if response.dragged()
        && (selection.orbit || ui.input(|i| i.modifiers.shift || i.pointer.secondary_down()))
    {
        let delta = response.drag_delta();
        selection.camera.yaw += delta.x * 0.008;
        selection.camera.pitch = (selection.camera.pitch + delta.y * 0.005).clamp(0.25, 1.45);
    }
    if response.hovered() && !ui.input(|i| i.modifiers.ctrl) {
        let wheel = ui.input_mut(|i| {
            let delta = i.raw_scroll_delta.y;
            i.raw_scroll_delta = Vec2::ZERO;
            i.smooth_scroll_delta = Vec2::ZERO;
            delta
        });
        selection.camera.distance =
            (selection.camera.distance * (-wheel * 0.002).exp()).clamp(10., 24.);
    }
    let legal: Vec<_> = MoveGen::new_legal(&board)
        .filter(|mv| Some(mv.get_source()) == selection.square)
        .collect();
    let scene = scene::Scene::new(
        rect,
        &board,
        state.flipped,
        selection.square,
        &legal,
        &selection.camera,
    );
    scene.paint(ui.painter(), rect);
    for (square, center) in &scene.centers {
        ui.interact(
            Rect::from_center_size(*center, vec2(16., 16.)),
            Id::new(("chess-square", w.id, square.to_string())),
            Sense::hover(),
        )
        .on_hover_text(square.to_string());
    }
    if response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
        && let Some(square) = scene.pick(pos)
    {
        if board.color_on(square) == Some(board.side_to_move()) {
            selection.square = Some(square);
        } else if let Some(from) = selection.square {
            let promotion = if board.piece_on(from) == Some(Piece::Pawn)
                && matches!(
                    square.get_rank(),
                    ::chess::Rank::First | ::chess::Rank::Eighth
                ) {
                Some([Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight][selection.promotion])
            } else {
                None
            };
            match state.play(ChessMove::new(from, square, promotion)) {
                Ok(()) => {
                    selection.square = None;
                    w.status = state.moves.last().cloned().unwrap_or_default();
                }
                Err(error) => w.status = error,
            }
        }
    }
    if state.computer
        && let Ok(game) = state.game()
        && game.result().is_none()
        && game.current_position().side_to_move() == Color::Black
        && let Some(mv) = crate::chess_game::best_move(&game.current_position())
    {
        let _ = state.play(mv);
        selection.square = None;
        ui.ctx().request_repaint();
    }
    status_line(ui, &w.status);
    ui.data_mut(|d| d.insert_temp(id, selection));
}
