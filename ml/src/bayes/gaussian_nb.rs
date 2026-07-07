//! 高斯朴素贝叶斯算法，适用于连续特征
use ndarray::{Array1, Array2, ArrayView1, ArrayView2, s};
use serde::{Deserialize, Serialize};

use crate::error::{MlError, MlResult};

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
        let (n_samples, n_features) = x.dim();

        if n_samples == 0 {
            return Err(MlError::EmptyTrainingData);
        }

        let n_classes = y.iter().max().copied().unwrap_or(0) + 1;
        self.n_classes_ = n_classes;

        let mut class_count = Array1::<f64>::zeros(n_classes);
        for &label in y.iter() {
            class_count[label] += 1.0;
        }

        // 1. 计算均值
        let mut theta = Array2::<f64>::zeros((n_classes, n_features));
        for i in 0..n_samples {
            let k = y[i];
            let row = x.row(i);
            for j in 0..n_features {
                theta[(k, j)] += row[j];
            }
        }
        for k in 0..n_classes {
            let count = class_count[k];
            if count > 0.0 {
                theta.slice_mut(s![k, ..]).mapv_inplace(|v| v / count);
            }
        }
        self.theta_ = Some(theta.clone());

        // 2. 计算方差
        let mut var = Array2::<f64>::zeros((n_classes, n_features));
        for i in 0..n_samples {
            let k = y[i];
            let row = x.row(i);
            for j in 0..n_features {
                let diff = row[j] - theta[(k, j)];
                var[(k, j)] += diff * diff;
            }
        }
        for k in 0..n_classes {
            let count = class_count[k];
            if count > 0.0 {
                var.slice_mut(s![k, ..]).mapv_inplace(|v| v / count);
            }
        }

        // 3. 方差平滑
        let eps = self.config.var_smoothing;
        if eps > 0.0 {
            var.mapv_inplace(|v| v.max(eps));
        }
        self.var_ = Some(var.clone());

        // 4. 计算各类别对数先验概率
        let priors = match &self.config.priors {
            Some(user_priors) => {
                assert_eq!(
                    user_priors.len(),
                    n_classes,
                    "priors length {} does not match n_classes {}",
                    user_priors.len(),
                    n_classes
                );
                user_priors.clone()
            }
            None => {
                let total = n_samples as f64;
                class_count.mapv(|c| c / total)
            }
        };
        self.class_log_prior_ = Some(priors.mapv(|p| p.ln()));

        Ok(())
    }

    fn fitted_state(&self) -> MlResult<(&Array2<f64>, &Array2<f64>, &Array1<f64>)> {
        match (&self.theta_, &self.var_, &self.class_log_prior_) {
            (Some(t), Some(v), Some(p)) => Ok((t, v, p)),
            _ => Err(MlError::NotFitted),
        }
    }

    fn check_dim(&self, x: ArrayView2<f64>) -> MlResult<()> {
        let (_, n_features) = self.theta_.as_ref().map(|t| t.dim()).unwrap_or((0, 0));
        let (_, actual) = x.dim();
        if actual != n_features {
            return Err(MlError::DimensionMismatch {
                expected: n_features,
                actual,
            });
        }
        Ok(())
    }

    /// 高斯概率密度函数的对数
    ///
    /// 对于第 `j` 个特征、类别 `k` 和输入值 `x`：
    ///
    /// ```text
    /// ln P(x | μ, σ²) = -0.5 ln(2π σ²) - 0.5 (x - μ)² / σ²
    /// ```
    #[inline]
    fn log_gaussian_pdf(x: f64, mu: f64, var: f64) -> f64 {
        -0.5_f64 * (2.0 * std::f64::consts::PI * var).ln() - 0.5 * (x - mu).powi(2) / var
    }

    /// 计算单个样本在所有类别上的联合对数似然
    ///
    /// 返回结果的形状为 `(n_classes,)`。其中第 `k` 个元素为：
    ///
    /// ```text
    /// JLL_k = ln P(Y = k) + Σ_j ln P(x_j | μ_{k,j}, σ²_{k,j})
    /// ```
    pub fn joint_log_likelihood(&self, x: ArrayView1<f64>) -> MlResult<Array1<f64>> {
        let (theta, var, class_log_prior) = self.fitted_state()?;
        let (n_classes, n_features) = theta.dim();
        let input_len = x.len();
        if input_len != n_features {
            return Err(MlError::DimensionMismatch {
                expected: n_features,
                actual: input_len,
            });
        }

        let mut jll = class_log_prior.to_owned();
        for k in 0..n_classes {
            for j in 0..n_features {
                jll[k] += Self::log_gaussian_pdf(x[j], theta[(k, j)], var[(k, j)]);
            }
        }
        Ok(jll)
    }

    /// 对一个数组计算 Log-Sum-Exp，返回 `ln(Σ exp(x_i))`
    fn log_sum_exp(values: ArrayView1<f64>) -> f64 {
        let max_val = values.fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        if max_val == f64::NEG_INFINITY {
            return f64::NEG_INFINITY;
        }
        let sum_exp = values
            .iter()
            .fold(0.0_f64, |acc, &v| acc + (v - max_val).exp());
        max_val + sum_exp.ln()
    }

    /// 预测 `x` 中每个样本的类别标签
    ///
    /// # Errors
    ///
    /// - 若未调用 `fit`，返回 [`MlError::NotFitted`]。
    /// - 若 `x.ncols() != n_features`，返回 [`MlError::DimensionMismatch`]。
    pub fn predict(&self, x: ArrayView2<f64>) -> MlResult<Array1<usize>> {
        let (theta, var, class_log_prior) = self.fitted_state()?;
        self.check_dim(x.view())?;
        let (n_classes, n_features) = theta.dim();
        let n_samples = x.nrows();

        let mut preds = Array1::<usize>::zeros(n_samples);
        for i in 0..n_samples {
            let xi = x.row(i);
            let mut jll = class_log_prior.to_owned();
            for k in 0..n_classes {
                for j in 0..n_features {
                    jll[k] += Self::log_gaussian_pdf(xi[j], theta[(k, j)], var[(k, j)]);
                }
            }
            // argmax
            let mut best_k = 0usize;
            let mut best_val = f64::NEG_INFINITY;
            for k in 0..n_classes {
                if jll[k] > best_val {
                    best_val = jll[k];
                    best_k = k;
                }
            }
            preds[i] = best_k;
        }
        Ok(preds)
    }

    /// 预测 `x` 中每个样本属于各类别的后验概率 `P(y = k | x)`
    ///
    /// 返回形状为 `(n_samples, n_classes)` 的数组，每一行的概率之和为 1.0
    ///
    /// 使用 **Log-Sum-Exp** 技巧，对联合对数似然进行数值稳定的 Softmax 计算
    ///
    /// # Errors
    ///
    /// - 若未调用 `fit`，返回 [`MlError::NotFitted`]
    /// - 若 `x.ncols() != n_features`，返回 [`MlError::DimensionMismatch`]
    pub fn predict_proba(&self, x: ArrayView2<f64>) -> MlResult<Array2<f64>> {
        let (theta, var, class_log_prior) = self.fitted_state()?;
        self.check_dim(x.view())?;
        let (n_classes, n_features) = theta.dim();
        let n_samples = x.nrows();

        let mut proba = Array2::<f64>::zeros((n_samples, n_classes));
        for i in 0..n_samples {
            let xi = x.row(i);
            let mut jll = class_log_prior.to_owned();
            for k in 0..n_classes {
                for j in 0..n_features {
                    jll[k] += Self::log_gaussian_pdf(xi[j], theta[(k, j)], var[(k, j)]);
                }
            }
            let log_norm = Self::log_sum_exp(jll.view());
            for k in 0..n_classes {
                proba[(i, k)] = (jll[k] - log_norm).exp();
            }
        }
        Ok(proba)
    }

    /// 预测 `x` 中每个样本属于各类别的后验概率（对数形式）`ln P(y = k | x)`
    ///
    /// 返回形状为 `(n_samples, n_classes)` 的数组
    ///
    /// 等价于：
    ///
    /// `predict_proba(x).mapv(|p| p.ln())`
    ///
    /// 但避免了 `exp` 再 `ln` 的往返计算
    ///
    /// # Errors
    ///
    /// - 若未调用 `fit`，返回 [`MlError::NotFitted`]
    /// - 若 `x.ncols() != n_features`，返回 [`MlError::DimensionMismatch`]
    pub fn predict_log_proba(&self, x: ArrayView2<f64>) -> MlResult<Array2<f64>> {
        let (theta, var, class_log_prior) = self.fitted_state()?;
        self.check_dim(x.view())?;
        let (n_classes, n_features) = theta.dim();
        let n_samples = x.nrows();

        let mut log_proba = Array2::<f64>::zeros((n_samples, n_classes));
        for i in 0..n_samples {
            let xi = x.row(i);
            let mut jll = class_log_prior.to_owned();
            for k in 0..n_classes {
                for j in 0..n_features {
                    jll[k] += Self::log_gaussian_pdf(xi[j], theta[(k, j)], var[(k, j)]);
                }
            }
            let log_norm = Self::log_sum_exp(jll.view());
            for k in 0..n_classes {
                log_proba[(i, k)] = jll[k] - log_norm;
            }
        }
        Ok(log_proba)
    }
}

