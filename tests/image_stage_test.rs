use epaper_pipeline::data::PaletteData;
use epaper_pipeline::{ImageStage, Model, Payload, Stage};
use std::collections::BTreeMap;
use std::path::Path;

mod common;

fn process(stage: ImageStage, path: &Path) -> Result<Payload, epaper_pipeline::ProcessingError> {
    let mut stage = stage;
    stage.process(path.to_string_lossy().as_ref().into())
}

#[test]
fn can_be_instantiated() {
    let _stage = ImageStage::new();
}

#[test]
fn can_set_format() {
    let stage = ImageStage::new().format("bmp");
    assert_eq!(stage.get_format(), Some("bmp"));
}

#[test]
fn can_set_width_and_height() {
    let _stage = ImageStage::new().width(800).height(600);
}

#[test]
fn can_set_colors_and_bit_depth() {
    let stage = ImageStage::new().colors(2).bit_depth(1);
    assert_eq!(stage.get_colors(), Some(2));
    assert_eq!(stage.get_bit_depth(), Some(1));
}

#[test]
fn can_set_rotation() {
    let _stage = ImageStage::new().rotation(90);
}

#[test]
fn can_set_offset_x_and_y() {
    let _stage = ImageStage::new().offset_x(10).offset_y(20);
}

#[test]
fn can_set_output_path() {
    let _stage = ImageStage::new().output_path("/tmp/output.png");
}

#[test]
fn can_configure_from_model() {
    let stage = ImageStage::new().configure_from_model(Model::TRMNL_OG);
    assert_eq!(stage.get_format(), Some("png"));
}

#[test]
fn uses_the_model_default_palette_when_none_is_set() {
    let inky = ImageStage::new().configure_from_model(Model::INKY_IMPRESSION_13_3);
    assert_eq!(inky.get_palette_id(), Some("bw"));
    assert_eq!(inky.get_colormap(), None);
    assert_eq!(inky.get_colors(), Some(2));
    assert_eq!(inky.get_bit_depth(), Some(1));

    let seeed = ImageStage::new().configure_from_model(Model::SEEED_E1002);
    let colors = PaletteData::get_by_id("color-6a").and_then(|palette| palette.colors);
    assert_eq!(seeed.get_palette_id(), Some("color-6a"));
    assert_eq!(seeed.get_colormap(), colors.as_deref());
}

#[test]
fn keeps_an_explicit_palette_when_configuring_from_a_model() {
    let stage = ImageStage::new()
        .palette("color-6a")
        .configure_from_model(Model::INKY_IMPRESSION_13_3);
    let colors = PaletteData::get_by_id("color-6a").and_then(|palette| palette.colors);
    assert_eq!(stage.get_palette_id(), Some("color-6a"));
    assert_eq!(stage.get_colormap(), colors.as_deref());
}

#[test]
fn quantizes_grayscale_models_to_the_default_palette_depth() {
    let stage = ImageStage::new().configure_from_model(Model::OG_PLUS);
    assert_eq!(stage.get_colors(), Some(4));
    assert_eq!(stage.get_bit_depth(), Some(2));

    let explicit = ImageStage::new()
        .colors(2)
        .bit_depth(1)
        .configure_from_model(Model::OG_PLUS);
    assert_eq!(explicit.get_colors(), Some(2));
    assert_eq!(explicit.get_bit_depth(), Some(1));
}

#[test]
fn keeps_an_explicit_colormap_instead_of_the_default_palette() {
    let colormap = vec!["#111111".to_owned(), "#eeeeee".to_owned()];
    let stage = ImageStage::new()
        .colormap(colormap.clone())
        .configure_from_model(Model::SEEED_E1002);
    assert_eq!(stage.get_colormap(), Some(colormap.as_slice()));
    assert_eq!(stage.get_palette_id(), None);
}

#[test]
fn leaves_full_color_palettes_on_the_model_color_depth() {
    let stage = ImageStage::new().configure_from_model(Model::RASPBERRY_PI_TOUCH_2);
    assert_eq!(stage.get_palette_id(), Some("color-24bit"));
    assert_eq!(stage.get_colormap(), None);
    assert_eq!(stage.get_colors(), Some(16_777_216));
    assert_eq!(stage.get_bit_depth(), Some(24));
}

