use thiserror::Error;

#[derive(Error, Debug)]
pub enum MlError {
    #[error("维度不匹配: 期望 {expected} 个特征，实际 {actual} 个")]
    DimensionMismatch { expected: usize, actual: usize },

    #[error("训练数据不能为空")]
    EmptyTrainingData,

    #[error("模型尚未训练，请先调用 fit()")]
    NotFitted,

    #[error("标签值 {label} 超出范围，有效范围: 0..{max}")]
    InvalidLabel { label: usize, max: usize },
}

pub type MlResult<T> = Result<T, MlError>;
