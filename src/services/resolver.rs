use std::collections::HashMap;
use anyhow::{anyhow, Result};
use serde_json::{Map, Value};

use crate::models::execution_context::ExecutionContext;

// ------------------------------------
// Read a JSON path
// Supports $.user.id and $.users[0].id
// ------------------------------------

pub fn get_path(data: &Value, path: &str) -> Result<Value> {
    let path = path
        .strip_prefix("$.")
        .ok_or_else(|| anyhow!("Invalid path: {}", path))?;

    let parts = parse_path(path)?;

    let mut current = data;

    for part in parts {
        match part {
            PathPart::Key(key) => {
                current = current
                    .get(key.as_str())
                    .ok_or_else(|| anyhow!("Path not found: {}", path))?;
            }
            PathPart::Index(index) => {
                current = current
                    .get(index)
                    .ok_or_else(|| anyhow!("Path not found: {}", path))?;
            }
        }
    }

    Ok(current.clone())
}

// ------------------------------------
// Optional path lookup
// ------------------------------------

pub fn get_optional_path(
    data: &Value,
    path: &str,
) -> Option<Value> {
    get_path(data, path).ok()
}

// ------------------------------------
// Write a JSON path
// Supports nested object paths.
// Example: $.loginResponse.token
// ------------------------------------

pub fn set_path(
    data: &mut Value,
    path: &str,
    value: Value,
) -> Result<()> {
    let path = path
        .strip_prefix("$.")
        .ok_or_else(|| anyhow!("Invalid target path: {}", path))?;

    let parts = parse_path(path)?;

    if parts.is_empty() {
        return Err(anyhow!("Empty target path"));
    }

    let mut current = data;

    for part in &parts[..parts.len() - 1] {
        let key = match part {
            PathPart::Key(key) => key,
            PathPart::Index(_) => {
                return Err(anyhow!(
                    "Array index writes are not supported"
                ));
            }
        };

        if !current.is_object() {
            *current = Value::Object(Map::new());
        }

        current = current
            .as_object_mut()
            .unwrap()
            .entry(key.clone())
            .or_insert(Value::Null);
    }

    let last = parts.last().unwrap();

    match last {
        PathPart::Key(key) => {
            if !current.is_object() {
                *current = Value::Object(Map::new());
            }

            current
                .as_object_mut()
                .unwrap()
                .insert(key.clone(), value);
        }

        PathPart::Index(_) => {
            return Err(anyhow!(
                "Array index writes are not supported"
            ));
        }
    }

    Ok(())
}

// ------------------------------------
// Remove or restore a runtime value
// ------------------------------------

pub fn restore_path(
    data: &mut Value,
    path: &str,
    previous: Option<Value>,
) -> Result<()> {
    match previous {
        Some(value) => set_path(data, path, value),

        None => {
            let path = path
                .strip_prefix("$.")
                .ok_or_else(|| anyhow!("Invalid path: {}", path))?;

            let parts = parse_path(path)?;

            if parts.is_empty() {
                return Ok(());
            }

            let mut current = data;

            for part in &parts[..parts.len() - 1] {
                let key = match part {
                    PathPart::Key(key) => key,
                    PathPart::Index(_) => return Ok(()),
                };

                let Some(next) = current.get_mut(key) else {
                    return Ok(());
                };

                current = next;
            }

            if let Some(PathPart::Key(key)) = parts.last() {
                if let Some(object) = current.as_object_mut() {
                    object.remove(key);
                }
            }

            Ok(())
        }
    }
}

// ------------------------------------
// Resolve templates
// ------------------------------------

pub fn resolve_value(
    value: &Value,
    context: &ExecutionContext,
) -> Result<Value> {
    match value {
        Value::String(input) => resolve_string_value(input, context),

        Value::Array(items) => {
            let mut result = Vec::new();

            for item in items {
                result.push(resolve_value(item, context)?);
            }

            Ok(Value::Array(result))
        }

        Value::Object(object) => {
            let mut result = Map::new();

            for (key, value) in object {
                result.insert(
                    key.clone(),
                    resolve_value(value, context)?,
                );
            }

            Ok(Value::Object(result))
        }

        _ => Ok(value.clone()),
    }
}

