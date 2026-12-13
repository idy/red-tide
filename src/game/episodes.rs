use super::*;

pub trait Episode {
    fn shielded(_game: &Game) -> bool {
        false
    }
    fn begin(_game: &mut Game) -> bool {
        false
    }
    fn step(_game: &mut Game) {}
    fn movement(_game: &mut Game, _input: Input) -> bool {
        false
    }
    fn direct(_game: &mut Game) -> bool {
        false
    }
    fn pilot(_game: &Game) -> Option<Input> {
        None
    }
    fn revive(_game: &mut Game) {}
    fn hint(_game: &Game) -> Option<(&'static str, &'static str)> {
        None
    }
    fn replace_floor(_game: &Game, _index: usize) -> bool {
        false
    }
}

macro_rules! episode {
    ($game:expr, $method:ident $(, $argument:expr)*) => {
        match $game.stage {
            0 => bridge::State::$method($game $(, $argument)*),
            1 | 4 => locks::State::$method($game $(, $argument)*),
            2 | 5 => climb::State::$method($game $(, $argument)*),
            3 | 6 => convoy::State::$method($game $(, $argument)*),
            _ => bloom::State::$method($game $(, $argument)*),
        }
    }
}

pub(super) use episode;
impl Game {
    pub fn shielded(&self) -> bool {
        episode!(self, shielded)
    }
    pub fn hint(&self) -> Option<(&'static str, &'static str)> {
        episode!(self, hint)
    }
    pub fn replace_floor(&self, index: usize) -> bool {
        episode!(self, replace_floor, index)
    }
    pub(super) fn spawn_node(&mut self, kind: usize, pos: Vec3, hp: i32) {
        debug_assert!(kind >= 5 && hp > 0);
        self.drones.push(Drone {
            kind,
            pos,
            hp,
            ..Drone::default()
        });
    }
}
