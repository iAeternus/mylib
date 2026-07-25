use ndarray_linalg::error::LinalgError;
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

    #[error("optimization did not converge after {iterations} iterations (tol: {tol})")]
    OptimizationNotConverged { iterations: usize, tol: f64 },

    #[error("matrix is singular or non-invertible")]
    SingularMatrix(#[from] LinalgError),

    #[error("numerical problem: {0}")]
    Numerical(String),
}

pub type MlResult<T> = Result<T, MlError>;