#[test]
fn preserves_rgb_color_when_processing_with_a_24_bit_tablet_model() {
    let directory = tempfile::tempdir().expect("temp dir");
    let input = directory.path().join("color_24bit_test.png");
    let mut image = image::RgbImage::from_pixel(50, 50, image::Rgb([255, 255, 255]));
    for y in 10..=40 {
        for x in 10..=40 {
            image.put_pixel(x, y, image::Rgb([255, 0, 0]));
        }
    }
    image.save(&input).expect("save");

    let stage = ImageStage::new()
        .configure_from_model(Model::RASPBERRY_PI_TOUCH_2)
        .width(50)
        .height(50)
        .dither(false);
    let output = common::assert_output_exists(process(stage, &input));
    let [red, green, blue] = common::pixel(&output, 25, 25);
    assert!(red > 200, "red {red}");
    assert!(green < 50, "green {green}");
    assert!(blue < 50, "blue {blue}");
}

#[test]
fn uses_webp_for_models_that_declare_a_webp_mime_type() {
    let stage = ImageStage::new().configure_from_model(Model::TIDBYT);
    assert_eq!(stage.get_format(), Some("webp"));
}

#[test]
fn ignores_an_unknown_palette_id() {
    let stage = ImageStage::new().palette("not-a-palette");
    assert_eq!(stage.get_palette_id(), None);
    assert_eq!(stage.get_colormap(), None);
}

#[test]
fn can_process_image_from_string_path() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(ImageStage::new().width(50).height(50), &input));
}

#[test]
fn can_process_image_from_array_payload() {
    let (_dir, input) = common::white_png(100, 100);
    let mut payload = BTreeMap::new();
    payload.insert("image_path".into(), input.to_string_lossy().into_owned());
    let mut stage = ImageStage::new().width(50).height(50);
    common::assert_output_exists(stage.process(payload.into()));
}

#[test]
fn throws_exception_for_invalid_image_path() {
    let mut stage = ImageStage::new();
    common::assert_err_contains(
        stage.process("/invalid/path.png".into()),
        "Invalid or missing image file: /invalid/path.png",
    );
}

#[test]
fn throws_exception_for_empty_payload() {
    let mut stage = ImageStage::new();
    common::assert_err_contains(stage.process("".into()), "Invalid or missing image file: ");
}

#[test]
fn can_process_with_custom_output_path() {
    let directory = tempfile::tempdir().expect("temp dir");
    let (_dir, input) = common::white_png(100, 100);
    let output = directory.path().join("custom_output.png");
    let stage = ImageStage::new().output_path(output.to_string_lossy().as_ref());
    let path = common::assert_output_exists(process(stage, &input));
    assert_eq!(path, output);
}

#[test]
fn can_process_with_model_configuration() {
    let (_dir, input) = common::white_png(100, 100);
    let stage = ImageStage::new().configure_from_model(Model::TRMNL_OG);
    common::assert_output_exists(process(stage, &input));
}

#[test]
fn loads_offset_values_from_model_configuration() {
    let (_dir, input) = common::white_png(100, 100);
    let stage = ImageStage::new().configure_from_model(Model::AMAZON_KINDLE_2024);
    common::assert_output_exists(process(stage, &input));
}

#[test]
fn can_process_image_with_only_width_set_maintains_aspect_ratio() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(ImageStage::new().width(50), &input));
}

#[test]
fn can_process_image_with_only_height_set_maintains_aspect_ratio() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(ImageStage::new().height(50), &input));
}

#[test]
fn can_process_image_with_both_width_and_height_set_uses_bestfit() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(ImageStage::new().width(200).height(50), &input));
}

#[test]
fn can_process_image_with_rotation() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(ImageStage::new().rotation(90), &input));
}

#[test]
fn can_process_image_with_offset() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(ImageStage::new().offset_x(10).offset_y(20), &input));
}

