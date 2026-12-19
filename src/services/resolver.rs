use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};

pub fn get_value(root: &Value, path: &str) -> Result<Value> {
    if path == "$" {
        return Ok(root.clone());
    }

    let segments = parse_path(path)?;
    let mut current = root;
    for segment in segments {
        current = match current {
            Value::Object(object) => object.get(segment),
            Value::Array(values) => segment
                .parse::<usize>()
                .ok()
                .and_then(|index| values.get(index)),
            _ => None,
        }
            .ok_or_else(|| anyhow::anyhow!("Missing path {path}"))?;
    }

    Ok(current.clone())
}

pub fn set_value(root: &mut Value, path: &str, value: Value) -> Result<()> {
    if path == "$" {
        *root = value;
        return Ok(());
    }

    let segments = parse_path(path)?;
    if segments.is_empty() {
        bail!("Invalid path {path}");
    }

    if !root.is_object() {
        *root = Value::Object(Map::new());
    }

    let mut current = root;
    for segment in &segments[..segments.len() - 1] {
        let object = current
            .as_object_mut()
            .ok_or_else(|| anyhow::anyhow!("Path {path} crosses a non-object value"))?;
        current = object
            .entry((*segment).to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if !current.is_object() {
            *current = Value::Object(Map::new());
        }
    }

    let last = segments[segments.len() - 1];
    current
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("Path {path} crosses a non-object value"))?
        .insert(last.to_string(), value);

    Ok(())
}

fn parse_path(path: &str) -> Result<Vec<&str>> {
    if !path.starts_with("$.") {
        bail!(
            "Unsupported path {path}; only $, $.field, nested object paths, and array indexes are supported"
        );
    }

    let segments: Vec<&str> = path[2..].split('.').collect();
    if segments.iter().any(|segment| segment.is_empty()) {
        bail!("Invalid path {path}");
    }

    Ok(segments)
}

pub fn resolve_json_template(root: &Value, template: &Value) -> Result<Value> {
    match template {
        Value::String(value) if value == "$" || value.starts_with("$.") => get_value(root, value)
            .with_context(|| format!("Missing template path {value}")),
        Value::String(value) if value.contains("${") => {
            Ok(Value::String(render_template(root, value)?))
        }
        Value::Array(values) => values
            .iter()
            .map(|value| resolve_json_template(root, value))
            .collect::<Result<Vec<_>>>()
            .map(Value::Array),
        Value::Object(object) => {
            let mut resolved = Map::new();
            for (key, value) in object {
                resolved.insert(key.clone(), resolve_json_template(root, value)?);
            }
            Ok(Value::Object(resolved))
        }
        value => Ok(value.clone()),
    }
}

pub fn render_template(root: &Value, input: &str) -> Result<String> {
    let mut output = String::new();
    let mut rest = input;

    while let Some(start) = rest.find("${") {
        output.push_str(&rest[..start]);
        let after_start = &rest[start + 2..];
        let end = after_start
            .find('}')
            .with_context(|| format!("Unclosed template placeholder in {input}"))?;
        let key = &after_start[..end];
        let value = get_value(root,&format!("$.{key}"))
            .with_context(|| format!("Missing template value ${{{key}}}"))?;
        output.push_str(value_to_string(&value).as_str());
        rest = &after_start[end + 1..];
    }

    output.push_str(rest);
    Ok(output)
}

pub fn value_to_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        other => other.to_string(),
    }
}