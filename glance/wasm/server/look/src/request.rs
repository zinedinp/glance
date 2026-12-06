//! Melon's look requests on `melon:look`.

use serde_json::Value;

/// What the player looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// A block, by position.
    Block([i32; 3]),
    /// An entity, by network id.
    Entity(i32),
    /// Nothing.
    Nothing,
}

/// Parses `{"block":[x,y,z]}`, `{"entity":id}` or `{}`; none when malformed.
#[must_use]
pub fn parse(data: &[u8]) -> Option<Request> {
    let value: Value = serde_json::from_slice(data).ok()?;
    let object = value.as_object()?;
    if let Some(block) = object.get("block") {
        let coords = block.as_array()?;
        let [x, y, z] = coords.as_slice() else {
            return None;
        };
        let coord = |value: &Value| i32::try_from(value.as_i64()?).ok();
        return Some(Request::Block([coord(x)?, coord(y)?, coord(z)?]));
    }
    if let Some(entity) = object.get("entity") {
        return Some(Request::Entity(i32::try_from(entity.as_i64()?).ok()?));
    }
    Some(Request::Nothing)
}

#[cfg(test)]
mod tests {
    use super::{Request, parse};

    #[test]
    fn parses_every_kind() {
        assert_eq!(
            parse(br#"{"block":[10,64,-3]}"#),
            Some(Request::Block([10, 64, -3]))
        );
        assert_eq!(parse(br#"{"entity":42}"#), Some(Request::Entity(42)));
        assert_eq!(parse(b"{}"), Some(Request::Nothing));
    }

    #[test]
    fn rejects_malformed() {
        assert_eq!(parse(b"not json"), None);
        assert_eq!(parse(b"[]"), None);
        assert_eq!(parse(br#"{"block":[1,2]}"#), None);
        assert_eq!(parse(br#"{"block":[1,2,1e3]}"#), None);
        assert_eq!(parse(br#"{"block":[1,2,9999999999]}"#), None);
    }
}