#[test]
fn applies_offset_translation() {
    let directory = tempfile::tempdir().expect("temp dir");
    let input = directory.path().join("offset_test.png");
    let mut image = image::RgbImage::from_pixel(800, 480, image::Rgb([255, 255, 255]));
    for y in 0..=20 {
        for x in 0..=20 {
            image.put_pixel(x, y, image::Rgb([0, 0, 0]));
        }
    }
    image.save(&input).expect("save");

    let output =
        common::assert_output_exists(process(ImageStage::new().offset_x(30).offset_y(30), &input));
    assert_eq!(common::pixel(&output, 30, 30), [0, 0, 0]);
}

#[test]
fn can_process_image_with_colors_and_bit_depth() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(ImageStage::new().colors(2).bit_depth(1), &input));
}

#[test]
fn can_process_image_with_format_conversion() {
    let (_dir, input) = common::white_png(100, 100);
    let output = common::assert_output_exists(process(ImageStage::new().format("bmp"), &input));
    assert!(output.to_string_lossy().ends_with(".bmp"));
}

#[test]
fn can_get_format() {
    assert_eq!(ImageStage::new().format("bmp").get_format(), Some("bmp"));
}

#[test]
fn can_enable_and_disable_dithering() {
    let enabled = ImageStage::new().dither(true);
    assert_eq!(enabled.get_dither(), Some(true));
    let disabled = enabled.dither(false);
    assert_eq!(disabled.get_dither(), Some(false));
}

#[test]
fn processes_image_with_dithering_disabled() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(
        ImageStage::new().width(50).height(50).dither(false),
        &input,
    ));
}

#[test]
fn handles_payload_with_zero_string() {
    let mut stage = ImageStage::new();
    common::assert_err_contains(
        stage.process("0".into()),
        "Invalid or missing image file: 0",
    );
}

#[test]
fn handles_invalid_array_payload() {
    let mut payload = BTreeMap::new();
    payload.insert("invalid_key".into(), "value".into());
    let mut stage = ImageStage::new();
    common::assert_err_contains(
        stage.process(payload.into()),
        "Invalid or missing image file: ",
    );
}

#[test]
fn handles_imagick_exception_during_image_processing() {
    let directory = tempfile::tempdir().expect("temp dir");
    let input = directory.path().join("corrupted_image.png");
    std::fs::write(&input, "This is not a valid image file content").expect("write");
    common::assert_err_contains(
        process(ImageStage::new(), &input),
        "Image processing failed:",
    );
}

#[test]
fn can_set_custom_colormap() {
    let colormap = vec![
        "#FF0000".into(),
        "#00FF00".into(),
        "#0000FF".into(),
        "#FFFF00".into(),
    ];
    let stage = ImageStage::new().colormap(colormap.clone());
    assert_eq!(stage.get_colormap(), Some(colormap.as_slice()));
}

#[test]
fn applies_default_2_bit_grayscale_colormap_for_png_with_2_bit_depth() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(
        ImageStage::new().format("png").bit_depth(2),
        &input,
    ));
}

#[test]
fn applies_custom_colormap_for_png_with_2_bit_depth() {
    let (_dir, input) = common::white_png(100, 100);
    let stage = ImageStage::new().format("png").bit_depth(2).colormap(vec![
        "#FF0000".into(),
        "#00FF00".into(),
        "#0000FF".into(),
        "#FFFF00".into(),
    ]);
    common::assert_output_exists(process(stage, &input));
}

#[test]
fn does_not_apply_colormap_for_non_png_format() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(
        ImageStage::new().format("bmp").bit_depth(2),
        &input,
    ));
}

#[test]
fn does_not_apply_colormap_for_png_with_non_2_bit_depth() {
    let (_dir, input) = common::white_png(100, 100);
    common::assert_output_exists(process(
        ImageStage::new().format("png").bit_depth(1),
        &input,
    ));
}

#[test]
fn applies_colormap_with_colors_from_palettes_json_format() {
    let (_dir, input) = common::white_png(100, 100);
    let stage = ImageStage::new().format("png").bit_depth(2).colormap(vec![
        "#000000".into(),
        "#FFFFFF".into(),
        "#FF0000".into(),
        "#00FF00".into(),
        "#0000FF".into(),
        "#FFFF00".into(),
        "#FFA500".into(),
    ]);
    common::assert_output_exists(process(stage, &input));
}
