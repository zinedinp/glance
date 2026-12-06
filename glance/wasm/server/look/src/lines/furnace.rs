//! Furnace, blast furnace and smoker: smelting and fuel bars, then their slots.

use super::grid;
use crate::elements::{Line, progress, translate};
use crate::items::Stack;

/// A furnace's timers, in ticks, and its slots in order.
#[derive(Debug, Default)]
pub struct Furnace {
    pub cooking_spent: u16,
    pub cooking_total: u16,
    pub lit_remaining: u16,
    pub lit_total: u16,
    /// Input, fuel and output.
    pub slots: Vec<Stack>,
}

/// The smelting bar, the fuel bar and the input, fuel and output slots.
#[must_use]
pub fn lines(furnace: &Furnace) -> Vec<Line> {
    let mut lines = vec![
        vec![progress(
            furnace.cooking_spent.into(),
            furnace.cooking_total.into(),
            translate("look.glance.smelting"),
        )],
        vec![progress(
            furnace.lit_remaining.into(),
            furnace.lit_total.into(),
            translate("look.glance.fuel"),
        )],
    ];
    lines.extend(grid(&furnace.slots));
    lines
}

#[cfg(test)]
mod tests {
    use super::{Furnace, lines};
    use crate::elements::{Element, translate};
    use crate::items::tests::of;

    #[test]
    fn shows_bars_and_slots_in_order() {
        let furnace = Furnace {
            cooking_spent: 50,
            cooking_total: 200,
            lit_remaining: 400,
            lit_total: 1600,
            slots: vec![
                of("minecraft:beef", 5),
                of("minecraft:coal", 7),
                of("minecraft:cooked_beef", 3),
            ],
        };
        assert_eq!(
            lines(&furnace),
            vec![
                vec![Element::Progress {
                    share: 0.25,
                    text: translate("look.glance.smelting")
                }],
                vec![Element::Progress {
                    share: 0.25,
                    text: translate("look.glance.fuel")
                }],
                vec![Element::Items(vec![
                    of("minecraft:beef", 5),
                    of("minecraft:coal", 7),
                    of("minecraft:cooked_beef", 3),
                ])],
            ]
        );
    }

    #[test]
    fn idle_furnace_shows_empty_bars_only() {
        let lines = lines(&Furnace::default());
        assert_eq!(lines.len(), 2);
        for line in &lines {
            assert!(matches!(line[0], Element::Progress { share, .. } if share == 0.0));
        }
    }
}
