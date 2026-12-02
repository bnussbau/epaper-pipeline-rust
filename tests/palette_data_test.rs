use epaper_pipeline::data::PaletteData;
use std::io::Write;
use std::path::Path;

#[test]
fn can_load_palettes_from_json() {
    let palettes = PaletteData::load_from_json(None).expect("palettes");
    assert!(palettes.contains_key("bw"));
    assert!(palettes.contains_key("color-6a"));
    assert!(palettes.contains_key("color-7a"));
    assert_eq!(palettes["bw"].id, "bw");
}

#[test]
fn can_get_palette_by_id() {
    let palette = PaletteData::get_by_id("bw").expect("bw");
    assert_eq!(palette.id, "bw");
    assert_eq!(palette.name, "Black & White (1-bit)");
    assert_eq!(palette.grays, 2);
    assert_eq!(palette.colors, None);
}

#[test]
fn can_get_color_palette_by_id() {
    let palette = PaletteData::get_by_id("color-6a").expect("color-6a");
    assert_eq!(palette.id, "color-6a");
    assert_eq!(palette.name, "Color (6 colors)");
    assert_eq!(palette.grays, 2);
    assert_eq!(
        palette.colors,
        Some(vec![
            "#FF0000".into(),
            "#00FF00".into(),
            "#0000FF".into(),
            "#FFFF00".into(),
            "#000000".into(),
            "#FFFFFF".into(),
        ])
    );
}

#[test]
fn can_get_all_palette_ids() {
    let ids = PaletteData::get_all_ids();
    for id in [
        "bw", "gray-4", "gray-16", "gray-256", "color-6a", "color-7a",
    ] {
        assert!(ids.iter().any(|candidate| candidate == id), "{id}");
    }
}

#[test]
fn throws_exception_for_invalid_palette_id() {
    assert!(PaletteData::get_by_id("invalid_palette").is_none());
}

#[test]
fn has_correct_properties_for_color_7a_palette() {
    let palette = PaletteData::get_by_id("color-7a").expect("color-7a");
    assert_eq!(palette.id, "color-7a");
    assert_eq!(palette.name, "Color (7 colors)");
    assert_eq!(palette.grays, 2);
    assert_eq!(
        palette.colors,
        Some(vec![
            "#000000".into(),
            "#FFFFFF".into(),
            "#FF0000".into(),
            "#00FF00".into(),
            "#0000FF".into(),
            "#FFFF00".into(),
            "#FFA500".into(),
        ])
    );
    assert_eq!(palette.framework_class, "screen--color-7a");
}

#[test]
fn throws_when_palettes_json_file_does_not_exist() {
    let missing =
        std::env::temp_dir().join(format!("palettes-nonexistent-{}.json", std::process::id()));
    let error = PaletteData::load_from_json(Some(&missing)).expect_err("missing file");
    assert_eq!(
        error.to_string(),
        format!("Palettes JSON file not found at: {}", missing.display())
    );
}

#[cfg(unix)]
#[test]
fn throws_when_palettes_json_file_cannot_be_read() {
    use std::os::unix::fs::PermissionsExt;

    let file = tempfile::NamedTempFile::new().expect("temp file");
    let path = file.into_temp_path();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).expect("chmod");
    let error = PaletteData::load_from_json(Some(Path::new(&path))).expect_err("unreadable");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("restore");
    assert_eq!(error.to_string(), "Failed to read palettes JSON file");
}

#[test]
fn throws_when_palettes_json_is_invalid() {
    let message = palette_error("{ invalid json }");
    assert!(
        message.contains("Invalid JSON in palettes file:"),
        "{message}"
    );
}

#[test]
fn throws_when_palettes_json_does_not_decode_to_array() {
    assert_eq!(
        palette_error("123"),
        "Invalid JSON structure: expected array"
    );
}

#[test]
fn throws_when_palettes_json_is_missing_data_array() {
    assert_eq!(
        palette_error("{}"),
        "Invalid palettes JSON structure: missing 'data' array"
    );
}

#[test]
fn throws_when_palette_entry_is_missing_id_field() {
    assert_eq!(
        palette_error(r#"{"data":[{"name":"no-id"}]}"#),
        "Palette data missing required 'id' field"
    );
}

fn palette_error(contents: &str) -> String {
    let mut file = tempfile::NamedTempFile::new().expect("temp file");
    write!(file, "{contents}").expect("write");
    PaletteData::load_from_json(Some(file.path()))
        .expect_err("invalid palettes")
        .to_string()
}
