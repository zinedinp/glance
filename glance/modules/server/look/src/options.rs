//! The server options (`config.toml`, category `server`) that turn each
//! group of server lines on.

/// Which groups of lines the server adds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(clippy::struct_excessive_bools, reason = "one switch per option")]
pub struct Options {
    /// Containers, furnaces, brewing stands, hives, jukeboxes, the spawner's
    /// mob and decorated pots.
    pub contents: bool,
    pub comparator: bool,
    pub spawner: bool,
    pub lectern: bool,
    pub beacon: bool,
    pub enchanting: bool,
    pub campfire: bool,
    pub head: bool,
    pub custom_name: bool,
    pub brushable: bool,
    pub health: bool,
    pub armor: bool,
    pub effects: bool,
    pub owner: bool,
    pub age: bool,
    pub horse: bool,
    pub armor_stand: bool,
}

impl Options {
    /// The options as `on` tells them by id; an option it does not know is off.
    #[must_use]
    pub fn read(on: impl Fn(&str) -> Option<bool>) -> Self {
        let on = |id: &str| on(id).unwrap_or(false);
        Self {
            contents: on("server_contents"),
            comparator: on("server_comparator"),
            spawner: on("server_spawner"),
            lectern: on("server_lectern"),
            beacon: on("server_beacon"),
            enchanting: on("server_enchanting"),
            campfire: on("server_campfire"),
            head: on("server_head"),
            custom_name: on("server_custom_name"),
            brushable: on("server_brushable"),
            health: on("server_health"),
            armor: on("server_armor"),
            effects: on("server_effects"),
            owner: on("server_owner"),
            age: on("server_age"),
            horse: on("server_horse"),
            armor_stand: on("server_armor_stand"),
        }
    }

    /// Whether any block line is on.
    #[must_use]
    pub const fn any_block(&self) -> bool {
        self.contents
            || self.comparator
            || self.spawner
            || self.lectern
            || self.beacon
            || self.enchanting
            || self.campfire
            || self.head
            || self.custom_name
            || self.brushable
    }

    /// Whether any entity line is on.
    #[must_use]
    pub const fn any_entity(&self) -> bool {
        self.health
            || self.armor
            || self.effects
            || self.owner
            || self.age
            || self.horse
            || self.armor_stand
    }
}

#[cfg(test)]
mod tests {
    use super::Options;

    #[test]
    fn unknown_options_are_off() {
        let options = Options::read(|_| None);
        assert_eq!(options, Options::default());
        assert!(!options.any_block());
        assert!(!options.any_entity());
    }

    #[test]
    fn reads_each_option_by_id() {
        let options = Options::read(|id| Some(matches!(id, "server_beacon" | "server_owner")));
        assert!(options.beacon && options.owner);
        assert!(!options.contents && !options.health);
        assert!(options.any_block());
        assert!(options.any_entity());
    }

    /// Every id `read` asks for is an option of `config.toml`, on by default.
    #[test]
    fn ids_match_the_config() {
        let config = include_str!("../../../../config.toml");
        let asked = std::cell::RefCell::new(Vec::new());
        let _ = Options::read(|id| {
            asked.borrow_mut().push(id.to_owned());
            None
        });
        let asked = asked.into_inner();
        assert_eq!(asked.len(), 17);
        for id in asked {
            let entry = format!("id = \"{id}\"");
            let at = config.find(&entry);
            assert!(at.is_some(), "{id} is not in config.toml");
            let rest = &config[at.unwrap_or_default()..];
            let option = rest.split("[[").next().unwrap_or_default();
            assert!(
                option.contains("side = \"server\""),
                "{id} is a server option"
            );
            assert!(option.contains("default = true"), "{id} is on by default");
        }
    }
}
