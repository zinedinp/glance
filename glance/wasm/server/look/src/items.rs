//! Item stacks: from typed containers, or as block entities save them
//! (`{id, count, Slot}`) where nothing typed exists.

use crate::nbt::{Compound, Tag};

/// Most entries a grid shows; a single chest's worth.
pub const MAX_ENTRIES: usize = 27;

/// One item and how many.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    pub id: String,
    pub count: u32,
}

impl Stack {
    /// A stack, none when empty or air.
    #[must_use]
    pub fn new(id: &str, count: u32) -> Option<Self> {
        (count > 0 && id != "minecraft:air").then(|| Self {
            id: id.to_owned(),
            count,
        })
    }
}

/// The stack a saved compound holds; `count` defaults to 1 as in vanilla.
#[must_use]
pub fn stack(item: &Compound) -> Option<Stack> {
    let count = u32::try_from(item.int("count").unwrap_or(1)).ok()?;
    Stack::new(item.string("id")?, count)
}

/// The stacks of a saved `Items` list, by `Slot`.
#[must_use]
pub fn by_slot(items: &[Tag]) -> Vec<Stack> {
    let mut slotted: Vec<(i32, Stack)> = items
        .iter()
        .filter_map(|tag| match tag {
            Tag::Compound(item) => Some((item.int("Slot").unwrap_or(0), stack(item)?)),
            _ => None,
        })
        .collect();
    slotted.sort_by_key(|(slot, _)| *slot);
    slotted.into_iter().map(|(_, stack)| stack).collect()
}

/// Stacks of the same item summed, in first-seen order, at most [`MAX_ENTRIES`].
#[must_use]
pub fn merged(stacks: Vec<Stack>) -> Vec<Stack> {
    let mut out: Vec<Stack> = Vec::new();
    for stack in stacks {
        if let Some(seen) = out.iter_mut().find(|seen| seen.id == stack.id) {
            seen.count = seen.count.saturating_add(stack.count);
        } else if out.len() < MAX_ENTRIES {
            out.push(stack);
        }
    }
    out
}

#[cfg(test)]
pub mod tests {
    use super::{MAX_ENTRIES, Stack, by_slot, merged, stack};
    use crate::nbt::{Compound, Tag};

    /// A saved `Items` entry.
    #[must_use]
    pub fn item(id: &str, count: i32, slot: i8) -> Tag {
        Tag::Compound(Compound(vec![
            ("id".into(), Tag::String(id.into())),
            ("count".into(), Tag::Int(count)),
            ("Slot".into(), Tag::Byte(slot)),
        ]))
    }

    /// A stack, for expectations.
    #[must_use]
    pub fn of(id: &str, count: u32) -> Stack {
        Stack {
            id: id.into(),
            count,
        }
    }

    #[test]
    fn count_defaults_to_one() {
        let item = Compound(vec![("id".into(), Tag::String("minecraft:stick".into()))]);
        assert_eq!(stack(&item), Some(of("minecraft:stick", 1)));
    }

    #[test]
    fn air_and_empty_stacks_are_none() {
        assert_eq!(Stack::new("minecraft:air", 3), None);
        assert_eq!(Stack::new("minecraft:dirt", 0), None);
    }

    #[test]
    fn sorts_by_slot() {
        let items = [item("minecraft:b", 1, 5), item("minecraft:a", 2, 1)];
        assert_eq!(
            by_slot(&items),
            vec![of("minecraft:a", 2), of("minecraft:b", 1)]
        );
    }

    #[test]
    fn merges_in_first_seen_order() {
        let stacks = vec![
            of("minecraft:dirt", 64),
            of("minecraft:stone", 1),
            of("minecraft:dirt", 3),
        ];
        assert_eq!(
            merged(stacks),
            vec![of("minecraft:dirt", 67), of("minecraft:stone", 1)]
        );
    }

    #[test]
    fn caps_the_entries() {
        let stacks = (0..40).map(|i| of(&format!("test:item_{i}"), 1)).collect();
        assert_eq!(merged(stacks).len(), MAX_ENTRIES);
    }
}
