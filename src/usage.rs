//! Remembers which suggestions you accept so your favourites come first.
//! Only names defined by specs are stored, never anything you typed.
use crate::engine::{config_dir, Item, Kind};
use std::{cmp::Reverse, collections::HashMap, fs, path::PathBuf};

pub fn path() -> PathBuf {
    config_dir().join("usage")
}

#[derive(Default)]
pub struct Usage(HashMap<(String, String), u32>);

impl Usage {
    pub fn load() -> Usage {
        let text = fs::read_to_string(path()).unwrap_or_default();
        Usage(
            text.lines()
                .filter_map(|l| {
                    let mut f = l.splitn(3, '\t');
                    let n = f.next()?.parse().ok()?;
                    Some(((f.next()?.into(), f.next()?.into()), n))
                })
                .collect(),
        )
    }

    /// Top-level commands share one context, whatever was typed so far.
    fn key(cmd: &str, item: &Item) -> (String, String) {
        let cmd = if item.kind == Kind::Cmd { "" } else { cmd };
        (cmd.into(), item.value.clone())
    }

    fn add(&mut self, cmd: &str, item: &Item) -> bool {
        let named = matches!(item.kind, Kind::Cmd | Kind::Sub | Kind::Flag | Kind::Short);
        if named {
            *self.0.entry(Self::key(cmd, item)).or_insert(0) += 1;
        }
        named
    }

    /// Stable: anything never used keeps the order the spec gave it.
    pub fn sort(&self, cmd: &str, items: &mut [Item]) {
        items.sort_by_cached_key(|i| Reverse(self.0.get(&Self::key(cmd, i)).copied().unwrap_or(0)));
    }
}

pub fn record(cmd: &str, item: &Item) {
    let mut used = Usage::load();
    if used.add(cmd, item) {
        let text: String = used
            .0
            .iter()
            .map(|((c, v), n)| format!("{n}\t{c}\t{v}\n"))
            .collect();
        let _ = fs::create_dir_all(config_dir());
        let _ = fs::write(path(), text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Specs;

    #[test]
    fn favourites_come_first() {
        let mut items = Specs::load().suggest("git ", false).1;
        let last = items.last().unwrap().clone();
        let mut used = Usage::default();
        assert!(used.add("git", &last));
        used.sort("git", &mut items);
        assert_eq!(items[0].value, last.value);
    }
}
