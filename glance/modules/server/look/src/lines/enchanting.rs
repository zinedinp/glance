//! Enchanting table: its enchanting power from the bookshelves around it.

use serde_json::json;

use crate::elements::{Line, text_line};

/// The most power bookshelves give.
pub const MAX_POWER: u32 = 15;

/// Vanilla's `BOOKSHELF_OFFSETS`: the ring two blocks out, on the table's
/// level and the one above.
pub fn offsets() -> impl Iterator<Item = (i32, i32, i32)> {
    (-2..=2_i32).flat_map(|x| {
        (0..=1).flat_map(move |y| {
            (-2..=2_i32)
                .filter(move |z| x.abs() == 2 || z.abs() == 2)
                .map(move |z| (x, y, z))
        })
    })
}

/// The power: each offset with a power provider (`provider`) and nothing
/// that blocks it halfway (`transmitter`, vanilla's
/// `enchantment_power_transmitter`), at most [`MAX_POWER`].
pub fn power(
    mut provider: impl FnMut((i32, i32, i32)) -> bool,
    mut transmitter: impl FnMut((i32, i32, i32)) -> bool,
) -> u32 {
    let mut power = 0;
    for offset @ (x, y, z) in offsets() {
        if provider(offset) && transmitter((x / 2, y, z / 2)) {
            power += 1;
        }
    }
    power.min(MAX_POWER)
}

/// The power, of [`MAX_POWER`].
#[must_use]
pub fn lines(power: u32) -> Vec<Line> {
    vec![text_line(
        "look.glance.enchanting.power",
        vec![json!(power), json!(MAX_POWER)],
    )]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{lines, offsets, power};
    use crate::elements::Element;

    #[test]
    fn ring_has_32_offsets() {
        assert_eq!(offsets().count(), 32);
        assert!(offsets().all(|(x, y, z)| (x.abs() == 2 || z.abs() == 2) && (0..=1).contains(&y)));
    }

    #[test]
    fn counts_bookshelves_with_air_between() {
        let all = power(|_| true, |_| true);
        assert_eq!(all, 15);
        // Only the north wall on the lower level.
        let north = power(|(_, y, z)| y == 0 && z == -2, |_| true);
        assert_eq!(north, 5);
        // A torch at (0, 0, -1) blocks the three shelves behind it.
        let blocked = power(
            |(_, y, z)| y == 0 && z == -2,
            |between| between != (0, 0, -1),
        );
        assert_eq!(blocked, 2);
        assert_eq!(power(|_| false, |_| true), 0);
    }

    #[test]
    fn shows_power_of_fifteen() {
        assert_eq!(
            lines(7),
            vec![vec![Element::Text(json!({
                "translate": "look.glance.enchanting.power",
                "with": [7, 15]
            }))]]
        );
    }
}
