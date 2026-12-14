//! Minimal profile for JSON POST operations. Read specifications at test time only.
use jsonschema::{Validator, draft202012};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub id: String,
    pub covers: Vec<String>,
    pub status: u16,
    pub output: Value,
    #[serde(default)]
    input: Option<Value>,
    #[serde(default)]
    raw: Option<String>,
    #[serde(default = "json_type")]
    pub media_type: String,
}

fn json_type() -> String {
    "application/json".to_owned()
}

impl Case {
    pub fn body(&self) -> String {
        self.raw
            .clone()
            .unwrap_or_else(|| self.input.as_ref().unwrap().to_string())
    }

    pub fn compare(&self, status: u16, media: &str, actual: &Value) -> Result<()> {
        if status != self.status
            || actual != &self.output
            || media.split(';').next().map(str::trim) != Some("application/json")
        {
            return Err(format!(
                "{}: expected {} {}, received {status} {media} {actual}",
                self.id, self.status, self.output
            )
            .into());
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct Operation {
    pub id: String,
    pub requirement: String,
    pub path: String,
    pub cases: Vec<Case>,
}

fn valid_id(value: &str, prefix: &str) -> bool {
    value
        .strip_prefix(prefix)
        .is_some_and(|n| n.len() == 3 && n.bytes().all(|c| c.is_ascii_digit()))
}

fn add_id(set: &mut BTreeSet<String>, id: &str, prefix: &str) -> Result<()> {
    if !valid_id(id, prefix) || !set.insert(id.to_owned()) {
        return Err(format!("invalid or duplicate ID: {id}").into());
    }
    Ok(())
}

fn collect_implementations(
    dir: &Path,
    root: &Path,
    refs: &mut BTreeMap<String, Vec<String>>,
) -> Result<()> {
    for file in fs::read_dir(dir)? {
        let path = file?.path();
        if path.is_dir() {
            collect_implementations(&path, root, refs)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            for line in fs::read_to_string(&path)?.lines() {
                if let Some(ids) = line.trim().strip_prefix("//! @implements ") {
                    for id in ids.split_whitespace() {
                        refs.entry(id.to_string())
                            .or_default()
                            .push(path.strip_prefix(root)?.display().to_string());
                    }
                }
            }
        }
    }
    Ok(())
}

fn validator(content: &Value) -> Result<Validator> {
    let schema = &content["application/json"]["schema"];
    if schema["type"] != "object"
        || schema["additionalProperties"] != false
        || schema["required"].as_array().is_none_or(Vec::is_empty)
    {
        return Err("expected a closed JSON object schema with required fields".into());
    }
    Ok(draft202012::new(schema)?)
}

fn validate_cases(op: &Value, rules: &BTreeSet<String>, cases: &[Case]) -> Result<()> {
    let request = validator(&op["requestBody"]["content"])?;
    let mut responses = BTreeMap::new();
    for (status, response) in op["responses"].as_object().ok_or("missing responses")? {
        responses.insert(status.parse::<u16>()?, validator(&response["content"])?);
    }

    let mut statuses = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut covered = BTreeSet::new();
    for case in cases {
        let id = &case.id;
        if id.is_empty() || !ids.insert(id) || case.input.is_some() == case.raw.is_some() {
            return Err(format!(
                "{id}: duplicate or empty ID, or expected exactly one of input and raw"
            )
            .into());
        }
        let conforms = case.media_type == "application/json"
            && serde_json::from_str::<Value>(&case.body()).is_ok_and(|v| request.is_valid(&v));
        let success = (200..300).contains(&case.status);
        // A well-formed request can still violate a cross-field domain rule.
        if (success && !conforms) || (matches!(case.status, 400 | 415) && conforms) {
            return Err(format!(
                "{id}: input contradicts the request schema for HTTP {}",
                case.status
            )
            .into());
        }
        if (success || case.status == 422) && case.covers.is_empty() {
            return Err(format!("{id}: domain example covers no rules").into());
        }
        let response = responses
            .get(&case.status)
            .ok_or_else(|| format!("{id}: undeclared HTTP status"))?;
        response
            .validate(&case.output)
            .map_err(|e| format!("{id}: invalid output: {e}"))?;
        statuses.insert(case.status);
        covered.extend(case.covers.iter().cloned());
    }
    if covered != *rules
        || statuses != responses.keys().copied().collect()
        || !statuses.contains(&200)
    {
        return Err(format!("incomplete or unknown coverage. Rules {rules:?}, covered {covered:?}, HTTP {statuses:?}").into());
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Trace {
    pub operations: Vec<Operation>,
    pub implementations: BTreeMap<String, Vec<String>>,
}

pub fn check(root: &Path) -> Result<Trace> {
    let kb = root.join("kb");
    let api: Value = serde_json::from_slice(&fs::read(root.join("contracts/openapi.json"))?)?;
    if api["openapi"] != "3.1.0" {
        return Err("expected OpenAPI 3.1.0".into());
    }
    let mut defined = BTreeSet::new();
    let mut operations = Vec::new();
    let mut files = BTreeSet::new();
    for (path, item) in api["paths"].as_object().ok_or("missing paths")? {
        let op = &item["post"];
        let id = op["operationId"]
            .as_str()
            .ok_or("missing post.operationId")?;
        let fr = op["x-requirement"]
            .as_str()
            .ok_or("missing x-requirement")?;
        if item.as_object().unwrap().len() != 1
            || !path.starts_with('/')
            || op["requestBody"]["required"] != true
        {
            return Err(format!("{path}: expected only POST with a required request body").into());
        }
        add_id(&mut defined, id, "UC-")?;
        add_id(&mut defined, fr, "FR-")?;
        let doc = fs::read_to_string(kb.join(format!("{id}.md")))?;
        let mut rules = BTreeSet::new();
        let mut requirements = BTreeSet::new();
        if !doc.starts_with(&format!("# {id} ")) {
            return Err(format!("incorrect title: {id}").into());
        }
        for heading in doc.lines().filter_map(|l| l.strip_prefix("## ")) {
            let (key, _) = heading.split_once(' ').ok_or("incomplete heading")?;
            if key.starts_with("FR-") {
                add_id(&mut requirements, key, "FR-")?;
            } else {
                add_id(&mut rules, key, "BR-")?;
            }
        }
        if rules.is_empty() || requirements != BTreeSet::from([fr.to_owned()]) {
            return Err(format!("{id}: missing {fr} or its rules").into());
        }
        for rule in &rules {
            add_id(&mut defined, rule, "BR-")?;
        }
        let cases: Vec<Case> =
            serde_json::from_slice(&fs::read(kb.join(format!("{id}.cases.json")))?)?;
        validate_cases(op, &rules, &cases)?;
        files.extend([format!("{id}.md"), format!("{id}.cases.json")]);
        operations.push(Operation {
            id: id.to_owned(),
            requirement: fr.to_owned(),
            path: path.clone(),
            cases,
        });
    }
    for file in fs::read_dir(kb)? {
        let name = file?.file_name().to_string_lossy().into_owned();
        if name.starts_with("UC-") && !files.contains(&name) {
            return Err(format!("no matching operation: {name}").into());
        }
    }
    let mut implementations = BTreeMap::new();
    for dir in ["app/src", "domain/src"] {
        collect_implementations(&root.join(dir), root, &mut implementations)?;
    }
    let found: BTreeSet<_> = implementations.keys().cloned().collect();
    if operations.is_empty() || found != defined {
        return Err(format!(
            "unmatched @implements IDs: {:?}",
            defined.symmetric_difference(&found).collect::<Vec<_>>()
        )
        .into());
    }
    for paths in implementations.values_mut() {
        paths.sort();
    }
    Ok(Trace {
        operations,
        implementations,
    })
}
