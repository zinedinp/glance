//! A block entity's custom name (a renamed chest, furnace or beacon).

use serde_json::{Map, Value};

use crate::elements::{Line, text_line};
use crate::nbt::{Compound, Tag};

/// The saved `CustomName`, a text component in NBT.
#[must_use]
pub fn lines(nbt: &Compound) -> Vec<Line> {
    nbt.get("CustomName")
        .and_then(component)
        .map(|name| text_line("look.glance.custom_name", vec![name]))
        .into_iter()
        .collect()
}

/// A text component saved as NBT, as JSON: a string is literal text, bytes
/// are the style flags. None for an empty name.
#[must_use]
pub fn component(tag: &Tag) -> Option<Value> {
    let json = to_json(tag)?;
    let empty = match &json {
        Value::String(text) => text.is_empty(),
        Value::Object(object) => object.is_empty(),
        _ => true,
    };
    (!empty).then_some(json)
}

fn to_json(tag: &Tag) -> Option<Value> {
    Some(match tag {
        Tag::Byte(value) => Value::Bool(*value != 0),
        Tag::Short(value) => Value::from(*value),
        Tag::Int(value) => Value::from(*value),
        Tag::Long(value) => Value::from(*value),
        Tag::Float(value) => Value::from(f64::from(*value)),
        Tag::Double(value) => Value::from(*value),
        Tag::String(text) => Value::String(text.clone()),
        Tag::List(items) => Value::Array(items.iter().filter_map(to_json).collect()),
        Tag::Compound(compound) => {
            let mut object = Map::new();
            for (key, value) in &compound.0 {
                if let Some(value) = to_json(value) {
                    object.insert(key.clone(), value);
                }
            }
            Value::Object(object)
        }
        Tag::ByteArray(_) | Tag::IntArray(_) | Tag::LongArray(_) => return None,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::elements::{Element, NO_LINES};
    use crate::nbt::{Compound, Tag};

    fn named(name: Tag) -> Compound {
        Compound(vec![("CustomName".into(), name)])
    }

    #[test]
    fn plain_names_are_text() {
        assert_eq!(
            lines(&named(Tag::String("Loot".into()))),
            vec![vec![Element::Text(json!({
                "translate": "look.glance.custom_name",
                "with": ["Loot"]
            }))]]
        );
    }

    #[test]
    fn styled_names_keep_their_style() {
        let name = Compound(vec![
            ("text".into(), Tag::String("Ores".into())),
            ("bold".into(), Tag::Byte(1)),
            ("color".into(), Tag::String("gold".into())),
            ("extra".into(), Tag::List(vec![Tag::String("!".into())])),
        ]);
        assert_eq!(
            lines(&named(Tag::Compound(name))),
            vec![vec![Element::Text(json!({
                "translate": "look.glance.custom_name",
                "with": [{ "text": "Ores", "bold": true, "color": "gold", "extra": ["!"] }]
            }))]]
        );
    }

    #[test]
    fn no_or_empty_names_say_nothing() {
        assert_eq!(lines(&Compound::default()), NO_LINES);
        assert_eq!(lines(&named(Tag::String(String::new()))), NO_LINES);
        assert_eq!(lines(&named(Tag::Int(3))), NO_LINES);
    }
}
