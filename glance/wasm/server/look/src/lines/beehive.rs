//! Beehive and bee nest: how many bees are inside.

use serde_json::json;

use crate::elements::{Line, text, translate_with};
use crate::nbt::Compound;

/// The bee count, from the length of `bees`.
pub fn lines(nbt: &Compound) -> Vec<Line> {
    let bees = nbt.list("bees").map_or(0, <[_]>::len);
    vec![vec![text(translate_with(
        "look.glance.bees",
        vec![json!(bees)],
    ))]]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::nbt::{Compound, Tag};

    #[test]
    fn counts_bees() {
        let bee = Tag::Compound(Compound::default());
        let nbt = Compound(vec![("bees".into(), Tag::List(vec![bee.clone(), bee]))]);
        assert_eq!(
            json!(lines(&nbt)),
            json!([[{ "text": { "translate": "look.glance.bees", "with": [2] } }]])
        );
        assert_eq!(
            lines(&Compound::default())[0][0]["text"]["with"],
            json!([0])
        );
    }
}
