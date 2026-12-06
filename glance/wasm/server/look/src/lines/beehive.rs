//! Beehive and bee nest: how many bees are inside.

use serde_json::json;

use crate::elements::{Element, Line, translate_with};

/// The bee count.
#[must_use]
pub fn lines(bees: u32) -> Vec<Line> {
    vec![vec![Element::Text(translate_with(
        "look.glance.bees",
        vec![json!(bees)],
    ))]]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::elements::Element;

    #[test]
    fn counts_bees() {
        assert_eq!(
            lines(2),
            vec![vec![Element::Text(
                json!({ "translate": "look.glance.bees", "with": [2] })
            )]]
        );
    }
}
