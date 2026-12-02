use epaper_pipeline::data::ModelData;
use epaper_pipeline::Model;

#[test]
fn can_get_model_data_for_og_png() {
    let data = Model::TRMNL_OG.get_data();

    assert_eq!(data.name, "og_png");
    assert_eq!(data.label, "TRMNL OG (1-bit)");
    assert_eq!(data.width, 800);
    assert_eq!(data.height, 480);
    assert_eq!(data.colors, 2);
    assert_eq!(data.bit_depth, 1);
    assert_eq!(data.mime_type, "image/png");
    assert_eq!(data.kind, "trmnl");
}

#[test]
fn can_get_helper_methods_for_model_properties() {
    let model = Model::TRMNL_OG;

    assert_eq!(model.get_label(), "TRMNL OG (1-bit)");
    assert_eq!(model.get_description(), "TRMNL OG (1-bit)");
    assert_eq!(model.get_width(), 800);
    assert_eq!(model.get_height(), 480);
    assert_eq!(model.get_colors(), 2);
    assert_eq!(model.get_bit_depth(), 1);
    assert_eq!(model.get_scale_factor(), 1.0);
    assert_eq!(model.get_rotation(), 0);
    assert_eq!(model.get_mime_type(), "image/png");
    assert_eq!(model.get_offset_x(), 0);
    assert_eq!(model.get_offset_y(), 0);
    assert_eq!(model.get_kind(), "trmnl");
    assert_eq!(model.get_default_palette_id().as_deref(), Some("bw"));
}

#[test]
fn can_get_trmnl_models() {
    let models = Model::get_trmnl_models();
    assert_eq!(models[0].get_kind(), "trmnl");
}

#[test]
fn can_get_kindle_models() {
    let models = Model::get_kindle_models();
    assert_eq!(models[0].get_kind(), "kindle");
}

#[test]
fn can_get_byod_models() {
    let models = Model::get_byod_models();
    assert_eq!(models[0].get_kind(), "byod");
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
fn every_model_variant_resolves_in_models_json() {
    for model in Model::ALL {
        let data = model.get_data();
        assert!(!data.name.is_empty(), "{}", model.value());
    }
}
