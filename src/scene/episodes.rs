use super::*;
pub(super) enum Set {
    Gorge(bridge::Art),
    Vault(locks::Art),
    Furnace(climb::Art),
    Convoy(convoy::Art),
    Bloom(bloom::Art),
}
impl Set {
    pub(super) unsafe fn new(stage: usize) -> Self {
        match stage {
            0 => Self::Gorge(bridge::Art::new(stage)),
            1 | 4 => Self::Vault(locks::Art::new(stage)),
            2 | 5 => Self::Furnace(climb::Art::new(stage)),
            3 | 6 => Self::Convoy(convoy::Art::new(stage)),
            _ => Self::Bloom(bloom::Art::new(stage)),
        }
    }
    pub(super) unsafe fn draw(
        &self,
        light: &mut Lighting,
        view: &View,
        game: &Game,
        motion: &Motion,
    ) {
        match self {
            Self::Gorge(set) => set.draw(light, view, game, motion),
            Self::Vault(set) => set.draw(light, view, game, motion),
            Self::Furnace(set) => set.draw(light, view, game, motion),
            Self::Convoy(set) => set.draw(light, view, game, motion),
            Self::Bloom(set) => set.draw(light, view, game, motion),
        }
    }
}
