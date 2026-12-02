use epaper_pipeline::{
    BrowserStage, EpaperPipeline, ImageStage, Model, Payload, ProcessingError, Stage,
};
use std::fs;
use std::sync::{Arc, Mutex};

mod common;

struct TimesTwo;

impl Stage for TimesTwo {
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError> {
        Ok(Payload::Int(payload.as_int().unwrap_or(5) * 2))
    }
}

struct PlusOne;

impl Stage for PlusOne {
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError> {
        Ok(Payload::Int(payload.as_int().unwrap_or(0) + 1))
    }
}

struct Identity;

impl Stage for Identity {
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError> {
        Ok(payload)
    }
}

struct Fail;

impl Stage for Fail {
    fn process(&mut self, _payload: Payload) -> Result<Payload, ProcessingError> {
        Err(ProcessingError::new("Stage failed"))
    }
}

#[test]
fn can_be_instantiated() {
    let pipeline = EpaperPipeline::new();
    assert!(pipeline.get_model().is_none());
}

#[test]
fn can_set_and_get_model() {
    let pipeline = EpaperPipeline::new().model(Model::TRMNL_OG);
    assert_eq!(pipeline.get_model(), Some(Model::TRMNL_OG));
}

#[test]
fn can_chain_model_setting() {
    let pipeline = EpaperPipeline::new().model(Model::TRMNL_OG);
    assert_eq!(pipeline.get_model(), Some(Model::TRMNL_OG));
}

#[test]
fn can_add_stages_to_pipeline() {
    let pipeline = EpaperPipeline::new().pipe(Identity);
    assert!(pipeline.get_model().is_none());
}

#[test]
fn can_process_payload_through_pipeline() {
    let mut pipeline = EpaperPipeline::new().pipe(TimesTwo);
    assert_eq!(pipeline.process().expect("process").as_int(), Some(10));
}

#[test]
fn can_process_payload_through_multiple_stages() {
    let mut pipeline = EpaperPipeline::new().pipe(TimesTwo).pipe(PlusOne);
    assert_eq!(pipeline.process().expect("process").as_int(), Some(11));
}

#[test]
fn throws_processing_exception_when_stage_fails() {
    let mut pipeline = EpaperPipeline::new().pipe(Fail);
    let error = pipeline.process().expect_err("stage failed");
    assert_eq!(
        error.to_string(),
        "Pipeline processing failed: Stage failed"
    );
}

#[test]
fn can_chain_pipe_calls() {
    let pipeline = EpaperPipeline::new().pipe(Identity).pipe(Identity);
    assert!(pipeline.get_model().is_none());
}

#[test]
fn automatically_configures_stages_with_model_when_model_is_set() {
    let stage = Arc::new(Mutex::new(ImageStage::new()));
    let _pipeline = EpaperPipeline::new()
        .model(Model::OG_BMP)
        .pipe(Arc::clone(&stage));
    assert_eq!(stage.lock().expect("lock").get_format(), Some("bmp"));
}

#[test]
fn does_not_configure_stages_when_no_model_is_set() {
    let stage = Arc::new(Mutex::new(ImageStage::new()));
    let _pipeline = EpaperPipeline::new().pipe(Arc::clone(&stage));
    assert_eq!(stage.lock().expect("lock").get_format(), None);
}

#[test]
fn processes_color_palette_end_to_end_with_inky_impression_13_3_model() {
    let model = Model::INKY_IMPRESSION_13_3;
    assert!(model.get_palette_ids().iter().any(|id| id == "color-6a"));

    let html = fs::read_to_string(common::asset("color_6a_test.html")).expect("html");
    let mut pipeline = EpaperPipeline::new()
        .model(model)
        .pipe(BrowserStage::new().html(html))
        .pipe(ImageStage::new().palette("color-6a"));
    common::assert_output_exists(pipeline.process());
}

#[test]
fn processes_color_palette_end_to_end_with_seed_e1002_model() {
    let model = Model::SEEED_E1002;
    assert!(model.get_palette_ids().iter().any(|id| id == "color-6a"));

    let html = fs::read_to_string(common::asset("color_spectra6_test.html")).expect("html");
    let mut pipeline = EpaperPipeline::new()
        .model(model)
        .pipe(BrowserStage::new().html(html))
        .pipe(ImageStage::new());
    common::assert_output_exists(pipeline.process());
}
