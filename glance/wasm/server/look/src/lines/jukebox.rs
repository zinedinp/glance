//! Jukebox: the record in it and its song.

use crate::elements::{Line, description_key, item, text, translate, translate_with};
use crate::items::{Stack, stack};
use crate::nbt::{Compound, Tag};

/// The record as an item, then the song it plays; none while empty.
pub fn lines(nbt: &Compound) -> Vec<Line> {
    let Some(record) = nbt.compound("RecordItem") else {
        return Vec::new();
    };
    let Some(disc) = stack(record) else {
        return Vec::new();
    };
    let title = song(record, &disc).map_or_else(
        || translate(&description_key("item", &disc.id)),
        |song| translate(&description_key("jukebox_song", &song)),
    );
    vec![vec![
        item(&disc),
        text(translate_with("look.glance.playing", vec![title])),
    ]]
}

/// The song id: the `jukebox_playable` component, else a vanilla disc's id.
fn song(record: &Compound, disc: &Stack) -> Option<String> {
    let component = record
        .compound("components")
        .and_then(|components| components.get("minecraft:jukebox_playable"));
    match component {
        Some(Tag::String(song)) => return Some(song.clone()),
        Some(Tag::Compound(playable)) => {
            if let Some(song) = playable.string("song") {
                return Some(song.to_owned());
            }
        }
        _ => {}
    }
    disc.id
        .strip_prefix("minecraft:music_disc_")
        .map(|song| format!("minecraft:{song}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::lines;
    use crate::elements::Line;
    use crate::nbt::{Compound, Tag};

    /// No lines at all.
    const NO_LINES: Vec<Line> = Vec::new();

    fn jukebox(record: Compound) -> Compound {
        Compound(vec![
            ("id".into(), Tag::String("minecraft:jukebox".into())),
            ("RecordItem".into(), Tag::Compound(record)),
        ])
    }

    fn record(id: &str, components: Compound) -> Compound {
        Compound(vec![
            ("id".into(), Tag::String(id.into())),
            ("count".into(), Tag::Int(1)),
            ("components".into(), Tag::Compound(components)),
        ])
    }

    #[test]
    fn vanilla_disc_names_its_song() {
        let nbt = jukebox(record("minecraft:music_disc_cat", Compound::default()));
        assert_eq!(
            json!(lines(&nbt)),
            json!([[
                { "item": "minecraft:music_disc_cat", "count": 1 },
                { "text": {
                    "translate": "look.glance.playing",
                    "with": [{ "translate": "jukebox_song.minecraft.cat" }]
                } }
            ]])
        );
    }

    #[test]
    fn component_names_the_song() {
        let playable = Compound(vec![(
            "minecraft:jukebox_playable".into(),
            Tag::String("test:tune".into()),
        )]);
        let nbt = jukebox(record("test:disc", playable));
        assert_eq!(
            lines(&nbt)[0][1]["text"]["with"],
            json!([{ "translate": "jukebox_song.test.tune" }])
        );
    }

    #[test]
    fn other_records_fall_back_to_the_item_name() {
        let nbt = jukebox(record("test:disc", Compound::default()));
        assert_eq!(
            lines(&nbt)[0][1]["text"]["with"],
            json!([{ "translate": "item.test.disc" }])
        );
        assert_eq!(lines(&Compound::default()), NO_LINES);
    }
}
