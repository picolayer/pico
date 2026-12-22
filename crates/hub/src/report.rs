//! What every run ends with (docs/model.md → Ephemeral agents): a fixed form, not prose, made for
//! a card and for whoever carries on. Its JSON Schema, which the agent must fill in, is generated
//! from these types: their comments are what the agent reads.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    // Described on `Report::status`: comments here would turn the schema's plain `enum` into a
    // `oneOf`, which agents follow less reliably.
    Done,
    Blocked,
    NeedsDecision,
    InProgress,
}

/// The structured report that ends every session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    /// done: finished, with proof. needs_decision: a choice is the user's to make. blocked: it
    /// can't go on. in_progress: stopping part-way for any other reason.
    pub status: Status,
    /// The headline: one short sentence, about 12 words at most. Details go in facts.
    pub summary: String,
    /// For whoever carries on, who sees nothing else of this session: what's done, what's left,
    /// where things are (files, branches, commands), what was decided and why, and what was tried
    /// or turned down.
    pub handover: String,
    /// If blocked: what's in the way, and who can clear it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocker: Option<String>,
    /// If needs_decision: what needs the user's judgment, in one short line. Never a list of the
    /// options: they're shown under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// If needs_decision: only what the user doesn't already know and needs for this choice:
    /// what's new or surprising, what caused it, what waits on it. 1 to 3 short sentences.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    /// If needs_decision: every real option, the one you'd pick first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<Choice>,
    /// If needs_decision: why you'd pick the first option, in one line. Leave it out when you
    /// wouldn't pick any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// If done: the proof, as a link to a pull request or a CI run, or the command that proves it
    /// and its result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<String>,
    /// Every check you ran to prove it (tests, build, lint, CI).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Check>,
    /// 2 to 6 key facts to scan instead of prose.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts: Vec<Finding>,
    /// 0 to 3 follow-ups of this work the user will likely want, each one press away, the likeliest
    /// first. Only what's left of it, never unrelated moves.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<NextStep>,
    /// The pull requests and issues this work is about or made, as URLs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<String>,
}

/// One option of a decision, laid out so it can be taken without asking more.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Choice {
    /// A few words: the option itself.
    pub label: String,
    /// What picking it does, in one short line.
    pub does: String,
    /// What speaks for it: cost, speed, risk, effort, who else it affects. A few words each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pros: Vec<String>,
    /// What speaks against it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cons: Vec<String>,
    /// True when it can't be undone.
    #[serde(default)]
    pub one_way: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Check {
    /// A few words: "unit tests", "build", "CI on the pull request".
    pub name: String,
    pub passed: bool,
    /// The result in one line; failing, what's wrong and how to fix it.
    pub result: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Reads {
    #[default]
    Plain,
    Ok,
    Bad,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Finding {
    /// A few words: "CI on main".
    pub label: String,
    /// A short value: "passing", "7 commits behind".
    pub value: String,
    /// ok when it's good news, bad when it's bad news.
    #[serde(default)]
    pub reads: Reads,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NextStep {
    /// A few words, as an action: "Open a pull request", "Pull the latest main".
    pub label: String,
    /// One plain line: what will be true after it.
    pub result: String,
    /// What to do, complete, for someone who has only your handover.
    pub instructions: String,
}

/// The JSON Schema of `T`, for an agent's structured output: every part written out in place
/// (agents' validators differ in how they follow `$ref`).
pub fn schema_of<T: JsonSchema>() -> Value {
    let settings = schemars::generate::SchemaSettings::draft07().with(|s| {
        s.inline_subschemas = true;
        s.meta_schema = None;
    });
    let mut schema = settings.into_generator().into_root_schema_for::<T>().to_value();
    if let Some(o) = schema.as_object_mut() {
        o.remove("title");
    }
    schema
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    #[test]
    fn the_form_an_agent_fills_in_says_what_each_part_is_for_with_nothing_to_look_up() {
        let schema = schema_of::<Report>();
        let text = schema.to_string();
        assert!(!text.contains("$ref"), "{text}");
        assert_eq!(schema["required"], serde_json::json!(["status", "summary", "handover"]));
        assert_eq!(
            schema["properties"]["status"]["enum"],
            serde_json::json!(["done", "blocked", "needs_decision", "in_progress"])
        );
        assert!(schema["properties"]["handover"]["description"].as_str().unwrap().contains("whoever carries on"));
    }

    #[test]
    fn a_report_with_only_what_it_must_say_is_one() {
        let r: Report =
            serde_json::from_str(r#"{"status":"done","summary":"Fixed it","handover":"All done."}"#).unwrap();
        assert_eq!((r.status, r.options.len(), r.proof), (Status::Done, 0, None));
    }
}