impl Default for GaussianNb {
    fn default() -> Self {
        Self::new(GaussianNbConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::arr1;

    /// Two clearly separable groups along the first dimension.
    fn toy_data() -> (Array2<f64>, Array1<usize>) {
        let x = Array2::from_shape_vec(
            (6, 2),
            vec![
                -1.0, -2.0, // class 0
                -2.0, -1.0, -1.5, -2.5, 1.0, 2.0, // class 1
                2.0, 1.0, 1.5, 2.5,
            ],
        )
        .unwrap();
        let y = arr1(&[0usize, 0, 0, 1, 1, 1]);
        (x, y)
    }

    fn fitted_model() -> GaussianNb {
        let (x, y) = toy_data();
        let mut model = GaussianNb::new(GaussianNbConfig::default());
        model.fit(x.view(), y.view()).unwrap();
        model
    }

    #[test]
    fn test_fit_predict() {
        let (x, y) = toy_data();
        let mut model = GaussianNb::new(GaussianNbConfig::default());
        model.fit(x.view(), y.view()).unwrap();
        let preds = model.predict(x.view()).unwrap();
        // Should predict training data nearly perfectly.
        assert_eq!(preds, y);
    }

    #[test]
    fn test_predict_proba_sums_to_one() {
        let model = fitted_model();
        let x_test = Array2::from_shape_vec((2, 2), vec![-1.0, -1.0, 1.0, 1.0]).unwrap();
        let proba = model.predict_proba(x_test.view()).unwrap();
        for i in 0..proba.nrows() {
            let row_sum: f64 = proba.row(i).sum();
            assert!(
                (row_sum - 1.0).abs() < 1e-9,
                "row {} sums to {} instead of 1.0",
                i,
                row_sum
            );
        }
    }

    #[test]
    fn test_predict_log_proba_matches_proba() {
        let model = fitted_model();
        let x_test = Array2::from_shape_vec((2, 2), vec![-1.0, -1.0, 1.0, 1.0]).unwrap();
        let log_proba = model.predict_log_proba(x_test.view()).unwrap();
        let proba = model.predict_proba(x_test.view()).unwrap();
        for i in 0..log_proba.nrows() {
            for k in 0..log_proba.ncols() {
                let diff = (log_proba[(i, k)] - proba[(i, k)].ln()).abs();
                assert!(
                    diff < 1e-12,
                    "mismatch at ({}, {}): {} vs {}",
                    i,
                    k,
                    log_proba[(i, k)],
                    proba[(i, k)].ln()
                );
            }
        }
    }

    #[test]
    fn test_different_var_smoothing() {
        let (x, y) = toy_data();

        let mut tight = GaussianNb::new(GaussianNbConfig::new().with_var_smoothing(1e-9));
        tight.fit(x.view(), y.view()).unwrap();

        let mut loose = GaussianNb::new(GaussianNbConfig::new().with_var_smoothing(1.0));
        loose.fit(x.view(), y.view()).unwrap();

        // Higher smoothing should produce larger (more uniform) variances.
        let var_tight: f64 = tight.var().unwrap().iter().sum();
        let var_loose: f64 = loose.var().unwrap().iter().sum();
        assert!(
            var_loose > var_tight,
            "loose var {} should exceed tight var {}",
            var_loose,
            var_tight
        );
    }

    #[test]
    fn test_not_fitted_error() {
        let model = GaussianNb::new(GaussianNbConfig::default());
        let x = Array2::<f64>::zeros((2, 2));
        assert!(matches!(model.predict(x.view()), Err(MlError::NotFitted)));
        assert!(matches!(
            model.predict_proba(x.view()),
            Err(MlError::NotFitted)
        ));
        assert!(matches!(
            model.predict_log_proba(x.view()),
            Err(MlError::NotFitted)
        ));
    }

    #[test]
    fn test_empty_data_error() {
        let x = Array2::<f64>::zeros((0, 2));
        let y = Array1::<usize>::zeros(0);
        let mut model = GaussianNb::new(GaussianNbConfig::default());
        assert!(matches!(
            model.fit(x.view(), y.view()),
            Err(MlError::EmptyTrainingData)
        ));
    }

    #[test]
    fn test_dimension_mismatch_error() {
        let model = fitted_model();
        let x_bad = Array2::<f64>::zeros((2, 3)); // 3 features, model has 2
        let err = model.predict(x_bad.view()).unwrap_err();
        match err {
            MlError::DimensionMismatch {
                expected: 2,
                actual: 3,
            } => {}
            other => panic!("unexpected error: {}", other),
        }
    }

    #[test]
    fn test_serde_roundtrip() {
        let model = fitted_model();

        let json = serde_json::to_string(&model).unwrap();
        let restored: GaussianNb = serde_json::from_str(&json).unwrap();

        let x_test = Array2::from_shape_vec((2, 2), vec![-1.0, -1.0, 1.0, 1.0]).unwrap();
        let orig_preds = model.predict(x_test.view()).unwrap();
        let restored_preds = restored.predict(x_test.view()).unwrap();
        assert_eq!(orig_preds, restored_preds);

        let orig_proba = model.predict_proba(x_test.view()).unwrap();
        let restored_proba = restored.predict_proba(x_test.view()).unwrap();
        assert!(
            (&orig_proba - &restored_proba)
                .iter()
                .all(|&d| d.abs() < 1e-12)
        );
    }

    #[test]
    fn test_user_priors() {
        let (x, y) = toy_data();

        // 默认经验先验
        let mut default_model = GaussianNb::default();
        default_model.fit(x.view(), y.view()).unwrap();

        // 用户指定先验
        let priors = arr1(&[0.1_f64, 0.9_f64]);
        let mut prior_model = GaussianNb::new(GaussianNbConfig::new().with_priors(priors));
        prior_model.fit(x.view(), y.view()).unwrap();

        // 选择一个位于两类之间的测试点
        let x_test = Array2::from_shape_vec((1, 2), vec![0.0, 0.0]).unwrap();

        let default_proba = default_model.predict_proba(x_test.view()).unwrap();
        let prior_proba = prior_model.predict_proba(x_test.view()).unwrap();

        // 使用用户先验后，class-1 的后验概率应该更大
        assert!(
            prior_proba[(0, 1)] > default_proba[(0, 1)],
            "custom priors did not increase class-1 probability:\n\
            default = {}\n\
            custom  = {}",
            default_proba,
            prior_proba,
        );
    }
}
