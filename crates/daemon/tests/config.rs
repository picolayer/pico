//! The example config in the README must stay valid.

use monism_core::Config;

#[test]
fn the_readme_example_config_parses() {
    let readme = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../README.md")).unwrap();
    let block = readme.split("```toml").nth(1).expect("a toml block").split("```").next().unwrap();
    let cfg: Config = toml::from_str(block).expect("README config parses");
    assert_eq!(cfg.silence_minutes, 20);
    assert_eq!(cfg.lead.via, monism_core::config::LeadVia::Auto);
    assert_eq!(cfg.lead.model.as_deref(), Some("opus"));
    assert_eq!(cfg.worker.model.as_deref(), Some("sonnet"));
    assert_eq!(cfg.worker.setting_sources.as_deref(), Some("project"));
    assert!(cfg.autonomy.allow_commands.contains(&"cargo test".to_string()));
    // Anything left out keeps its default.
    assert_eq!(cfg.aging_minutes, Config::default().aging_minutes);
}
