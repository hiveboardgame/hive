use super::{FlightFrame, ReserveLayout};
use crate::common::PieceType;
use hive_lib::{Color, Piece, Position};
use leptos::{prelude::*, svg};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownFlight {
    pub piece: Piece,
    pub took_off: Option<(Position, usize)>,
    pub landing_level: usize,
    pub on_board: Option<(Piece, Position)>,
    pub in_reserve: Option<Piece>,
}

impl ShownFlight {
    fn hides(&self, piece: Piece, position: Position, piece_type: PieceType) -> bool {
        match piece_type {
            PieceType::Board | PieceType::Covered | PieceType::History => {
                self.on_board == Some((piece, position))
            }
            PieceType::Reserve | PieceType::Inactive => self.in_reserve == Some(piece),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenFrame {
    pub to_screen: [f32; 6],
}

#[derive(Clone, Copy)]
pub struct ReserveView {
    pub color: Signal<Color>,
    pub layout: ReserveLayout,
    pub svg: NodeRef<svg::Svg>,
}

#[derive(Clone, Copy)]
pub struct MoveAnimation {
    flight: RwSignal<Option<ShownFlight>>,
    frame: RwSignal<Option<FlightFrame>>,
    overlay: RwSignal<Option<ScreenFrame>>,
    tint: RwSignal<&'static str>,
    reserves_mounted: RwSignal<u64>,
    reserves: StoredValue<Vec<(u64, ReserveView)>>,
    next_reserve: StoredValue<u64>,
}

impl MoveAnimation {
    pub fn new() -> Self {
        Self {
            flight: RwSignal::new(None),
            frame: RwSignal::new(None),
            overlay: RwSignal::new(None),
            tint: RwSignal::new(""),
            reserves_mounted: RwSignal::new(0),
            reserves: StoredValue::new(Vec::new()),
            next_reserve: StoredValue::new(0),
        }
    }

    pub fn register_reserve(&self, view: ReserveView) {
        let id = self.next_reserve.get_value();
        self.next_reserve.set_value(id + 1);
        self.reserves
            .update_value(|reserves| reserves.push((id, view)));
        self.reserves_mounted.update(|count| *count += 1);
        let reserves = self.reserves;
        let reserves_mounted = self.reserves_mounted;
        on_cleanup(move || {
            reserves.try_update_value(|reserves| reserves.retain(|(kept, _)| *kept != id));
            reserves_mounted.try_update(|count| *count += 1);
        });
    }

    pub fn track_reserves(&self) {
        self.reserves_mounted.track();
        self.reserves.with_value(|reserves| {
            reserves.iter().for_each(|(_, view)| view.color.track());
        });
    }

    pub fn reserves_of(&self, color: Color) -> Vec<ReserveView> {
        self.reserves
            .try_with_value(|reserves| {
                reserves
                    .iter()
                    .map(|(_, view)| *view)
                    .filter(|view| view.color.try_get_untracked() == Some(color))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn hides(&self, piece: Piece, position: Position, piece_type: PieceType) -> bool {
        self.flight
            .with(|flight| flight.is_some_and(|flight| flight.hides(piece, position, piece_type)))
    }

    pub fn piece(&self) -> Option<Piece> {
        self.flight.with(|flight| flight.map(|flight| flight.piece))
    }

    pub fn landing_level(&self) -> usize {
        self.flight
            .with(|flight| flight.map_or(0, |flight| flight.landing_level))
    }

    pub fn took_off(&self) -> Option<(Position, usize)> {
        self.flight
            .with(|flight| flight.and_then(|flight| flight.took_off))
    }

    pub fn landing(&self) -> Option<(Piece, Position)> {
        self.flight
            .with(|flight| flight.and_then(|flight| flight.on_board))
    }

    pub fn frame(&self) -> Option<FlightFrame> {
        self.frame.get()
    }

    pub fn show(&self, flight: ShownFlight, frame: FlightFrame) {
        self.frame.set(Some(frame));
        self.flight.set(Some(flight));
    }

    pub fn advance(&self, frame: FlightFrame) {
        self.frame.set(Some(frame));
    }

    pub fn overlay(&self) -> Option<ScreenFrame> {
        self.overlay.get()
    }

    pub fn overlay_untracked(&self) -> Option<ScreenFrame> {
        self.overlay.get_untracked()
    }

    pub fn is_overlaid(&self) -> bool {
        self.overlay.with(Option::is_some)
    }

    pub fn tint(&self) -> &'static str {
        self.tint.get()
    }

    // The board's own filter, for a flyer drawn outside it.
    pub fn set_tint(&self, tint: &'static str) {
        self.tint.set(tint);
    }

    pub fn set_overlay(&self, overlay: Option<ScreenFrame>) {
        self.overlay.set(overlay);
    }

    pub fn stop(&self) {
        if self.flight.with_untracked(Option::is_some) {
            self.flight.set(None);
            self.frame.set(None);
            self.overlay.set(None);
        }
    }
}

impl Default for MoveAnimation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arriving_piece_stays_hidden_when_something_covers_it() {
        let piece = "wA1".parse::<Piece>().expect("piece");
        let position = Position::new(1, 0);
        let flight = ShownFlight {
            piece,
            took_off: None,
            landing_level: 0,
            on_board: Some((piece, position)),
            in_reserve: None,
        };
        assert!(flight.hides(piece, position, PieceType::Board));
        assert!(flight.hides(piece, position, PieceType::Covered));
        assert!(!flight.hides(piece, position, PieceType::Reserve));
    }

    #[test]
    fn a_returning_piece_is_hidden_wherever_its_reserve_shows_it() {
        let piece = "wA1".parse::<Piece>().expect("piece");
        let flight = ShownFlight {
            piece,
            took_off: Some((Position::new(1, 0), 0)),
            landing_level: 0,
            on_board: None,
            in_reserve: Some(piece),
        };
        assert!(flight.hides(piece, Position::new(0, 0), PieceType::Reserve));
        assert!(flight.hides(piece, Position::new(3, 1), PieceType::Inactive));
    }
}
