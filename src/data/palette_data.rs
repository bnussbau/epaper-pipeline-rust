use crate::data::model_data::{int_field, string_field};
use crate::ProcessingError;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

/// One palette record from `palettes.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteData {
    pub id: String,
    pub name: String,
    pub grays: i32,
    pub colors: Option<Vec<String>>,
    pub framework_class: String,
}

impl PaletteData {
    /// Loads palettes. `None` reads the embedded file. `Some` reads that path
    /// and reproduces the PHP error messages.
    pub fn load_from_json(path: Option<&Path>) -> Result<BTreeMap<String, Self>, ProcessingError> {
        let Some(path) = path else {
            return Ok(embedded().clone());
        };

        if !path.exists() {
            return Err(ProcessingError::new(format!(
                "Palettes JSON file not found at: {}",
                path.display()
            )));
        }

        let json = fs::read_to_string(path)
            .map_err(|_| ProcessingError::new("Failed to read palettes JSON file"))?;
        parse_palettes(&json)
    }

    pub fn get_by_id(id: &str) -> Option<Self> {
        embedded().get(id).cloned()
    }

    pub fn get_all_ids() -> Vec<String> {
        embedded().keys().cloned().collect()
    }
}

fn embedded() -> &'static BTreeMap<String, PaletteData> {
    static PALETTES: OnceLock<BTreeMap<String, PaletteData>> = OnceLock::new();
    PALETTES.get_or_init(|| {
        parse_palettes(include_str!("palettes.json")).expect("embedded palettes.json is valid")
    })
}

fn parse_palettes(json: &str) -> Result<BTreeMap<String, PaletteData>, ProcessingError> {
    let data: Value = serde_json::from_str(json)
        .map_err(|error| ProcessingError::new(format!("Invalid JSON in palettes file: {error}")))?;

    let Value::Object(root) = data else {
        return Err(ProcessingError::new(
            "Invalid JSON structure: expected array",
        ));
    };

    let Some(Value::Array(entries)) = root.get("data") else {
        return Err(ProcessingError::new(
            "Invalid palettes JSON structure: missing 'data' array",
        ));
    };

    let mut palettes = BTreeMap::new();
    for entry in entries {
        let Some(id) = entry.get("id").and_then(Value::as_str) else {
            return Err(ProcessingError::new(
                "Palette data missing required 'id' field",
            ));
        };

        let palette = PaletteData {
            id: id.to_owned(),
            name: string_field(entry, "name"),
            grays: int_field(entry, "grays", 0),
            colors: color_list(entry),
            framework_class: string_field(entry, "framework_class"),
        };
        palettes.insert(palette.id.clone(), palette);
    }

    Ok(palettes)
}

fn color_list(entry: &Value) -> Option<Vec<String>> {
    match entry.get("colors") {
        None | Some(Value::Null) => None,
        Some(Value::Array(values)) => Some(
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        ),
        Some(_) => None,
    }
}
