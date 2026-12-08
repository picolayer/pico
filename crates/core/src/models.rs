//! What the lead and its workers run on (Settings → Agents): the harness, the model and how
//! hard it thinks. Each one unset is the default: `pico.toml`, else the harness's own.

use crate::config::{Config, LeadConfig, LeadVia};
use pico_protocol::{ModelChoice, Models};
use pico_store::Store;

const MODELS: &str = "models";

/// The lead's harnesses: your Claude Code login, or the Messages API.
pub const LEAD_HARNESSES: [&str; 2] = ["claude-code", "api"];

/// As you set them; all defaults until you do.
pub async fn load(store: &Store) -> pico_store::Result<Models> {
    Ok(store.meta(MODELS).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `models` (names trimmed, blank ones unset, a lead harness that isn't one unset).
pub async fn save(store: &Store, models: &Models) -> pico_store::Result<Models> {
    let mut clean = Models { lead: clean(&models.lead), workers: clean(&models.workers) };
    clean.lead.harness = clean.lead.harness.filter(|h| LEAD_HARNESSES.contains(&h.as_str()));
    store.set_meta(MODELS, &serde_json::to_string(&clean).unwrap_or_default()).await?;
    Ok(clean)
}

fn clean(c: &ModelChoice) -> ModelChoice {
    let name = |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    ModelChoice { harness: name(&c.harness), model: name(&c.model), effort: c.effort }
}

/// The lead as `pico.toml` says, with what you chose in Settings over it.
pub fn lead_config(cfg: &LeadConfig, models: &Models) -> LeadConfig {
    let mut out = cfg.clone();
    match models.lead.harness.as_deref() {
        Some("claude-code") => out.via = LeadVia::ClaudeCode,
        Some("api") => out.via = LeadVia::Api,
        _ => {}
    }
    if let Some(m) = &models.lead.model {
        out.model = Some(m.clone());
    }
    if let Some(e) = models.lead.effort {
        out.effort = Some(e.as_str().into());
    }
    out
}

/// The agent new work goes to: the one chosen in Settings while it's configured, else the
/// default (`worker.backend`).
pub fn default_agent(cfg: &Config, models: &Models) -> String {
    models
        .workers
        .harness
        .as_deref()
        .and_then(|h| cfg.agent(h))
        .map_or_else(|| cfg.worker.backend.clone(), |a| a.name)
}

/// The model and effort a worker on `agent` runs with. The model chosen for workers goes to
/// agents of the same kind as the one chosen (model names are the harness's own), others keep
/// theirs; the effort goes to every agent.
pub fn worker_model(cfg: &Config, models: &Models, agent: &str) -> (Option<String>, Option<String>) {
    let own = cfg.agent(agent);
    let chosen = cfg.agent(&default_agent(cfg, models));
    let same_kind = matches!((&own, &chosen), (Some(a), Some(c)) if a.kind == c.kind);
    let model = models
        .workers
        .model
        .clone()
        .filter(|_| same_kind)
        .or_else(|| own.and_then(|a| a.model))
        .or_else(|| cfg.worker.model.clone());
    (model, models.workers.effort.map(|e| e.as_str().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AgentConfig;
    use pico_protocol::Effort;

    fn cfg() -> Config {
        let mut cfg = Config::default();
        cfg.worker.model = Some("sonnet".into());
        cfg.agents = vec![
            AgentConfig { name: "claude-work".into(), kind: "claude".into(), home: Some("/w".into()), model: None },
            AgentConfig { name: "codex".into(), kind: "codex".into(), home: None, model: Some("gpt-5-codex".into()) },
        ];
        cfg
    }

    #[test]
    fn work_goes_to_the_agent_chosen_with_its_model_and_effort() {
        let cfg = cfg();
        let none = Models::default();
        assert_eq!(default_agent(&cfg, &none), "claude");
        assert_eq!(worker_model(&cfg, &none, "claude"), (Some("sonnet".into()), None), "pico.toml's");

        let m = Models {
            workers: ModelChoice {
                harness: Some("claude-work".into()),
                model: Some("opus".into()),
                effort: Some(Effort::High),
            },
            ..Models::default()
        };
        assert_eq!(default_agent(&cfg, &m), "claude-work");
        assert_eq!(worker_model(&cfg, &m, "claude-work"), (Some("opus".into()), Some("high".into())));
        assert_eq!(worker_model(&cfg, &m, "claude").0.as_deref(), Some("opus"), "another Claude account");
        assert_eq!(worker_model(&cfg, &m, "codex"), (Some("gpt-5-codex".into()), Some("high".into())), "its own");

        let gone = Models { workers: ModelChoice { harness: Some("gone".into()), ..ModelChoice::default() }, ..m };
        assert_eq!(default_agent(&cfg, &gone), "claude", "an agent that isn't there any more");
    }

    #[test]
    fn the_lead_chosen_in_settings_goes_over_the_config() {
        let toml = LeadConfig { model: Some("sonnet".into()), ..LeadConfig::default() };
        let m = Models {
            lead: ModelChoice { harness: Some("api".into()), model: None, effort: Some(Effort::Max) },
            ..Models::default()
        };
        let lead = lead_config(&toml, &m);
        assert_eq!((lead.via, lead.model.as_deref(), lead.effort.as_deref()), (LeadVia::Api, Some("sonnet"), Some("max")));
        assert_eq!(lead_config(&toml, &Models::default()).via, LeadVia::Auto);
    }
}
