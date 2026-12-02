use std::collections::BTreeMap;

/// Pipeline value.
///
/// PHP stages accept `mixed`. The variants cover every shape the PHP tests
/// and the built-in stages actually pass: `null`, integers, strings (image
/// paths), and string maps (`['image_path' => ...]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Payload {
    Null,
    Int(i64),
    String(String),
    Map(BTreeMap<String, String>),
}

impl Payload {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            _ => None,
        }
    }

    /// Image path from a string payload or a map's `image_path` entry.
    ///
    /// Anything else becomes an empty path, matching `ImageStage::extractImagePath`.
    pub fn into_path(self) -> String {
        match self {
            Self::String(value) => value,
            Self::Map(map) => map.get("image_path").cloned().unwrap_or_default(),
            Self::Null | Self::Int(_) => String::new(),
        }
    }
}

impl From<String> for Payload {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for Payload {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<i64> for Payload {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}

impl From<i32> for Payload {
    fn from(value: i32) -> Self {
        Self::Int(i64::from(value))
    }
}

impl From<BTreeMap<String, String>> for Payload {
    fn from(value: BTreeMap<String, String>) -> Self {
        Self::Map(value)
    }
}
