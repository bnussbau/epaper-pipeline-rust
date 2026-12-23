use crate::model::Model;
use crate::payload::Payload;
use crate::stage::Stage;
use crate::ProcessingError;
use std::path::PathBuf;
use std::sync::RwLock;

/// `None` means fake mode is off. `Some(None)` is fake mode without a seed.
/// `Some(Some(seed))` is fake mode with a seed. Mirrors the PHP statics.
static FAKE: RwLock<Option<Option<String>>> = RwLock::new(None);

/// Orchestrates browser and image stages.
///
/// Setter methods consume `self`, matching a builder. `pipe` configures the
/// stage from the current model immediately, which is the same moment PHP
/// calls `configureFromModel`.
pub struct EpaperPipeline {
    model: Option<Model>,
    stages: Vec<Box<dyn Stage>>,
}

impl EpaperPipeline {
    pub fn new() -> Self {
        Self {
            model: None,
            stages: Vec::new(),
        }
    }

    pub fn model(mut self, model: Model) -> Self {
        self.model = Some(model);
        self
    }

    pub fn get_model(&self) -> Option<Model> {
        self.model
    }

    pub fn pipe(mut self, mut stage: impl Stage + 'static) -> Self {
        if let Some(model) = self.model {
            stage.configure_from_model(model);
        }
        self.stages.push(Box::new(stage));
        self
    }

    /// Runs every stage, starting from [`Payload::Null`].
    ///
    /// A stage error is wrapped as `Pipeline processing failed: {message}`.
    ///
    /// Intermediate files written by stages (e.g. the [`crate::BrowserStage`]
    /// screenshot) are deleted afterwards, also when a stage fails. The final
    /// result is kept and owned by the caller.
    pub fn process(&mut self) -> Result<Payload, ProcessingError> {
        let result = self.run_stages();
        let keep = match &result {
            Ok(Payload::String(path)) => Some(PathBuf::from(path)),
            _ => None,
        };
        for stage in &mut self.stages {
            stage.cleanup_temporary_files(keep.as_deref());
        }
        result
    }

    fn run_stages(&mut self) -> Result<Payload, ProcessingError> {
        let mut payload = Payload::Null;
        for stage in &mut self.stages {
            payload = stage.process(payload).map_err(|error| {
                ProcessingError::with_source(format!("Pipeline processing failed: {error}"), error)
            })?;
        }
        Ok(payload)
    }

    /// Enables fake mode. Mock images are white when `seed` is `None`, and
    /// deterministic per seed otherwise. No ImageMagick or Chrome work runs.
    pub fn fake(seed: Option<String>) {
        *lock_fake() = Some(seed);
    }

    pub fn restore() {
        *lock_fake() = None;
    }

    pub fn is_fake() -> bool {
        lock_fake_read().is_some()
    }

    pub fn get_fake_seed() -> Option<String> {
        lock_fake_read().clone().flatten()
    }
}

impl Default for EpaperPipeline {
    fn default() -> Self {
        Self::new()
    }
}

fn lock_fake() -> std::sync::RwLockWriteGuard<'static, Option<Option<String>>> {
    FAKE.write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn lock_fake_read() -> std::sync::RwLockReadGuard<'static, Option<Option<String>>> {
    FAKE.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}
