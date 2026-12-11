//! Jukebox: the record in it and its song.

use crate::elements::{Element, Line, description_key, translate, translate_with};
use crate::items::Stack;
use crate::nbt::{Compound, Tag};

/// The record as an item, then the song it plays.
#[must_use]
pub fn lines(disc: &Stack, song: Option<&str>) -> Vec<Line> {
    let title = song
        .map(str::to_owned)
        .or_else(|| vanilla_song(&disc.id))
        .map_or_else(
            || translate(&description_key("item", &disc.id)),
            |song| translate(&description_key("jukebox_song", &song)),
        );
    vec![vec![
        Element::Item(disc.clone()),
        Element::Text(translate_with("look.glance.playing", vec![title])),
    ]]
}

/// The song of a vanilla disc, from its id.
#[must_use]
pub fn vanilla_song(disc: &str) -> Option<String> {
    disc.strip_prefix("minecraft:music_disc_")
        .map(|song| format!("minecraft:{song}"))
}

/// The record's `jukebox_playable` song in the jukebox's saved NBT; the
/// plugin API has no typed access to item components.
#[must_use]
pub fn saved_song(nbt: &Compound) -> Option<String> {
    let component = nbt
        .compound("RecordItem")?
        .compound("components")?
        .get("minecraft:jukebox_playable")?;
    match component {
        Tag::String(song) => Some(song.clone()),
        Tag::Compound(playable) => playable.string("song").map(str::to_owned),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{lines, saved_song};
    use crate::elements::Element;
    use crate::items::tests::of;
    use crate::nbt::{Compound, Tag};

    fn title(lines: &[Vec<Element>]) -> serde_json::Value {
        match &lines[0][1] {
            Element::Text(text) => text["with"].clone(),
            _ => serde_json::Value::Null,
        }
    }

    #[test]
    fn vanilla_disc_names_its_song() {
        let lines = lines(&of("minecraft:music_disc_cat", 1), None);
        assert_eq!(
            lines[0][0],
            Element::Item(of("minecraft:music_disc_cat", 1))
        );
        assert_eq!(
            lines[0][1],
            Element::Text(json!({
                "translate": "look.glance.playing",
                "with": [{ "translate": "jukebox_song.minecraft.cat" }]
            }))
        );
    }

    #[test]
    fn saved_component_names_the_song() {
        let record = |playable: Tag| {
            let components = Compound(vec![("minecraft:jukebox_playable".into(), playable)]);
            let record = Compound(vec![("components".into(), Tag::Compound(components))]);
            Compound(vec![("RecordItem".into(), Tag::Compound(record))])
        };
        assert_eq!(
            saved_song(&record(Tag::String("test:tune".into()))).as_deref(),
            Some("test:tune")
        );
        let playable = Compound(vec![("song".into(), Tag::String("test:other".into()))]);
        assert_eq!(
            saved_song(&record(Tag::Compound(playable))).as_deref(),
            Some("test:other")
        );
        assert_eq!(saved_song(&Compound::default()), None);
        assert_eq!(
            title(&lines(&of("test:disc", 1), Some("test:tune"))),
            json!([{ "translate": "jukebox_song.test.tune" }])
        );
    }

    #[test]
    fn other_records_fall_back_to_the_item_name() {
        assert_eq!(
            title(&lines(&of("test:disc", 1), None)),
            json!([{ "translate": "item.test.disc" }])
        );
    }
}
