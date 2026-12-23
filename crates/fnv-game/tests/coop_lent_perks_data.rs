//! The perks the original's companions lend, read from the masters' scripts (#9675,
//! `fnv_game::coop_perks::lent_by_scripts`).
//!
//! Needs the game data, which is never in the repository: set `FNVLAB_DATA_DIR` to the
//! game's `Data` folder with the base game and the story add-ons. Without it the test
//! prints why it was skipped and passes.

use fnv_esm::{LoadOrder, Plugin, Schema};
use fnv_game::coop_perks::{lent_by_scripts, lent_perks, COMPANION_PERKS};
use fnv_game::GameData;
use fnv_script::FunctionTable;
use fnv_sim::{FormId, RefTable};
use serde_json::Value as Json;
use std::path::{Path, PathBuf};

const MASTERS: [&str; 5] = ["FalloutNV.esm", "DeadMoney.esm", "HonestHearts.esm", "OldWorldBlues.esm", "LonesomeRoad.esm"];

fn data_dir() -> Option<PathBuf> {
    nvf_test_data::data_dir_with(&MASTERS)
}

fn load(dir: &Path) -> GameData {
    let plugins: Vec<Plugin> = MASTERS.iter().map(|m| Plugin::open(dir.join(m)).unwrap()).collect();
    let lo = LoadOrder::new(&plugins).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let schema = Schema::load_dir(root.join("schemas/fnv")).unwrap();
    let fp = root.join("schemas/script/functions.json");
    let j: Json = serde_json::from_str(&std::fs::read_to_string(&fp).unwrap()).unwrap();
    let refs = RefTable::build(&lo, &schema);
    GameData::build(&lo, &schema, FunctionTable::load(&fp).unwrap(), &j, &refs)
}

#[test]
fn the_masters_scripts_name_the_companions_perks_and_no_others() {
    let Some(dir) = data_dir() else { return };
    let data = load(&dir);
    let named: Vec<FormId> = COMPANION_PERKS.iter().map(|e| data.by_edid(e).unwrap_or_else(|| panic!("no perk {e}"))).collect();
    let found = lent_by_scripts(&data);
    let edid = |p: &FormId| data.edid_of.get(p).cloned().unwrap_or_else(|| p.to_string());
    let extra: Vec<String> = found.iter().filter(|p| !named.contains(p)).map(edid).collect();
    let missed: Vec<String> = named.iter().filter(|p| !found.contains(p)).map(edid).collect();
    eprintln!("lent perks: the scripts name {} of {}; only the list names {missed:?}", found.len() - extra.len(), named.len());
    assert!(extra.is_empty(), "the rule takes these for lent perks as well: {extra:?}");
    assert!(!found.is_empty(), "the rule reads the masters' hire and dismissal scripts");
    assert_eq!(lent_perks(&data), named);
}
