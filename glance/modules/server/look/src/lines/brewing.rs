//! Brewing stand: the brew bar and its slots.

use super::grid;
use crate::elements::{Line, progress, translate};
use crate::items::Stack;

/// Vanilla's brew time (`BrewingStandBlockEntity`), in ticks.
// The plugin API has no total brew time, so a stand that brews for longer
// shows its bar against this.
const BREW_TIME: i32 = 400;

/// The brew bar from the ticks `left` (0 when idle), then the potion,
/// ingredient and fuel slots.
#[must_use]
pub fn lines(left: i32, slots: &[Stack]) -> Vec<Line> {
    let done = if left > 0 { BREW_TIME - left } else { 0 };
    let mut lines = vec![vec![progress(
        done,
        BREW_TIME,
        translate("look.glance.brewing"),
    )]];
    lines.extend(grid(slots));
    lines
}

#[cfg(test)]
mod tests {
    use super::lines;
    use crate::elements::{Element, translate};
    use crate::items::tests::of;

    #[test]
    fn brew_bar_counts_up() {
        let slots = [of("minecraft:potion", 1), of("minecraft:nether_wart", 1)];
        let lines = lines(100, &slots);
        assert_eq!(
            lines[0],
            vec![Element::Progress {
                share: 0.75,
                text: translate("look.glance.brewing")
            }]
        );
        assert_eq!(lines[1], vec![Element::Items(slots.to_vec())]);
    }

    #[test]
    fn idle_stand_is_empty() {
        let lines = lines(0, &[]);
        assert_eq!(lines.len(), 1);
        assert!(matches!(lines[0][0], Element::Progress { share, .. } if share == 0.0));
    }
}
