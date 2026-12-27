use epaper_pipeline::data::ModelData;
use epaper_pipeline::Model;

#[test]
fn can_load_models_from_json() {
    let models = ModelData::load_from_json();
    assert!(models.contains_key("og_png"));
    assert_eq!(models["og_png"].name, "og_png");
}

#[test]
fn can_get_model_by_name() {
    let model = ModelData::get_by_name("og_png").expect("og_png");
    assert_eq!(model.name, "og_png");
    assert_eq!(model.label, "TRMNL OG (1-bit)");
    assert_eq!(model.width, 800);
    assert_eq!(model.height, 480);
}

#[test]
fn can_get_models_by_kind() {
    let trmnl = ModelData::get_by_kind("trmnl");
    let kindle = ModelData::get_by_kind("kindle");
    let byod = ModelData::get_by_kind("byod");

    assert!(trmnl.iter().all(|model| model.kind == "trmnl"));
    assert!(kindle.iter().all(|model| model.kind == "kindle"));
    assert!(byod.iter().all(|model| model.kind == "byod"));
    assert!(!trmnl.is_empty());
    assert!(!kindle.is_empty());
    assert!(!byod.is_empty());
}

#[test]
fn can_get_all_model_names() {
    let names = ModelData::get_all_names();
    assert!(names.iter().any(|name| name == "og_png"));
    assert!(names.iter().any(|name| name == "amazon_kindle_2024"));
    assert!(names.iter().any(|name| name == "inkplate_10"));
}

#[test]
fn throws_exception_for_invalid_model_name() {
    let error = ModelData::get_by_name("invalid_model").expect_err("missing model");
    assert_eq!(
        error.to_string(),
        "Model 'invalid_model' not found in models data"
    );
}

#[test]
fn has_correct_properties_for_og_png_model() {
    let model = ModelData::get_by_name("og_png").expect("og_png");
    assert_eq!(model.name, "og_png");
    assert_eq!(model.label, "TRMNL OG (1-bit)");
    assert_eq!(model.description, "TRMNL OG (1-bit)");
    assert_eq!(model.width, 800);
    assert_eq!(model.height, 480);
    assert_eq!(model.colors, 2);
    assert_eq!(model.bit_depth, 1);
    assert_eq!(model.scale_factor, 1.0);
    assert_eq!(model.rotation, 0);
    assert_eq!(model.mime_type, "image/png");
    assert_eq!(model.offset_x, 0);
    assert_eq!(model.offset_y, 0);
    assert_eq!(model.kind, "trmnl");
    assert_eq!(model.palette_ids, ["bw"]);
    assert_eq!(model.default_palette_id.as_deref(), Some("bw"));
    assert_eq!(model.resolved_palette_id(), Some("bw"));
}

#[test]
fn has_correct_properties_for_amazon_kindle_2024_model() {
    let model = ModelData::get_by_name("amazon_kindle_2024").expect("kindle");
    assert_eq!(model.name, "amazon_kindle_2024");
    assert_eq!(model.label, "Amazon Kindle 2024");
    assert_eq!(model.description, "Amazon Kindle 2024");
    assert_eq!(model.width, 1400);
    assert_eq!(model.height, 840);
    assert_eq!(model.colors, 256);
    assert_eq!(model.bit_depth, 8);
    assert_eq!(model.scale_factor, 1.75);
    assert_eq!(model.rotation, 90);
    assert_eq!(model.mime_type, "image/png");
    assert_eq!(model.offset_x, 75);
    assert_eq!(model.offset_y, 25);
    assert_eq!(model.kind, "kindle");
    assert_eq!(model.palette_ids, ["gray-256"]);
}

#[test]
fn has_correct_palette_ids_for_models_with_color_palettes() {
    let inky_73 = ModelData::get_by_name("inky_impression_7_3").expect("inky 7.3");
    let inky_133 = ModelData::get_by_name("inky_impression_13_3").expect("inky 13.3");
    assert_eq!(inky_73.palette_ids, ["bw", "color-7a", "color-6a"]);
    assert_eq!(inky_73.default_palette_id.as_deref(), Some("bw"));
    assert_eq!(inky_133.palette_ids, ["bw", "color-6a"]);
    assert_eq!(inky_133.default_palette_id.as_deref(), Some("bw"));

    let seeed = ModelData::get_by_name("seeed_e1002").expect("seeed");
    assert_eq!(seeed.default_palette_id.as_deref(), Some("color-6a"));
    assert_eq!(seeed.resolved_palette_id(), Some("color-6a"));
}

#[test]
fn falls_back_to_the_first_palette_id_when_no_default_is_set() {
    let model = custom(vec!["gray-4".into(), "bw".into()], None);
    assert_eq!(model.resolved_palette_id(), Some("gray-4"));
}

#[test]
fn returns_null_when_a_model_has_no_palette() {
    let model = custom(Vec::new(), Some(String::new()));
    assert_eq!(model.resolved_palette_id(), None);
}

#[test]
fn reads_the_framework_classes_of_a_model() {
    let css = ModelData::get_by_name("og_plus")
        .expect("og_plus")
        .css
        .expect("css");

    assert_eq!(css.classes.device, "screen--ogv2");
    assert_eq!(css.classes.size, "screen--md");
    assert_eq!(css.classes.density, "screen--density-1x");
}

#[test]
fn reads_the_css_variables_of_a_model_in_order() {
    let css = Model::V2.get_css().expect("css");

    assert_eq!(css.classes.device, "screen--v2");
    assert_eq!(css.classes.size, "screen--lg");
    assert_eq!(
        css.variables.first(),
        Some(&("--screen-w".to_string(), "1040px".to_string()))
    );
    assert!(css
        .variables
        .contains(&("--pixel-ratio".to_string(), "1.8".to_string())));
}

#[test]
fn has_no_css_for_models_the_framework_does_not_render() {
    assert_eq!(ModelData::get_by_name("og_bmp").expect("og_bmp").css, None);
    assert_eq!(ModelData::get_by_name("tidbyt").expect("tidbyt").css, None);
}

fn custom(palette_ids: Vec<String>, default_palette_id: Option<String>) -> ModelData {
    ModelData {
        name: "custom".into(),
        label: String::new(),
        description: String::new(),
        width: 1,
        height: 1,
        colors: 2,
        bit_depth: 1,
        scale_factor: 1.0,
        rotation: 0,
        mime_type: "image/png".into(),
        offset_x: 0,
        offset_y: 0,
        published_at: String::new(),
        kind: "byod".into(),
        palette_ids,
        default_palette_id,
        css: None,
    }
}
