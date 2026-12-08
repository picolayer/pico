//! Contexts: work, personal and so on, kept apart. Each says, in your words, what belongs to it
//! and which tools and accounts it uses (personal Notion through the `ntn` CLI, work Notion
//! through the MCP). The lead puts each ask in one and keeps to that context's tools. For now
//! that's a rule it follows; enforcing it (each context reaching only its own tools and data)
//! comes later.

use pico_protocol::LifeContext;
use pico_store::Store;

const KEY: &str = "contexts";

pub async fn load(store: &Store) -> pico_store::Result<Vec<LifeContext>> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
}

/// Keep `contexts` (blank ones dropped, names trimmed).
pub async fn save(store: &Store, contexts: &[LifeContext]) -> pico_store::Result<Vec<LifeContext>> {
    let clean: Vec<LifeContext> = contexts
        .iter()
        .map(|c| LifeContext { name: c.name.trim().to_string(), about: c.about.trim().to_string() })
        .filter(|c| !c.name.is_empty())
        .collect();
    store.set_meta(KEY, &serde_json::to_string(&clean).unwrap_or_else(|_| "[]".into())).await?;
    Ok(clean)
}

/// For a prompt: the contexts and how to keep them apart. None when there are none.
pub async fn for_prompt(store: &Store) -> pico_store::Result<Option<String>> {
    let contexts = load(store).await?;
    if contexts.is_empty() {
        return Ok(None);
    }
    let mut out = String::from(
        "CONTEXTS (the user's, kept apart: put each ask in one; use only its tools and accounts, and say \
         which in a worker's instructions and its `context`; never carry what's in one into another; ask when it's unclear)\n",
    );
    for c in &contexts {
        out.push_str(&format!("{}: {}\n", c.name, c.about));
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn contexts_are_kept_and_told_to_the_lead() {
        let store = Store::in_memory().await.unwrap();
        assert_eq!(for_prompt(&store).await.unwrap(), None);
        let saved = save(
            &store,
            &[
                LifeContext { name: " personal ".into(), about: "Notion through the `ntn` CLI".into() },
                LifeContext { name: "work".into(), about: "Notion through the Notion MCP".into() },
                LifeContext { name: " ".into(), about: "dropped".into() },
            ],
        )
        .await
        .unwrap();
        assert_eq!(saved.len(), 2);
        let prompt = for_prompt(&store).await.unwrap().unwrap();
        assert!(
            prompt.contains("personal: Notion through the `ntn` CLI\nwork: Notion through the Notion MCP"),
            "{prompt}"
        );
    }
}
