//! Comparator: the signal it puts out.

use serde_json::json;

use crate::elements::{Line, text_line};

/// The output signal, 0 to 15.
#[must_use]
pub fn lines(output: u8) -> Vec<Line> {
    vec![text_line(
        "look.glance.comparator.output",
        vec![json!(output)],
    )]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::elements::Element;

    #[test]
    fn shows_the_output() {
        assert_eq!(
            lines(13),
            vec![vec![Element::Text(json!({
                "translate": "look.glance.comparator.output",
                "with": [13]
            }))]]
        );
    }
}
