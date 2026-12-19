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
            Value::Object(object) if !segment.starts_with('[') => object.get(segment.as_str()),
            Value::Array(values) => array_index(&segment)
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

    set_path_value(root, &segments, value, path)
}

fn set_path_value(current: &mut Value, segments: &[String], value: Value, path: &str) -> Result<()> {
    let (segment, remaining) = segments
        .split_first()
        .ok_or_else(|| anyhow::anyhow!("Invalid path {path}"))?;

    match current {
        Value::Object(object) => {
            if remaining.is_empty() {
                if segment == "[]" {
                    bail!("Append marker '[]' requires an array in path {path}");
                }
                object.insert(segment.clone(), value);
                return Ok(());
            }

            if segment.starts_with('[') {
                bail!("Array index requires an array in path {path}");
            }
            let child = object.entry(segment.clone()).or_insert_with(|| {
                if remaining.first().is_some_and(|next| next.starts_with('[')) {
                    Value::Array(Vec::new())
                } else {
                    Value::Object(Map::new())
                }
            });
            if !child.is_object() && !child.is_array() {
                *child = Value::Object(Map::new());
            }
            set_path_value(child, remaining, value, path)
        }
        Value::Array(array) => {
            if segment == "[]" {
                if !remaining.is_empty() {
                    bail!("Append marker '[]' must be the final segment in path {path}");
                }
                array.push(value);
                return Ok(());
            }

            let index = array_index(segment)
                .with_context(|| format!("Expected an array index in path {path}, found '{segment}'"))?;
            let child = array
                .get_mut(index)
                .ok_or_else(|| anyhow::anyhow!("Array index {index} is out of bounds in path {path}"))?;
            if remaining.is_empty() {
                *child = value;
                Ok(())
            } else {
                set_path_value(child, remaining, value, path)
            }
        }
        _ => bail!("Path {path} crosses a non-container value"),
    }
}

fn parse_path(path: &str) -> Result<Vec<String>> {
    if !path.starts_with("$.") {
        bail!(
            "Unsupported path {path}; only $, $.field, nested object paths, and array indexes are supported"
        );
    }

    let mut segments = Vec::new();
    let mut rest = &path[2..];
    while !rest.is_empty() {
        let name_end = rest.find(['.', '[']).unwrap_or(rest.len());
        if name_end > 0 {
            segments.push(rest[..name_end].to_string());
            rest = &rest[name_end..];
        }
        if rest.starts_with('[') {
            let close = rest.find(']').ok_or_else(|| anyhow::anyhow!("Invalid path {path}"))?;
            let token = &rest[..=close];
            if token != "[]" && token[1..close].parse::<usize>().is_err() {
                bail!("Invalid array index in path {path}");
            }
            segments.push(token.to_string());
            rest = &rest[close + 1..];
        }
        if rest.starts_with('.') {
            rest = &rest[1..];
            if rest.is_empty() || rest.starts_with('.') {
                bail!("Invalid path {path}");
            }
        } else if !rest.is_empty() && !rest.starts_with('[') {
            bail!("Invalid path {path}");
        }
    }
    if segments.is_empty() { bail!("Invalid path {path}"); }
    Ok(segments)
}

fn array_index(segment: &str) -> Option<usize> {
    if segment.starts_with('[') && segment.ends_with(']') {
        segment[1..segment.len() - 1].parse().ok()
    } else {
        // Retain support for existing numeric dot-separated array reads/writes.
        segment.parse().ok()
    }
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
