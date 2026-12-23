//! The form of a turn's last message, as OpenAI's structured outputs take one.
//!
//! They accept only strict schemas: every property required, the optional ones nullable. What
//! comes back has a null for everything not said, dropped again so it reads as absent.

use serde_json::{Map, Value, json};
use std::collections::HashSet;

/// `schema` in the strict form OpenAI's structured outputs require: every object closed
/// (`additionalProperties: false`) with all its properties required, the ones that weren't made
/// nullable instead. `oneOf` becomes `anyOf`, a lone `allOf` is inlined, and keywords strict mode
/// rejects (`format`, `default`, …) are dropped; that only loosens the schema. Map-like objects
/// (`additionalProperties: {schema}`) can't be expressed and come out closed and empty.
pub(super) fn strict(schema: &Value) -> Value {
    let mut strict = schema.clone();
    make_strict(&mut strict);
    strict
}

/// Keywords strict structured outputs reject.
const UNSUPPORTED_KEYWORDS: &[&str] = &[
    "$schema",
    "default",
    "examples",
    "format",
    "uniqueItems",
    "contains",
    "minContains",
    "maxContains",
    "unevaluatedItems",
    "patternProperties",
    "propertyNames",
    "minProperties",
    "maxProperties",
    "unevaluatedProperties",
    "dependentRequired",
    "dependentSchemas",
    "if",
    "then",
    "else",
    "not",
];

fn make_strict(schema: &mut Value) {
    let Value::Object(obj) = schema else { return };
    // A lone `allOf` (how some generators attach a description to a `$ref`) is just its schema.
    while matches!(obj.get("allOf"), Some(Value::Array(all)) if all.len() == 1)
        && let Some(Value::Array(mut all)) = obj.remove("allOf")
        && let Some(Value::Object(inner)) = all.pop()
    {
        for (key, value) in inner {
            obj.entry(key).or_insert(value);
        }
    }
    for keyword in UNSUPPORTED_KEYWORDS {
        obj.remove(*keyword);
    }
    if let Some(Value::Array(one_of)) = obj.remove("oneOf") {
        match obj.get_mut("anyOf") {
            Some(Value::Array(any_of)) => any_of.extend(one_of),
            _ => {
                obj.insert("anyOf".into(), Value::Array(one_of));
            }
        }
    }
    for key in ["anyOf", "allOf", "prefixItems"] {
        if let Some(Value::Array(subs)) = obj.get_mut(key) {
            subs.iter_mut().for_each(make_strict);
        }
    }
    match obj.get_mut("items") {
        Some(Value::Array(subs)) => subs.iter_mut().for_each(make_strict),
        Some(sub) => make_strict(sub),
        None => {}
    }
    for key in ["$defs", "definitions"] {
        if let Some(Value::Object(defs)) = obj.get_mut(key) {
            defs.values_mut().for_each(make_strict);
        }
    }
    if is_object_schema(obj) {
        let required: HashSet<String> = obj
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let mut names = Vec::new();
        if let Value::Object(props) = obj.entry("properties").or_insert_with(|| json!({})) {
            for (name, prop) in props.iter_mut() {
                make_strict(prop);
                if !required.contains(name) {
                    make_nullable(prop);
                }
                names.push(Value::String(name.clone()));
            }
        }
        obj.insert("required".into(), Value::Array(names));
        obj.insert("additionalProperties".into(), Value::Bool(false));
    }
}

fn is_object_schema(obj: &Map<String, Value>) -> bool {
    match obj.get("type") {
        Some(Value::String(t)) => t == "object",
        Some(Value::Array(types)) => types.iter().any(|t| t == "object"),
        _ => obj.contains_key("properties"),
    }
}

/// Whether `schema` already lets a value be null.
fn accepts_null(schema: &Value) -> bool {
    let null_type = match schema.get("type") {
        Some(Value::String(t)) => t == "null",
        Some(Value::Array(types)) => types.iter().any(|t| t == "null"),
        _ => false,
    };
    let enum_allows = schema.get("enum").and_then(Value::as_array).is_none_or(|values| values.contains(&Value::Null));
    (null_type && enum_allows)
        || schema.get("anyOf").and_then(Value::as_array).is_some_and(|subs| subs.iter().any(accepts_null))
}

/// Let `schema` also be null: `"type": [t, "null"]` (and `null` in its `enum`), a null branch in
/// its `anyOf`, or else wrapped as `anyOf: [schema, {type: null}]`.
fn make_nullable(schema: &mut Value) {
    if accepts_null(schema) {
        return;
    }
    let Value::Object(obj) = schema else { return };
    if let Some(Value::Array(any_of)) = obj.get_mut("anyOf") {
        any_of.push(json!({"type": "null"}));
        return;
    }
    let plain = !obj.contains_key("const") && !obj.contains_key("$ref");
    match obj.get_mut("type") {
        Some(Value::Array(types)) if plain => {
            if !types.iter().any(|t| t == "null") {
                types.push(json!("null"));
            }
        }
        Some(t @ Value::String(_)) if plain => *t = json!([t.take(), "null"]),
        _ => {
            *schema = json!({"anyOf": [schema.take(), {"type": "null"}]});
            return;
        }
    }
    if let Some(Value::Array(values)) = obj.get_mut("enum")
        && !values.contains(&Value::Null)
    {
        values.push(Value::Null);
    }
}

