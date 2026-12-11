//! Player head: whose head it is.

use serde_json::json;

use crate::elements::{Line, text_line};
use crate::nbt::{Compound, Tag};

/// The owner from the saved `profile`: a compound with `name`, or the name
/// alone. None for a head without a named profile.
#[must_use]
pub fn lines(nbt: &Compound) -> Vec<Line> {
    let name = match nbt.get("profile") {
        Some(Tag::Compound(profile)) => profile.string("name"),
        Some(Tag::String(name)) => Some(name.as_str()),
        _ => None,
    };
    name.filter(|name| !name.is_empty())
        .map(|name| text_line("look.glance.head.owner", vec![json!(name)]))
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::elements::{Element, NO_LINES};
    use crate::nbt::{Compound, Tag};

    fn owner(name: &str) -> Vec<Vec<Element>> {
        vec![vec![Element::Text(json!({
            "translate": "look.glance.head.owner",
            "with": [name]
        }))]]
    }

    #[test]
    fn names_the_owner() {
        let profile = Compound(vec![("name".into(), Tag::String("Notch".into()))]);
        let nbt = Compound(vec![("profile".into(), Tag::Compound(profile))]);
        assert_eq!(lines(&nbt), owner("Notch"));
        let nbt = Compound(vec![("profile".into(), Tag::String("jeb_".into()))]);
        assert_eq!(lines(&nbt), owner("jeb_"));
    }

    #[test]
    fn heads_without_a_name_say_nothing() {
        assert_eq!(lines(&Compound::default()), NO_LINES);
        let nbt = Compound(vec![("profile".into(), Tag::String(String::new()))]);
        assert_eq!(lines(&nbt), NO_LINES);
        let textured = Compound(vec![("properties".into(), Tag::List(Vec::new()))]);
        let nbt = Compound(vec![("profile".into(), Tag::Compound(textured))]);
        assert_eq!(lines(&nbt), NO_LINES);
    }
}
