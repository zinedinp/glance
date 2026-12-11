//! Checks of the mod's data next to the module: every rule and the panel
//! file parse, their conditions read, and every text key and option they
//! name exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The mod folder (`glance/`), three levels above the crate.
fn mod_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

type Checked = Result<(), String>;

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn json(path: &Path) -> Result<Value, String> {
    serde_json::from_str(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

/// The rule files, by name.
fn rules() -> Result<Vec<(String, Value)>, String> {
    let dir = mod_dir().join("data/glance/look");
    let mut rules = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|ext| ext == "json") {
            rules.push((path.display().to_string(), json(&path)?));
        }
    }
    rules.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(rules)
}

/// The option ids of `config.toml`.
fn options() -> Result<BTreeSet<String>, String> {
    Ok(read(&mod_dir().join("config.toml"))?
        .lines()
        .filter_map(|line| line.strip_prefix("id = \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .map(str::to_owned)
        .collect())
}

/// The keys of a lang file.
fn lang(name: &str) -> Result<BTreeSet<String>, String> {
    match json(&mod_dir().join("assets/glance/lang").join(name))? {
        Value::Object(map) => Ok(map.keys().cloned().collect()),
        _ => Err(format!("{name} is no object")),
    }
}

/// Whether `text` is a whole key under `prefix`, not the prefix alone.
fn is_key(text: &str, prefix: &str) -> bool {
    text.len() > prefix.len() && text.starts_with(prefix) && !text.contains(' ')
}

/// The operands of a condition as the look engine reads it (`a`, `!a`,
/// `a OP b`, joined by `&&` and `||`); an error says what does not parse.
fn operands(condition: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for group in condition.split("||") {
        for atom in group.split("&&") {
            let atom = atom.trim();
            let parts: Vec<&str> = ["==", "!=", "<=", ">=", "<", ">"]
                .iter()
                .find_map(|op| atom.split_once(op).map(|(l, r)| vec![l.trim(), r.trim()]))
                .unwrap_or_else(|| vec![atom.strip_prefix('!').unwrap_or(atom).trim()]);
            for part in parts {
                let quoted = part.len() >= 2 && part.starts_with('\'') && part.ends_with('\'');
                let name = part
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | ':' | '/' | '#' | '-'));
                if part.is_empty() || !(quoted || name) {
                    return Err(format!("`{part}` in `{condition}`"));
                }
                if !quoted && part.parse::<f64>().is_err() && part != "true" && part != "false" {
                    out.push(part.to_owned());
                }
            }
        }
    }
    Ok(out)
}

/// Every `translate` key and element `if` under `value`.
fn walk(value: &Value, keys: &mut Vec<String>, conditions: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, item) in map {
                match (key.as_str(), item) {
                    ("translate", Value::String(k)) => keys.push(k.clone()),
                    ("if", Value::String(c)) => conditions.push(c.clone()),
                    _ => walk(item, keys, conditions),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| walk(item, keys, conditions)),
        _ => {}
    }
}

#[test]
fn rules_parse_and_name_what_exists() -> Checked {
    let options = options()?;
    let (en, de) = (lang("en_us.json")?, lang("de_de.json")?);
    let rules = rules()?;
    assert!(rules.len() >= 10, "{} rules", rules.len());
    for (name, rule) in &rules {
        let targets = ["blocks", "fluids", "entities"]
            .iter()
            .filter_map(|key| rule.get(*key)?.as_array())
            .flatten()
            .count();
        assert!(targets > 0, "{name}: no blocks, fluids or entities");
        let lines = rule["lines"].as_array().map_or(&[][..], Vec::as_slice);
        assert!(!lines.is_empty(), "{name}: no lines");
        assert!(
            lines.iter().all(Value::is_array),
            "{name}: a line is no list"
        );
        let (mut keys, mut conditions) = (Vec::new(), Vec::new());
        walk(&rule["lines"], &mut keys, &mut conditions);
        if let Some(condition) = rule.get("if").and_then(Value::as_str) {
            conditions.push(condition.to_owned());
        }
        for condition in conditions {
            operands(&condition).map_err(|e| format!("{name}: {e}"))?;
        }
        if let Some(enabled) = rule.get("enabled_if").and_then(Value::as_str) {
            for option in operands(enabled).map_err(|e| format!("{name}: {e}"))? {
                assert!(options.contains(&option), "{name}: no option {option}");
            }
        }
        for key in keys.iter().filter(|k| is_key(k, "look.glance.")) {
            assert!(
                en.contains(key) && de.contains(key),
                "{name}: {key} untranslated"
            );
        }
    }
    Ok(())
}

#[test]
fn panel_options_exist() -> Checked {
    let panel = json(&mod_dir().join("data/glance/look_panel.json"))?;
    let options = options()?;
    let named = panel["options"].as_object().map(|o| o.values().count());
    assert_eq!(named, Some(8));
    for (field, option) in panel["options"].as_object().into_iter().flatten() {
        let option = option.as_str().unwrap_or_default();
        assert!(
            options.contains(option),
            "panel {field}: no option {option}"
        );
    }
    Ok(())
}

#[test]
fn lang_files_match_and_cover_the_config_and_code() -> Checked {
    let (en, de) = (lang("en_us.json")?, lang("de_de.json")?);
    assert_eq!(en, de, "en_us and de_de have other keys");
    let config = read(&mod_dir().join("config.toml"))?;
    for key in config.split('"').filter(|s| is_key(s, "config.glance.")) {
        assert!(en.contains(key), "config.toml: {key} untranslated");
    }
    let mut sources = vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(path) = sources.pop() {
        if path.is_dir() {
            let entries = fs::read_dir(&path).map_err(|e| e.to_string())?;
            sources.extend(entries.flatten().map(|e| e.path()));
            continue;
        }
        let code = read(&path)?;
        for key in code.split('"').filter(|s| is_key(s, "look.glance.")) {
            assert!(en.contains(key), "{}: {key} untranslated", path.display());
        }
    }
    Ok(())
}

/// `value` with every `{"value": source}` swapped for `text`, as the look
/// engine fills a rule's line.
fn fill(value: &Value, source: &str, text: &str) -> Value {
    match value {
        Value::Object(map) if map.get("value").and_then(Value::as_str) == Some(source) => {
            Value::from(text)
        }
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), fill(item, source, text)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(|i| fill(i, source, text)).collect()),
        other => other.clone(),
    }
}

/// The client's owner line is the very line the server module sends, at its
/// order, so Melon shows it once and the server's only stands in when the
/// client has no name.
#[test]
fn the_owner_rule_shows_the_servers_owner_line() -> Checked {
    use crate::elements::Element;
    let rule = json(&mod_dir().join("data/glance/look/owner.json"))?;
    assert_eq!(rule["order"], crate::lines::ORDER);
    assert_eq!(rule["if"], "entity.owner");
    let client = fill(&rule["lines"][0][0]["text"], "entity.owner", "Alex");
    let server = crate::entity::owner("Alex");
    match server.as_slice() {
        [line] => match line.as_slice() {
            [Element::Text(text)] => assert_eq!(&client, text),
            other => return Err(format!("server line {other:?}")),
        },
        other => return Err(format!("server lines {other:?}")),
    }
    Ok(())
}

#[test]
fn conditions_read_like_the_engine() {
    assert_eq!(
        operands("block.age < block.age.max && !harvest.ok || x == 'a b'"),
        Ok(vec![
            "block.age".to_owned(),
            "block.age.max".to_owned(),
            "harvest.ok".to_owned(),
            "x".to_owned()
        ])
    );
    assert!(operands("a & b").is_err());
    assert!(operands("").is_err());
}
