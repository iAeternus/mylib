//! 高斯朴素贝叶斯算法，适用于连续特征
use ndarray::{Array1, Array2, ArrayView1, ArrayView2};
use serde::{Deserialize, Serialize};

use crate::error::MlResult;

/// 高斯朴素贝叶斯配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GaussianNbConfig {
    /// 方差平滑项，默认 `1e-9`，防止除零
    pub var_smoothing: f64,

    /// 用户指定类先验概率，shape=[n_classes]
    /// 当为None时，先验概率会根据训练标签进行经验估计
    pub priors: Option<Array1<f64>>,
}

impl Default for GaussianNbConfig {
    fn default() -> Self {
        Self {
            var_smoothing: 1e-9,
            priors: None,
        }
    }
}

impl GaussianNbConfig {
    /// 创建默认配置（var_smoothing=1e-9）
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置方差平滑项
    pub fn with_var_smoothing(mut self, eps: f64) -> Self {
        self.var_smoothing = eps;
        self
    }

    /// 设置用户指定类先验概率
    pub fn with_priors(mut self, priors: Array1<f64>) -> Self {
        self.priors = Some(priors);
        self
    }
}

/// 高斯朴素贝叶斯分类器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GaussianNb {
    config: GaussianNbConfig,
    /// 每个类别、每个特征的均值，shape=[n_classes, n_features]
    theta_: Option<Array2<f64>>,
    /// 每个类别、每个特征的方差（已应用平滑），shape=[n_classes, n_features]
    /// 在调用 `fit` 之前为 `None`
    var_: Option<Array2<f64>>,
    /// 每个类别的对数先验概率，shape=[n_classes]
    /// 在调用 `fit` 之前为 `None`
    class_log_prior_: Option<Array1<f64>>,
    /// 类别数
    n_classes_: usize,
}

impl GaussianNb {
    pub fn new(config: GaussianNbConfig) -> Self {
        Self {
            config,
            theta_: None,
            var_: None,
            class_log_prior_: None,
            n_classes_: 0,
        }
    }

    pub fn theta(&self) -> Option<&Array2<f64>> {
        self.theta_.as_ref()
    }

    pub fn var(&self) -> Option<&Array2<f64>> {
        self.var_.as_ref()
    }

    pub fn class_log_prior(&self) -> Option<&Array1<f64>> {
        self.class_log_prior_.as_ref()
    }

    pub fn n_classes(&self) -> usize {
        self.n_classes_
    }

    /// 训练模型
    ///
    /// # Arguments
    /// - `x`: 特征矩阵，shape `(n_samples, n_features)`
    /// - `y`: 标签向量，shape `(n_samples,)`，值 ∈ [0, n_classes)
    ///
    /// # Errors
    /// - `EmptyTrainingData` 如果样本数为 0
    pub fn fit(&mut self, x: ArrayView2<f64>, y: ArrayView1<usize>) -> MlResult<()> {
        todo!()
    }
}