/// Remove null-valued fields from every object, so what strict mode made nullable reads as
/// absent again (`#[serde(default)]` fields deserialize as before).
fn drop_nulls(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|_, v| !v.is_null());
            map.values_mut().for_each(drop_nulls);
        }
        Value::Array(items) => items.iter_mut().for_each(drop_nulls),
        _ => {}
    }
}

/// The turn's final message as structured output, when it is JSON.
pub(super) fn read(text: &str) -> Option<Value> {
    let mut value = serde_json::from_str::<Value>(text.trim()).ok()?;
    drop_nulls(&mut value);
    Some(value)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests should fail loudly")]

    use super::*;

    /// Every object in `schema` is closed and requires all its properties.
    fn assert_strict(schema: &Value, at: &str) {
        match schema {
            Value::Object(obj) => {
                if is_object_schema(obj) {
                    assert_eq!(obj.get("additionalProperties"), Some(&json!(false)), "open object at {at}");
                    let props: Vec<&String> = obj["properties"].as_object().unwrap().keys().collect();
                    let required: Vec<&str> =
                        obj["required"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect();
                    assert_eq!(props, required, "not all required at {at}");
                }
                for keyword in UNSUPPORTED_KEYWORDS {
                    assert!(!obj.contains_key(*keyword), "{keyword} left at {at}");
                }
                for (k, v) in obj {
                    assert_strict(v, &format!("{at}/{k}"));
                }
            }
            Value::Array(items) => items.iter().enumerate().for_each(|(i, v)| assert_strict(v, &format!("{at}/{i}"))),
            _ => {}
        }
    }

    #[test]
    fn optional_properties_become_required_and_nullable() {
        let schema = json!({
            "type": "object",
            "properties": {
                "status": {"type": "string", "enum": ["done", "blocked"]},
                "note": {"type": "string", "format": "uri", "default": null},
                "tone": {"type": "string", "enum": ["ok", "bad"]},
                "count": {"type": ["integer", "null"]},
                "tags": {"type": "array", "items": {"type": "string"}},
            },
            "required": ["status"],
        });
        let made = strict(&schema);
        assert_eq!(made["required"], json!(["count", "note", "status", "tags", "tone"]));
        assert_eq!(made["additionalProperties"], json!(false));
        assert_eq!(made["properties"]["status"], json!({"type": "string", "enum": ["done", "blocked"]}));
        assert_eq!(made["properties"]["note"], json!({"type": ["string", "null"]}), "format and default dropped");
        assert_eq!(made["properties"]["tone"], json!({"type": ["string", "null"], "enum": ["ok", "bad", null]}));
        assert_eq!(made["properties"]["count"], json!({"type": ["integer", "null"]}), "already nullable");
        assert_eq!(made["properties"]["tags"]["type"], json!(["array", "null"]));
    }

    #[test]
    fn nested_objects_refs_and_unions_are_made_strict_too() {
        let schema = json!({
            "type": "object",
            "properties": {
                "checks": {"type": "array", "items": {
                    "type": "object",
                    "properties": {"name": {"type": "string"}, "url": {"type": "string"}},
                    "required": ["name"],
                }},
                "visual": {"oneOf": [
                    {"type": "object", "properties": {"kind": {"const": "tree"}}, "required": ["kind"]},
                    {"type": "object", "properties": {"kind": {"const": "facts"}}, "required": ["kind"]},
                ]},
                "owner": {"$ref": "#/$defs/Person"},
                "described": {"allOf": [{"$ref": "#/$defs/Person"}], "description": "who"},
            },
            "required": ["checks", "visual"],
            "$defs": {"Person": {"type": "object", "properties": {"name": {"type": "string"}}}},
        });
        let made = strict(&schema);
        assert_strict(&made, "");
        let check = &made["properties"]["checks"]["items"];
        assert_eq!(check["properties"]["url"]["type"], json!(["string", "null"]));
        assert_eq!(check["properties"]["name"]["type"], json!("string"));
        let visual = &made["properties"]["visual"];
        assert!(visual.get("oneOf").is_none());
        assert_eq!(visual["anyOf"].as_array().unwrap().len(), 2, "required, so not nullable");
        assert_eq!(made["properties"]["owner"], json!({"anyOf": [{"$ref": "#/$defs/Person"}, {"type": "null"}]}));
        assert_eq!(
            made["properties"]["described"],
            json!({"anyOf": [{"$ref": "#/$defs/Person", "description": "who"}, {"type": "null"}]}),
            "a lone allOf is inlined"
        );
        assert_eq!(made["$defs"]["Person"]["required"], json!(["name"]));
        assert_eq!(made["$defs"]["Person"]["properties"]["name"]["type"], json!(["string", "null"]));
    }

    #[test]
    fn what_wasn_t_said_reads_as_absent() {
        let said = read(r#" {"status":"done","question":null,"checks":[{"name":"cargo test","url":null}]} "#);
        assert_eq!(said, Some(json!({"status": "done", "checks": [{"name": "cargo test"}]})));
        assert_eq!(read("Done."), None);
    }
}
