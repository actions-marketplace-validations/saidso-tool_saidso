//! File paths and before/after text read from an edit tool's input.

use serde_json::Value;

pub fn extract_file_paths(input: &Value) -> Vec<String> {
    ["file_path", "path", "notebook_path"]
        .iter()
        .filter_map(|k| input.get(*k).and_then(Value::as_str).map(str::to_string))
        .collect()
}

pub fn extract_edit_pairs(tool: &str, input: &Value, prev_text: Option<&str>) -> Vec<(String, String)> {
    if tool == "Write" {
        let new_s = input.get("content").and_then(Value::as_str).unwrap_or("").to_string();
        let old_s = prev_text.unwrap_or("").to_string();
        return vec![(old_s, new_s)];
    }
    if tool == "NotebookEdit" {
        let new_s = input
            .get("new_source")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        return vec![(String::new(), new_s)];
    }
    if let Some(edits) = input.get("edits").and_then(Value::as_array) {
        let mut pairs = Vec::new();
        for item in edits {
            let old_s = item
                .get("old_string")
                .or_else(|| item.get("oldText"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let new_s = item
                .get("new_string")
                .or_else(|| item.get("newText"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            pairs.push((old_s, new_s));
        }
        if !pairs.is_empty() {
            return pairs;
        }
    }
    let old_s = input
        .get("old_string")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let new_s = input
        .get("new_string")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    vec![(old_s, new_s)]
}

pub(super) fn extract_old_text(input: &Value) -> String {
    extract_edit_pairs("Edit", input, None)
        .into_iter()
        .map(|(o, _)| o)
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn extract_new_text(input: &Value) -> String {
    if let Some(c) = input.get("content").and_then(Value::as_str) {
        return c.to_string();
    }
    extract_edit_pairs("Edit", input, None)
        .into_iter()
        .map(|(_, n)| n)
        .collect::<Vec<_>>()
        .join("\n")
}