fn resolve_string_value(
    input: &str,
    context: &ExecutionContext,
) -> Result<Value> {
    // Exact runtime reference preserves JSON type.
    if input.starts_with("$.") {
        return get_path(&context.data, input);
    }

    // Interpolated references produce a string.
    let mut output = String::new();
    let mut remaining = input;

    while let Some(start) = remaining.find("${") {
        output.push_str(&remaining[..start]);

        let expression_start = &remaining[start + 2..];

        let end = expression_start
            .find('}')
            .ok_or_else(|| anyhow!("Invalid template: {}", input))?;

        let expression = &expression_start[..end];

        let value = if expression.starts_with("$.") {
            get_path(&context.data, expression)?
        } else if let Some(variable_path) =
            expression.strip_prefix("variables.")
        {
            get_path(
                &context.variables,
                &format!("$.{}", variable_path),
            )?
        } else {
            return Err(anyhow!(
                "Unsupported expression: {}",
                expression
            ));
        };

        output.push_str(&value_to_string(&value));

        remaining = &expression_start[end + 1..];
    }

    output.push_str(remaining);

    Ok(Value::String(output))
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        _ => value.to_string(),
    }
}

// ------------------------------------
// Convert a resolved value to string
// ------------------------------------

pub fn resolve_string(
    input: &str,
    context: &ExecutionContext,
) -> Result<String> {
    let value = resolve_value(
        &Value::String(input.to_string()),
        context,
    )?;

    match value {
        Value::String(s) => Ok(s),
        other => Ok(other.to_string()),
    }
}

// ------------------------------------
// JSON path parser
// ------------------------------------

enum PathPart {
    Key(String),
    Index(usize),
}

fn parse_path(path: &str) -> Result<Vec<PathPart>> {
    let mut parts = Vec::new();

    for segment in path.split('.') {
        if segment.is_empty() {
            return Err(anyhow!("Invalid path: {}", path));
        }

        if let Some(start) = segment.find('[') {
            let key = &segment[..start];

            if !key.is_empty() {
                parts.push(PathPart::Key(key.to_string()));
            }

            let end = segment
                .find(']')
                .ok_or_else(|| anyhow!("Invalid array path: {}", path))?;

            let index = segment[start + 1..end]
                .parse::<usize>()?;

            parts.push(PathPart::Index(index));
        } else {
            parts.push(PathPart::Key(segment.to_string()));
        }
    }

    Ok(parts)
}

pub fn resolve_map(
    source: &HashMap<String, Value>,
    context: &ExecutionContext,
) -> Result<HashMap<String, String>> {
    let mut result = HashMap::new();

    for (key, value) in source {
        let resolved = resolve_value(
            value,
            context,
        )?;

        let string_value = match resolved {
            Value::String(s) => s,
            other => other.to_string(),
        };

        result.insert(
            key.clone(),
            string_value,
        );
    }

    Ok(result)
}

pub fn remove_path(data: &mut Value, path: &str) -> Result<()> {
    let path = path
        .strip_prefix("$.")
        .ok_or_else(|| anyhow!("Invalid path: {}", path))?;

    let parts: Vec<&str> = path.split('.').collect();

    if parts.is_empty() {
        return Ok(());
    }

    let mut current = data;

    // Navigate to the parent object.
    for part in &parts[..parts.len() - 1] {
        current = current
            .get_mut(*part)
            .ok_or_else(|| anyhow!("Path not found: {}", path))?;
    }

    // Remove the final property.
    let last_key = parts[parts.len() - 1];

    if let Some(object) = current.as_object_mut() {
        object.remove(last_key);
    }

    Ok(())
}