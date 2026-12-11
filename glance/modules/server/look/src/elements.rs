//! The panel's line elements, as the module hands them to the host.

use serde_json::{Map, Value, json};

use crate::items::Stack;

/// Columns of an item grid; a chest row.
pub const COLUMNS: u32 = 9;

/// One element of a line.
#[derive(Debug, Clone, PartialEq)]
pub enum Element {
    /// A text component.
    Text(Value),
    /// A single item.
    Item(Stack),
    /// Items in a grid of [`COLUMNS`].
    Items(Vec<Stack>),
    /// A bar filled from 0 to 1, with a text component on it.
    Progress { share: f32, text: Value },
    /// A GUI sprite, 9x9 (`minecraft:hud/armor_full`).
    Icon(String),
}

/// A line: elements left to right.
pub type Line = Vec<Element>;

/// No lines at all, for tests.
#[cfg(test)]
pub const NO_LINES: Vec<Line> = Vec::new();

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
    let mut component = Map::new();
    component.insert("translate".into(), Value::from(key));
    component.insert("with".into(), Value::Array(with));
    Value::Object(component)
}

/// A bar filled to `done` of `total`, empty when `total` is not positive.
#[must_use]
pub fn progress(done: i32, total: i32, text: Value) -> Element {
    let share = if total > 0 {
        (f64::from(done) / f64::from(total)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Between 0 and 1, so the narrowing loses only precision the bar cannot show.
    #[expect(clippy::cast_possible_truncation, reason = "a share in 0..=1")]
    let share = share as f32;
    Element::Progress { share, text }
}

/// `n` with at most `decimals` decimals and no trailing zeros: `20`, `15.5`.
#[must_use]
pub fn number(n: f64, decimals: usize) -> String {
    let text = format!("{n:.decimals$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        &text
    };
    match text {
        "-0" => "0".to_owned(),
        other => other.to_owned(),
    }
}

/// Ticks as vanilla writes durations (`StringUtil.formatTickDuration`):
/// `0:05`, `12:30`, `1:02:03`.
#[must_use]
pub fn duration(ticks: u64) -> String {
    let seconds = ticks / 20;
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// A text line of `key` with `with`.
#[must_use]
pub fn text_line(key: &str, with: Vec<Value>) -> Line {
    vec![Element::Text(translate_with(key, with))]
}

#[cfg(test)]
mod tests {
    use super::{Element, description_key, duration, number, progress, translate};

    #[test]
    fn numbers_drop_trailing_zeros() {
        assert_eq!(number(20.0, 1), "20");
        assert_eq!(number(15.5, 1), "15.5");
        assert_eq!(number(9.716, 2), "9.72");
        assert_eq!(number(-0.01, 1), "0");
        assert_eq!(number(3.0, 0), "3");
    }

    #[test]
    fn durations_read_like_vanilla() {
        assert_eq!(duration(0), "0:00");
        assert_eq!(duration(100), "0:05");
        assert_eq!(duration(20 * 750), "12:30");
        assert_eq!(duration(20 * 3723), "1:02:03");
    }

    #[test]
    fn keys_follow_vanilla() {
        assert_eq!(description_key("entity", "pig"), "entity.minecraft.pig");
        assert_eq!(description_key("item", "a:b/c"), "item.a.b.c");
    }

    #[test]
    fn progress_is_a_clamped_share() {
        let bar = |done, total| match progress(done, total, translate("k")) {
            Element::Progress { share, .. } => share,
            _ => f32::NAN,
        };
        assert!((bar(50, 200) - 0.25).abs() < f32::EPSILON);
        assert!((bar(300, 200) - 1.0).abs() < f32::EPSILON);
        assert!(bar(-5, 200).abs() < f32::EPSILON);
        assert!(bar(5, 0).abs() < f32::EPSILON);
    }
}
