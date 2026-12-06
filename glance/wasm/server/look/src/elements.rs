//! The panel's line elements, as Melon reads them from `melon:look` answers.

use serde_json::{Map, Value, json};

use crate::items::Stack;

/// Columns of an item grid; a chest row.
pub const COLUMNS: u32 = 9;

/// A line: elements left to right.
pub type Line = Vec<Value>;

/// Vanilla's `Util.makeDescriptionId`: `entity.minecraft.zombie` from `minecraft:zombie`.
#[must_use]
pub fn description_key(kind: &str, id: &str) -> String {
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
    format!("{kind}.{namespace}.{}", path.replace('/', "."))
}

/// A `translate` component.
#[must_use]
pub fn translate(key: &str) -> Value {
    json!({ "translate": key })
}

/// A `translate` component with arguments.
#[must_use]
pub fn translate_with(key: &str, with: Vec<Value>) -> Value {
    object([
        ("translate", Value::from(key)),
        ("with", Value::Array(with)),
    ])
}

/// A text element.
#[must_use]
pub fn text(component: Value) -> Value {
    object([("text", component)])
}

/// A single item element.
#[must_use]
pub fn item(stack: &Stack) -> Value {
    json!({ "item": stack.id, "count": stack.count })
}

/// An item grid element.
#[must_use]
pub fn items(stacks: &[Stack]) -> Value {
    let entries: Vec<Value> = stacks.iter().map(item).collect();
    json!({ "items": entries, "columns": COLUMNS })
}

/// A bar filled to `done` of `total`, empty when `total` is not positive.
#[must_use]
pub fn progress(done: i32, total: i32, component: Value) -> Value {
    let share = if total > 0 {
        (f64::from(done) / f64::from(total)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    object([("progress", Value::from(share)), ("text", component)])
}

/// A JSON object of the fields, moved in.
fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect::<Map<_, _>>(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{description_key, progress, translate};

    #[test]
    fn keys_follow_vanilla() {
        assert_eq!(description_key("entity", "pig"), "entity.minecraft.pig");
        assert_eq!(description_key("item", "a:b/c"), "item.a.b.c");
    }

    #[test]
    fn progress_is_a_clamped_share() {
        let bar = |done, total| progress(done, total, translate("k"))["progress"].clone();
        assert_eq!(bar(50, 200), json!(0.25));
        assert_eq!(bar(300, 200), json!(1.0));
        assert_eq!(bar(-5, 200), json!(0.0));
        assert_eq!(bar(5, 0), json!(0.0));
    }
}
