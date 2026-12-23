use crate::model::Model;
use crate::payload::Payload;
use crate::ProcessingError;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// One step in an [`crate::EpaperPipeline`].
///
/// `configure_from_model` is a no-op unless a stage overrides it. That replaces
/// the PHP `method_exists($stage, 'configureFromModel')` check.
pub trait Stage {
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError>;

    fn configure_from_model(&mut self, _model: Model) {}

    /// Delete intermediate files this stage wrote, except `keep` (the pipeline result).
    ///
    /// [`crate::EpaperPipeline::process`] calls this on every stage after the run,
    /// whether it succeeded or failed. The default does nothing.
    fn cleanup_temporary_files(&mut self, _keep: Option<&Path>) {}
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

    fn cleanup_temporary_files(&mut self, keep: Option<&Path>) {
        self.lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .cleanup_temporary_files(keep);
    }
}
