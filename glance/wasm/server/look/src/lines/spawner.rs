//! Mob spawner: which entity it spawns.

use crate::elements::{Line, description_key, text, translate, translate_with};
use crate::nbt::Compound;

/// The entity from `SpawnData.entity.id`; none for an empty spawner.
pub fn lines(nbt: &Compound) -> Vec<Line> {
    let Some(id) = nbt
        .compound("SpawnData")
        .and_then(|data| data.compound("entity"))
        .and_then(|entity| entity.string("id"))
    else {
        return Vec::new();
    };
    vec![vec![text(translate_with(
        "look.glance.spawner",
        vec![translate(&description_key("entity", id))],
    ))]]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::elements::Line;
    use crate::nbt::{Compound, Tag};

    /// No lines at all.
    const NO_LINES: Vec<Line> = Vec::new();

    #[test]
    fn names_the_entity() {
        let entity = Compound(vec![("id".into(), Tag::String("minecraft:zombie".into()))]);
        let data = Compound(vec![("entity".into(), Tag::Compound(entity))]);
        let nbt = Compound(vec![("SpawnData".into(), Tag::Compound(data))]);
        assert_eq!(
            json!(lines(&nbt)),
            json!([[{ "text": {
                "translate": "look.glance.spawner",
                "with": [{ "translate": "entity.minecraft.zombie" }]
            } }]])
        );
        assert_eq!(lines(&Compound::default()), NO_LINES);
    }
}
