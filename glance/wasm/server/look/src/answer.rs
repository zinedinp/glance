//! Answers on `melon:look`, and who may get one.

use serde_json::json;

use crate::elements::Line;

/// The channel Melon asks and the module answers on.
pub const CHANNEL: &str = "melon:look";

/// The channel that tells the client which channels the server takes.
pub const REGISTER: &str = "minecraft:register";

/// The answer's source; a newer answer replaces this source's lines.
pub const SOURCE: &str = "glance";

/// Where the lines sort among the panel's lines.
pub const ORDER: i32 = 500;

/// Farthest a player may be from a block to see what is inside, in blocks.
pub const RANGE: f64 = 8.0;

/// The answer for a block.
#[must_use]
pub fn block(pos: [i32; 3], lines: &[Line]) -> Vec<u8> {
    json!({ "block": pos, "source": SOURCE, "order": ORDER, "lines": lines })
        .to_string()
        .into_bytes()
}

/// Whether the block's centre lies within [`RANGE`] of the player's eyes.
#[must_use]
pub fn in_range(eyes: (f64, f64, f64), pos: [i32; 3]) -> bool {
    let axis = |eye: f64, block: i32| eye - (f64::from(block) + 0.5);
    let (dx, dy, dz) = (
        axis(eyes.0, pos[0]),
        axis(eyes.1, pos[1]),
        axis(eyes.2, pos[2]),
    );
    dx.mul_add(dx, dy.mul_add(dy, dz * dz)) <= RANGE * RANGE
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{block, in_range};

    #[test]
    fn answer_names_the_block() {
        let lines = vec![vec![json!({ "space": 4 })]];
        let answer: Value =
            serde_json::from_slice(&block([10, 64, -3], &lines)).unwrap_or_default();
        assert_eq!(
            answer,
            json!({
                "block": [10, 64, -3],
                "source": "glance",
                "order": 500,
                "lines": [[{ "space": 4 }]]
            })
        );
    }

    #[test]
    fn range_is_eight_blocks() {
        assert!(in_range((0.5, 65.62, 0.5), [0, 64, 0]));
        assert!(in_range((8.5, 64.5, 0.5), [0, 64, 0]));
        assert!(!in_range((8.6, 64.5, 0.5), [0, 64, 0]));
        assert!(!in_range((6.5, 70.5, 6.5), [0, 64, 0]));
    }
}
