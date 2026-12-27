use crate::ProcessingError;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// One device record from `models.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelData {
    pub name: String,
    pub label: String,
    pub description: String,
    pub width: i32,
    pub height: i32,
    pub colors: i32,
    pub bit_depth: i32,
    pub scale_factor: f64,
    pub rotation: i32,
    pub mime_type: String,
    pub offset_x: i32,
    pub offset_y: i32,
    pub published_at: String,
    pub kind: String,
    pub palette_ids: Vec<String>,
    pub default_palette_id: Option<String>,
    /// TRMNL Framework styling for the device; `None` for models the framework doesn't render.
    pub css: Option<ModelCss>,
}

/// The TRMNL Framework classes and CSS variables that size a page for the device.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelCss {
    pub classes: ModelCssClasses,
    /// Custom properties such as `--screen-w`, in `models.json` order.
    pub variables: Vec<(String, String)>,
}

/// Framework classes for the screen element, such as `screen--ogv2`, `screen--md` and `screen--density-1x`.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelCssClasses {
    pub device: String,
    pub size: String,
    pub density: String,
}

impl ModelData {
    /// Loads the embedded `models.json`.
    pub fn load_from_json() -> BTreeMap<String, Self> {
        embedded().clone()
    }

    pub fn get_by_name(name: &str) -> Result<Self, ProcessingError> {
        embedded()
            .get(name)
            .cloned()
            .ok_or_else(|| ProcessingError::new(format!("Model '{name}' not found in models data")))
    }

    /// `default_palette_id` when it is a non-empty string, otherwise the first palette id.
    pub fn resolved_palette_id(&self) -> Option<&str> {
        if let Some(id) = self.default_palette_id.as_deref() {
            if !id.is_empty() {
                return Some(id);
            }
        }
        self.palette_ids.first().map(String::as_str)
    }

    pub fn get_by_kind(kind: &str) -> Vec<Self> {
        embedded()
            .values()
            .filter(|model| model.kind == kind)
            .cloned()
            .collect()
    }

    pub fn get_all_names() -> Vec<String> {
        embedded().keys().cloned().collect()
    }
}

fn embedded() -> &'static BTreeMap<String, ModelData> {
    static MODELS: OnceLock<BTreeMap<String, ModelData>> = OnceLock::new();
    MODELS.get_or_init(|| {
        parse_models(include_str!("models.json")).expect("embedded models.json is valid")
    })
}

fn parse_models(json: &str) -> Result<BTreeMap<String, ModelData>, ProcessingError> {
    let data: Value = serde_json::from_str(json)
        .map_err(|error| ProcessingError::new(format!("Invalid JSON in models file: {error}")))?;

    let Value::Object(root) = data else {
        return Err(ProcessingError::new(
            "Invalid JSON structure: expected array",
        ));
    };

    let Some(Value::Array(entries)) = root.get("data") else {
        return Err(ProcessingError::new(
            "Invalid models JSON structure: missing 'data' array",
        ));
    };

    let mut models = BTreeMap::new();
    for entry in entries {
        let Some(name) = entry.get("name").and_then(Value::as_str) else {
            return Err(ProcessingError::new(
                "Model data missing required 'name' field",
            ));
        };

        let model = ModelData {
            name: name.to_owned(),
            label: string_field(entry, "label"),
            description: string_field(entry, "description"),
            width: int_field(entry, "width", 0),
            height: int_field(entry, "height", 0),
            colors: int_field(entry, "colors", 0),
            bit_depth: int_field(entry, "bit_depth", 0),
            scale_factor: float_field(entry, "scale_factor", 1.0),
            rotation: int_field(entry, "rotation", 0),
            mime_type: string_field_or(entry, "mime_type", "image/png"),
            offset_x: int_field(entry, "offset_x", 0),
            offset_y: int_field(entry, "offset_y", 0),
            published_at: string_field(entry, "published_at"),
            kind: string_field(entry, "kind"),
            palette_ids: string_array(entry, "palette_ids"),
            default_palette_id: non_empty_string(entry, "default_palette_id"),
            css: entry.get("css").map(parse_css),
        };
        models.insert(model.name.clone(), model);
    }

    Ok(models)
}

fn parse_css(css: &Value) -> ModelCss {
    let classes = css.get("classes").unwrap_or(&Value::Null);
    let variables = css
        .get("variables")
        .and_then(Value::as_array)
        .map(|pairs| {
            pairs
                .iter()
                .filter_map(|pair| match pair.as_array().map(Vec::as_slice) {
                    Some([Value::String(name), Value::String(value)]) => {
                        Some((name.clone(), value.clone()))
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();

    ModelCss {
        classes: ModelCssClasses {
            device: string_field(classes, "device"),
            size: string_field(classes, "size"),
            density: string_field(classes, "density"),
        },
        variables,
    }
}

pub(crate) fn string_field(entry: &Value, key: &str) -> String {
    entry
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

pub(crate) fn string_field_or(entry: &Value, key: &str, default: &str) -> String {
    entry
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
        .to_owned()
}

pub(crate) fn int_field(entry: &Value, key: &str, default: i32) -> i32 {
    entry
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
        .unwrap_or(default)
}

pub(crate) fn float_field(entry: &Value, key: &str, default: f64) -> f64 {
    entry.get(key).and_then(Value::as_f64).unwrap_or(default)
}

pub(crate) fn string_array(entry: &Value, key: &str) -> Vec<String> {
    entry
        .get(key)
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn non_empty_string(entry: &Value, key: &str) -> Option<String> {
    match entry.get(key).and_then(Value::as_str) {
        Some(value) if !value.is_empty() => Some(value.to_owned()),
        _ => None,
    }
}
