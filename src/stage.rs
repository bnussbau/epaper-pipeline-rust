use crate::model::Model;
use crate::payload::Payload;
use crate::ProcessingError;
use std::sync::{Arc, Mutex};

/// One step in an [`crate::EpaperPipeline`].
///
/// `configure_from_model` is a no-op unless a stage overrides it. That replaces
/// the PHP `method_exists($stage, 'configureFromModel')` check.
pub trait Stage {
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError>;

    fn configure_from_model(&mut self, _model: Model) {}
}

impl<S> Stage for Arc<Mutex<S>>
where
    S: Stage,
{
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError> {
        self.lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .process(payload)
    }

    fn configure_from_model(&mut self, model: Model) {
        self.lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .configure_from_model(model);
    }
}
