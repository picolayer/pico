//! The modes of Pico's camera on the iPhone: what happens with what you take. Pico's own (Ask,
//! Describe, Find similar) and yours ("Translate the menu"). Kept here, on the Mac: the iPhone
//! shows and edits them, and the lead adds, changes or removes one when you ask it to.

use pico_protocol::CameraMode;
use pico_store::{Store, StoreError};

const KEY: &str = "camera_modes";
/// At most this many modes; more don't fit a swipe.
pub const MAX: usize = 10;
/// What a mode shows when it has no symbol, or one that isn't an SF Symbol's name.
pub const DEFAULT_SYMBOL: &str = "sparkles";
const NAME_MAX: usize = 20;
const SYMBOL_MAX: usize = 60;
const PROMPT_MAX: usize = 300;
/// The mode that sends nothing with the photo: it's attached to the prompt for you to write.
const ASK: &str = "ask";
const BUILT_IN: [&str; 3] = [ASK, "describe", "similar"];

#[derive(Debug, thiserror::Error)]
pub enum CameraError {
    #[error(transparent)]
    Store(#[from] StoreError),
    /// Something that makes sense to show as is ("at most 10 camera modes; remove one first").
    #[error("{0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, CameraError>;

fn mode(id: &str, name: &str, symbol: &str, prompt: &str) -> CameraMode {
    CameraMode { id: id.into(), name: name.into(), symbol: symbol.into(), prompt: prompt.into() }
}

/// Pico's own modes, what the camera has until you change them.
pub fn defaults() -> Vec<CameraMode> {
    vec![
        mode(ASK, "Ask", "text.bubble", ""),
        mode("describe", "Describe", "text.viewfinder", "Describe what's in this."),
        mode(
            "similar",
            "Find similar",
            "magnifyingglass",
            "Find things like what's in this online: what it is, where to buy it, and roughly what it costs.",
        ),
    ]
}

/// The modes as saved, or Pico's own when nothing is.
pub async fn load(store: &Store) -> pico_store::Result<Vec<CameraMode>> {
    Ok(store.meta(KEY).await?.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_else(defaults))
}

/// Keep `modes` as you left them: names tidied (blank ones dropped, the same name again kept
/// once), symbols that aren't an SF Symbol's name made [`DEFAULT_SYMBOL`], Ask first and sending
/// nothing, and new ones numbered (`m1`, `m2`…). More than [`MAX`] is an error.
pub async fn save(store: &Store, modes: &[CameraMode]) -> Result<Vec<CameraMode>> {
    let old = load(store).await?;
    let clean = normalize(&old, modes)?;
    store.set_meta(KEY, &serde_json::to_string(&clean).unwrap_or_else(|_| "[]".into())).await?;
    Ok(clean)
}

/// For the lead: add or change the mode called `name` (whatever its case), or remove it.
pub async fn set(
    store: &Store,
    name: &str,
    symbol: Option<&str>,
    prompt: &str,
    remove: bool,
) -> Result<Vec<CameraMode>> {
    let name = clip(name, NAME_MAX);
    if name.is_empty() {
        return Err(CameraError::Invalid("a camera mode needs a name".into()));
    }
    let symbol = symbol.map(str::trim).filter(|s| !s.is_empty());
    let mut modes = load(store).await?;
    let at = modes.iter().position(|m| m.name.to_lowercase() == name.to_lowercase());
    match (at, remove) {
        (Some(i), true) if modes[i].id == ASK => {
            return Err(CameraError::Invalid(format!("{} can't be removed", modes[i].name)));
        }
        (Some(i), true) => {
            modes.remove(i);
        }
        (None, true) => return Err(CameraError::Invalid(format!("there's no camera mode called {name:?}"))),
        (Some(i), false) => {
            let m = &mut modes[i];
            m.name = name;
            if let Some(symbol) = symbol {
                m.symbol = symbol.to_string();
            }
            m.prompt = prompt.to_string();
        }
        (None, false) if modes.len() >= MAX => {
            return Err(CameraError::Invalid(format!("at most {MAX} camera modes; remove one first")));
        }
        (None, false) => modes.push(CameraMode {
            id: String::new(),
            name,
            symbol: symbol.unwrap_or(DEFAULT_SYMBOL).to_string(),
            prompt: prompt.to_string(),
        }),
    }
    save(store, &modes).await
}

/// `modes` tidied, given the `old` ones (whose numbers new ones go above).
fn normalize(old: &[CameraMode], modes: &[CameraMode]) -> Result<Vec<CameraMode>> {
    let mut out: Vec<CameraMode> = vec![];
    for m in modes {
        let name = clip(&m.name, NAME_MAX);
        if name.is_empty() || out.iter().any(|o| o.name.to_lowercase() == name.to_lowercase()) {
            continue;
        }
        let symbol = m.symbol.trim();
        let symbol = if is_symbol(symbol) { symbol.to_string() } else { DEFAULT_SYMBOL.to_string() };
        out.push(CameraMode { id: m.id.trim().to_string(), name, symbol, prompt: clip(&m.prompt, PROMPT_MAX) });
    }
    // Ask is always there, first, and sends nothing.
    let ask = match out.iter().position(|m| m.id == ASK) {
        Some(i) => out.remove(i),
        None => defaults().remove(0),
    };
    out.insert(0, CameraMode { prompt: String::new(), ..ask });
    if out.len() > MAX {
        return Err(CameraError::Invalid(format!("at most {MAX} camera modes")));
    }
    // Ids: Pico's own and yours stay (each once); anything else is a new one of yours, numbered
    // above every number in use, before or now.
    let known = |id: &str| BUILT_IN.contains(&id) || number(id).is_some();
    let mut next = old.iter().chain(&out).filter_map(|m| number(&m.id)).max().map_or(0, u64::from);
    let mut seen: Vec<String> = vec![];
    for m in &mut out {
        if !known(&m.id) || seen.contains(&m.id) {
            next += 1;
            m.id = format!("m{next}");
        }
        seen.push(m.id.clone());
    }
    Ok(out)
}

/// `m7` → 7: one of yours.
fn number(id: &str) -> Option<u32> {
    let n = id.strip_prefix('m')?;
    if n.is_empty() || n.starts_with('0') || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    n.parse().ok()
}

/// An SF Symbol's name: lowercase words and digits, joined by dots ("fork.knife").
fn is_symbol(s: &str) -> bool {
    s.len() <= SYMBOL_MAX
        && s.split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// On one line, at most `max` characters.
fn clip(text: &str, max: usize) -> String {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    one.chars().take(max).collect::<String>().trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(modes: &[CameraMode]) -> Vec<&str> {
        modes.iter().map(|m| m.id.as_str()).collect()
    }

    fn names(modes: &[CameraMode]) -> Vec<&str> {
        modes.iter().map(|m| m.name.as_str()).collect()
    }

    fn yours(name: &str, symbol: &str, prompt: &str) -> CameraMode {
        mode("", name, symbol, prompt)
    }

    #[tokio::test]
    async fn pico_s_own_until_you_change_them() {
        let store = Store::in_memory().await.unwrap();
        let modes = load(&store).await.unwrap();
        assert_eq!(ids(&modes), ["ask", "describe", "similar"]);
        assert_eq!(names(&modes), ["Ask", "Describe", "Find similar"]);
        assert_eq!(modes[0].prompt, "", "Ask sends nothing");
        assert_eq!(normalize(&[], &defaults()).unwrap(), defaults(), "they're tidy as they are");
    }

    #[test]
    fn names_are_tidied_blank_ones_dropped_and_the_same_one_kept_once() {
        let out = normalize(
            &[],
            &[
                yours("  Translate \n the   menu ", "translate", "Translate it"),
                yours("   ", "leaf", "dropped"),
                yours("TRANSLATE THE MENU", "leaf", "the same name again: dropped"),
                yours("A name far longer than twenty characters", "leaf", ""),
            ],
        )
        .unwrap();
        assert_eq!(names(&out), ["Ask", "Translate the menu", "A name far longer th"]);
        assert_eq!(out[1].prompt, "Translate it");
    }

    #[test]
    fn a_symbol_that_isnt_an_sf_symbol_s_name_becomes_sparkles() {
        let symbols =
            ["fork.knife", "text.viewfinder", "0.circle", "Fork.Knife", "fork..knife", ".leaf", "leaf.", "a b", ""];
        let modes: Vec<CameraMode> =
            symbols.iter().enumerate().map(|(i, s)| yours(&format!("Mode {i}"), s, "")).collect();
        let out = normalize(&[], &modes).unwrap();
        assert_eq!(
            out[1..].iter().map(|m| m.symbol.as_str()).collect::<Vec<_>>(),
            [
                "fork.knife",
                "text.viewfinder",
                "0.circle",
                "sparkles",
                "sparkles",
                "sparkles",
                "sparkles",
                "sparkles",
                "sparkles"
            ]
        );
        let sixty = format!("{}.b", "a".repeat(58));
        assert_eq!(normalize(&[], &[yours("Long", &sixty, "")]).unwrap()[1].symbol, sixty, "60 is fine");
        let more = format!("a{sixty}");
        assert_eq!(normalize(&[], &[yours("Long", &more, "")]).unwrap()[1].symbol, "sparkles", "61 isn't");
    }

    #[test]
    fn prompts_are_on_one_line_and_clipped() {
        let out = normalize(&[], &[yours("Long", "leaf", &format!("Say\n\n{}", "x".repeat(400)))]).unwrap();
        assert!(out[1].prompt.starts_with("Say xxx"));
        assert_eq!(out[1].prompt.chars().count(), 300);
    }

    #[test]
    fn ask_is_always_there_first_and_sends_nothing() {
        let mut ask = defaults().remove(0);
        ask.name = "Just ask".into();
        ask.prompt = "Something".into();
        let out = normalize(&[], &[yours("Menu", "leaf", "Translate"), ask]).unwrap();
        assert_eq!(ids(&out), ["ask", "m1"]);
        assert_eq!((out[0].name.as_str(), out[0].prompt.as_str()), ("Just ask", ""), "renamed, but it sends nothing");

        let out = normalize(&[], &[yours("Menu", "leaf", "Translate")]).unwrap();
        assert_eq!(out[0], defaults()[0], "left out: put back");
        assert_eq!(normalize(&[], &[]).unwrap(), [defaults()[0].clone()]);
    }

    #[test]
    fn pico_s_own_may_be_changed_or_removed() {
        let mut modes = defaults();
        modes[1].name = "What's this".into();
        modes[1].prompt = "What is this?".into();
        modes.remove(2);
        let out = normalize(&defaults(), &modes).unwrap();
        assert_eq!(ids(&out), ["ask", "describe"]);
        assert_eq!((out[1].name.as_str(), out[1].prompt.as_str()), ("What's this", "What is this?"));
    }

    #[test]
    fn new_ones_are_numbered_above_every_number_in_use() {
        let old = vec![mode("ask", "Ask", "text.bubble", ""), mode("m4", "Old", "leaf", "")];
        let out = normalize(
            &old,
            &[
                mode("m2", "Kept", "leaf", ""),
                yours("New", "leaf", ""),
                mode("whatever", "Unknown id", "leaf", ""),
                mode("m2", "Same id again", "leaf", ""),
                mode("m01", "Not a number", "leaf", ""),
                mode("m+9", "Nor this", "leaf", ""),
            ],
        )
        .unwrap();
        assert_eq!(ids(&out), ["ask", "m2", "m5", "m6", "m7", "m8", "m9"], "above m4, which is gone now");
        let again = normalize(&out, &out).unwrap();
        assert_eq!(again, out, "saved again: the same");
    }

    #[test]
    /// The iPhone's own copy of the defaults (`CameraMode.defaults`, its test
    /// `picosOwnModesAreTheMacs`) decodes from exactly this.
    fn the_defaults_are_the_iphones() {
        let json = serde_json::to_string(&defaults()).unwrap();
        assert_eq!(
            json,
            r#"[{"id":"ask","name":"Ask","symbol":"text.bubble","prompt":""},{"id":"describe","name":"Describe","symbol":"text.viewfinder","prompt":"Describe what's in this."},{"id":"similar","name":"Find similar","symbol":"magnifyingglass","prompt":"Find things like what's in this online: what it is, where to buy it, and roughly what it costs."}]"#
        );
    }

    #[test]
    fn at_most_ten() {
        let ten: Vec<CameraMode> = (0..9).map(|i| yours(&format!("Mode {i}"), "leaf", "")).collect();
        assert_eq!(normalize(&[], &ten).unwrap().len(), MAX, "nine and Ask");
        let eleven: Vec<CameraMode> = (0..10).map(|i| yours(&format!("Mode {i}"), "leaf", "")).collect();
        assert!(matches!(normalize(&[], &eleven), Err(CameraError::Invalid(e)) if e == "at most 10 camera modes"));
    }

    #[tokio::test]
    async fn the_lead_adds_changes_and_removes_them_by_name() {
        let store = Store::in_memory().await.unwrap();
        let modes = set(&store, "Menu", Some("fork.knife"), "Translate the menu in this photo into English", false)
            .await
            .unwrap();
        assert_eq!(ids(&modes), ["ask", "describe", "similar", "m1"]);
        assert_eq!(modes[3].symbol, "fork.knife");
        assert_eq!(load(&store).await.unwrap(), modes, "kept");

        let modes = set(&store, "menu", None, "Translate it into German", false).await.unwrap();
        assert_eq!(ids(&modes), ["ask", "describe", "similar", "m1"], "the same one, by its name");
        assert_eq!(
            (modes[3].name.as_str(), modes[3].symbol.as_str(), modes[3].prompt.as_str()),
            ("menu", "fork.knife", "Translate it into German")
        );
        let modes = set(&store, "Plant", None, "What plant is this?", false).await.unwrap();
        assert_eq!((modes[4].id.as_str(), modes[4].symbol.as_str()), ("m2", "sparkles"));

        let modes = set(&store, "MENU", None, "", true).await.unwrap();
        assert_eq!(ids(&modes), ["ask", "describe", "similar", "m2"]);
        let modes = set(&store, "Find similar", None, "", true).await.unwrap();
        assert_eq!(ids(&modes), ["ask", "describe", "m2"], "Pico's own may go");
        let modes = set(&store, "Menu", None, "Translate", false).await.unwrap();
        assert_eq!(modes[3].id, "m3", "above every number in use");

        let no = |r: Result<Vec<CameraMode>>| match r {
            Err(CameraError::Invalid(e)) => e,
            other => panic!("{other:?}"),
        };
        assert_eq!(no(set(&store, "ask", None, "", true).await), "Ask can't be removed");
        assert_eq!(no(set(&store, "Nope", None, "", true).await), "there's no camera mode called \"Nope\"");
        assert_eq!(no(set(&store, "  ", None, "x", false).await), "a camera mode needs a name");
        for i in 0..6 {
            set(&store, &format!("Mode {i}"), None, "", false).await.unwrap();
        }
        assert_eq!(load(&store).await.unwrap().len(), MAX);
        assert_eq!(no(set(&store, "One more", None, "", false).await), "at most 10 camera modes; remove one first");
        set(&store, "Mode 0", None, "changed", false).await.expect("changing one is fine at ten");
    }
}
