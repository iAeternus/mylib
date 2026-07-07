use thiserror::Error;

#[derive(Error, Debug)]
pub enum MlError {
    #[error(
        "dimension mismatch: model was fitted with {expected} features, but input has {actual}"
    )]
    DimensionMismatch { expected: usize, actual: usize },

    #[error("training data is empty: expected at least 1 sample, got 0")]
    EmptyTrainingData,

    #[error("model has not been fitted yet - call `fit` first")]
    NotFitted,

    #[error("label value {label} is out of range, valid range: 0..{max}")]
    InvalidLabel { label: usize, max: usize },
}

pub type MlResult<T> = Result<T, MlError>;
