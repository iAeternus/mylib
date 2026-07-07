//! 朴素贝叶斯算法，适用于离散特征
use ndarray::{Array1, Array2, ArrayView1, ArrayView2};
use serde::{Deserialize, Serialize};

use crate::error::{MlError, MlResult};

/// 朴素贝叶斯分布类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NbVariant {
    /// 多项式朴素贝叶斯，适用于离散计数特征（如词频）
    Multinomial,

    /// 伯努利朴素贝叶斯，适用于二值特征
    Bernoulli,
}

/// 朴素贝叶斯模型配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NbConfig {
    /// 拉普拉斯平滑参数 α（默认 1.0）
    pub alpha: f64,

    /// 分布类型
    pub variant: NbVariant,

    /// 伯努利模型中的二值化阈值（仅 Bernoulli 有效）
    pub binarize_threshold: Option<f64>,
}

impl Default for NbConfig {
    fn default() -> Self {
        Self {
            alpha: 1.0,
            variant: NbVariant::Multinomial,
            binarize_threshold: None,
        }
    }
}

impl NbConfig {
    /// 创建默认配置（Multinomial，alpha=1.0）
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置拉普拉斯平滑参数
    pub fn with_alpha(mut self, alpha: f64) -> Self {
        assert!(alpha >= 0.0, "alpha must >= 0");
        self.alpha = alpha;
        self
    }

    /// 设置为伯努利朴素贝叶斯
    pub fn bernoulli(mut self, threshold: Option<f64>) -> Self {
        self.variant = NbVariant::Bernoulli;
        self.binarize_threshold = threshold;
        self
    }
}

/// 朴素贝叶斯分类器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NaiveBayes {
    config: NbConfig,
    /// 对数先验概率 P(Y=c_k), shape: [n_classes]
    class_log_prior_: Array1<f64>,
    /// 对数条件概率 P(x_j | y=k), shape: [n_classes, n_features]
    feature_log_prob_: Array2<f64>,
    /// 负类的对数补概率（仅 Bernoulli 使用）
    feature_log_prob_neg_: Option<Array2<f64>>,
    /// 类别数
    n_classes_: usize,
    /// 特征数
    n_features_: usize,
    /// 各类别的样本计数
    class_count_: Array1<f64>,
    /// 是否已训练
    fitted_: bool,
}

impl NaiveBayes {
    pub fn new(config: NbConfig) -> Self {
        Self {
            config,
            class_log_prior_: Array1::zeros(0),
            feature_log_prob_: Array2::zeros((0, 0)),
            feature_log_prob_neg_: None,
            n_classes_: 0,
            n_features_: 0,
            class_count_: Array1::zeros(0),
            fitted_: false,
        }
    }

    /// 训练模型
    ///
    /// # Arguments
    /// - `x`: 特征矩阵，shape `(n_samples, n_features)`
    /// - `y`: 标签向量，shape `(n_samples,)`，值 ∈ [0, n_classes)
    ///
    /// # Errors
    /// - `EmptyTrainingData` 如果样本数为 0
    /// - `InvalidLabel` 如果标签超出范围
    pub fn fit(&mut self, x: ArrayView2<f64>, y: ArrayView1<usize>) -> MlResult<()> {
        let (n_samples, n_features) = x.dim();
        if n_samples == 0 {
            return Err(MlError::EmptyTrainingData);
        }

        let max_label = y.iter().max().copied().unwrap_or(0);
        self.n_classes_ = max_label + 1;
        self.n_features_ = n_features;

        // 验证标签范围
        for &label in y.iter() {
            if label >= self.n_classes_ {
                return Err(MlError::InvalidLabel {
                    label,
                    max: self.n_classes_.saturating_sub(1),
                });
            }
        }

        // 1. 计算各类别样本计数
        let mut class_count = Array1::<f64>::zeros(self.n_classes_);
        for &label in y.iter() {
            class_count[label] += 1.0;
        }

        // 2. 计算对数先验概率
        let total = n_samples as f64;
        self.class_log_prior_ = Array1::zeros(self.n_classes_);
        for k in 0..self.n_classes_ {
            self.class_log_prior_[k] = (class_count[k] / total).ln();
        }

        // 3. 根据类型计算条件概率
        match self.config.variant {
            NbVariant::Multinomial => self.fit_multinomial(x, y, n_samples),
            NbVariant::Bernoulli => self.fit_bernoulli(x, y, class_count.view(), n_samples),
        }

        self.class_count_ = class_count;
        self.fitted_ = true;
        Ok(())
    }

    /// Multinomial NB 的拟合逻辑
    fn fit_multinomial(&mut self, x: ArrayView2<f64>, y: ArrayView1<usize>, n_samples: usize) {
        // 累积每类别每个特征的总和
        let mut feature_count = Array2::<f64>::zeros((self.n_classes_, self.n_features_));
        for i in 0..n_samples {
            let label = y[i];
            for j in 0..self.n_features_ {
                feature_count[(label, j)] += x[(i, j)]
            }
        }

        // P(x_j | y=k) = (count_{kj} + α) / (N_k + α · D)
        self.feature_log_prob_ = Array2::zeros((self.n_classes_, self.n_features_));
        let alpha_d = self.config.alpha * self.n_features_ as f64;
        for k in 0..self.n_classes_ {
            // 当前类别所有特征总计数
            let feature_sum = feature_count.row(k).sum();
            let denom = feature_sum + alpha_d;
            for j in 0..self.n_features_ {
                let num = feature_count[(k, j)] + self.config.alpha;
                self.feature_log_prob_[(k, j)] = (num / denom).ln();
            }
        }
    }

    /// Bernoulli NB 的拟合逻辑
    fn fit_bernoulli(
        &mut self,
        x: ArrayView2<f64>,
        y: ArrayView1<usize>,
        class_count: ArrayView1<f64>,
        n_samples: usize,
    ) {
        let threshold = self.config.binarize_threshold.unwrap_or(0.5);

        // 统计各类别中每个特征的"出现次数"（值 > threshold 的次数）
        let mut feat_pos = Array2::<f64>::zeros((self.n_classes_, self.n_features_));
        for i in 0..n_samples {
            let label = y[i];
            for j in 0..self.n_features_ {
                if x[(i, j)] > threshold {
                    feat_pos[(label, j)] += 1.0;
                }
            }
        }

        // P(x_j=1 | y=k) = (N_{kj} + α) / (N_k + 2α)
        // P(x_j=0 | y=k) = 1 - P(x_j=1 | y=k)
        let mut feat_log_pos = Array2::zeros((self.n_classes_, self.n_features_));
        let mut feat_log_neg = Array2::zeros((self.n_classes_, self.n_features_));
        let two_alpha = 2.0 * self.config.alpha;

        for k in 0..self.n_classes_ {
            let denom = class_count[k] + two_alpha;
            for j in 0..self.n_features_ {
                let p_pos = (feat_pos[(k, j)] + self.config.alpha) / denom;
                feat_log_pos[(k, j)] = p_pos.ln();
                feat_log_neg[(k, j)] = (1.0 - p_pos).ln();
            }
        }

        self.feature_log_prob_ = feat_log_pos;
        self.feature_log_prob_neg_ = Some(feat_log_neg);
    }

    /// 确保模型已训练的检查
    fn ensure_fitted(&self) -> MlResult<()> {
        if !self.fitted_ {
            Err(MlError::NotFitted)
        } else {
            Ok(())
        }
    }

    /// 确保输入特征维度匹配
    fn check_dimensions(&self, x: ArrayView2<f64>) -> MlResult<()> {
        if x.ncols() != self.n_features_ {
            return Err(MlError::DimensionMismatch {
                expected: self.n_features_,
                actual: x.ncols(),
            });
        }
        Ok(())
    }

    /// 预测类别标签
    pub fn predict(&self, x: ArrayView2<f64>) -> MlResult<Array1<usize>> {
        let log_proba = self.predict_log_proba(x)?;
        let n = log_proba.nrows();
        let mut predictions = Array1::zeros(n);

        for i in 0..n {
            // argmax over classes
            let (max_idx, _) = log_proba.row(i).iter().enumerate().fold(
                (0usize, f64::NEG_INFINITY),
                |(best, best_v), (k, &v)| {
                    if v > best_v { (k, v) } else { (best, best_v) }
                },
            );
            predictions[i] = max_idx;
        }
        Ok(predictions)
    }

    /// 预测对数后验概率（未归一化）
    pub fn predict_log_proba(&self, x: ArrayView2<f64>) -> MlResult<Array2<f64>> {
        self.ensure_fitted()?;
        self.check_dimensions(x)?;

        let n = x.nrows();
        let mut log_proba = Array2::zeros((n, self.n_classes_));

        for i in 0..n {
            for k in 0..self.n_classes_ {
                let mut logp = self.class_log_prior_[k];
                for j in 0..self.n_features_ {
                    match &self.feature_log_prob_neg_ {
                        // Bernoulli: 使用二值特征的对数概率
                        Some(neg_prob) => {
                            let threshold = self.config.binarize_threshold.unwrap_or(0.5);
                            if x[(i, j)] > threshold {
                                logp += self.feature_log_prob_[(k, j)];
                            } else {
                                logp += neg_prob[(k, j)];
                            }
                        }
                        // Multinomial
                        None => {
                            logp += x[(i, j)] * self.feature_log_prob_[(k, j)];
                        }
                    }
                }
                log_proba[(i, k)] = logp;
            }
        }
        Ok(log_proba)
    }

    /// 预测后验概率（归一化，每行求和 = 1）
    pub fn predict_proba(&self, x: ArrayView2<f64>) -> MlResult<Array2<f64>> {
        let log_proba = self.predict_log_proba(x)?;
        let (n, k) = log_proba.dim();
        let mut proba = Array2::zeros((n, k));

        // 使用 log-sum-exp 技巧做数值稳定的 softmax
        for i in 0..n {
            let row_max = log_proba.row(i).fold(f64::NEG_INFINITY, |a, &b| a.max(b));
            let mut sum = 0.0f64;
            for c in 0..k {
                let p = (log_proba[(i, c)] - row_max).exp();
                proba[(i, c)] = p;
                sum += p;
            }
            if sum > 0.0 {
                for c in 0..k {
                    proba[(i, c)] /= sum;
                }
            }
        }
        Ok(proba)
    }

    /// 返回训练好的模型参数
    pub fn params(&self) -> Option<(&Array1<f64>, &Array2<f64>)> {
        if self.fitted_ {
            Some((&self.class_log_prior_, &self.feature_log_prob_))
        } else {
            None
        }
    }

    /// 各类别的特征对数概率矩阵（可用于分析关键词等）
    pub fn feature_log_probabilities(&self) -> Option<&Array2<f64>> {
        if self.fitted_ {
            Some(&self.feature_log_prob_)
        } else {
            None
        }
    }

    /// 返回类别数
    pub fn n_classes(&self) -> usize {
        self.n_classes_
    }

    /// 返回特征数
    pub fn n_features(&self) -> usize {
        self.n_features_
    }
}

impl Default for NaiveBayes {
    fn default() -> Self {
        Self::new(NbConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::{Array1, Array2};
    use num::ApproxEq;

    /// Multinomial NB 测试数据
    ///
    /// class0：第一维计数明显更多
    /// class1：第二维计数明显更多
    fn simple_dataset() -> (Array2<f64>, Array1<usize>) {
        let x = Array2::from_shape_vec(
            (6, 2),
            vec![
                5.0, 1.0, 4.0, 1.0, 6.0, 2.0, // class0
                1.0, 5.0, 2.0, 6.0, 1.0, 4.0, // class1
            ],
        )
        .unwrap();

        let y = Array1::from_vec(vec![0, 0, 0, 1, 1, 1]);

        (x, y)
    }

    #[test]
    fn test_fit_and_predict_multinomial() {
        let (x, y) = simple_dataset();
        let mut nb = NaiveBayes::new(NbConfig::new().with_alpha(1.0));

        nb.fit(x.view(), y.view()).unwrap();

        let preds = nb.predict(x.view()).unwrap();
        let correct = preds.iter().zip(y.iter()).filter(|(p, t)| p == t).count();
        assert_eq!(correct, x.nrows());

        // 检查参数是否已训练
        let (_, feature_log_prob) = nb.params().unwrap();
        assert_eq!(feature_log_prob.nrows(), 2);
        assert_eq!(feature_log_prob.ncols(), 2);
    }

    #[test]
    fn test_predict_proba_sums_to_one() {
        let (x, y) = simple_dataset();
        let mut nb = NaiveBayes::default();

        nb.fit(x.view(), y.view()).unwrap();

        let proba = nb.predict_proba(x.view()).unwrap();
        for i in 0..proba.nrows() {
            let row_sum: f64 = proba.row(i).sum();
            assert!(
                (row_sum - 1.0).abs() < 1e-8,
                "row {i}: probability sum = {row_sum}"
            );
        }
    }

    #[test]
    fn test_bernoulli_variant() {
        let x =
            Array2::from_shape_vec((4, 3), vec![1., 0., 1., 1., 1., 1., 0., 1., 0., 0., 0., 0.])
                .unwrap();
        let y = Array1::from_vec(vec![0, 0, 1, 1]);
        let mut nb = NaiveBayes::new(NbConfig::new().bernoulli(Some(0.5)));

        nb.fit(x.view(), y.view()).unwrap();

        let preds = nb.predict(x.view()).unwrap();
        assert_eq!(preds, y);
    }

    #[test]
    fn test_empty_data_error() {
        let x = Array2::from_shape_vec((0, 2), vec![]).unwrap();
        let y = Array1::from_vec(vec![]);
        let mut nb = NaiveBayes::default();

        let result = nb.fit(x.view(), y.view());

        assert!(matches!(result, Err(MlError::EmptyTrainingData)));
    }

    #[test]
    fn test_not_fitted_error() {
        let x = Array2::from_shape_vec((2, 2), vec![1., 2., 3., 4.]).unwrap();
        let nb = NaiveBayes::default();
        let result = nb.predict(x.view());
        assert!(matches!(result, Err(MlError::NotFitted)));
    }

    #[test]
    fn test_dimension_mismatch() {
        let (x, y) = simple_dataset();
        let mut nb = NaiveBayes::default();

        nb.fit(x.view(), y.view()).unwrap();

        let x_wrong =
            Array2::from_shape_vec((2, 5), vec![1., 2., 3., 4., 5., 6., 7., 8., 9., 10.]).unwrap();
        let result = nb.predict(x_wrong.view());
        assert!(matches!(result, Err(MlError::DimensionMismatch { .. })));
    }

    #[test]
    fn test_different_alpha_values() {
        let (x, y) = simple_dataset();

        for alpha in [0.1, 0.5, 1.0, 2.0, 10.0] {
            let mut nb = NaiveBayes::new(NbConfig::new().with_alpha(alpha));

            nb.fit(x.view(), y.view()).unwrap();

            let preds = nb.predict(x.view()).unwrap();
            assert_eq!(preds, y);
        }
    }

    #[test]
    fn test_serde_roundtrip() {
        let (x, y) = simple_dataset();
        let mut nb = NaiveBayes::new(NbConfig::new().with_alpha(0.5));

        nb.fit(x.view(), y.view()).unwrap();

        let json = serde_json::to_string(&nb).unwrap();
        let nb2: NaiveBayes = serde_json::from_str(&json).unwrap();
        assert_eq!(
            nb.predict(x.view()).unwrap(),
            nb2.predict(x.view()).unwrap()
        );

        let p1 = nb.predict_proba(x.view()).unwrap();
        let p2 = nb2.predict_proba(x.view()).unwrap();
        assert_eq!(p1.dim(), p2.dim());
        for (a, b) in p1.iter().zip(p2.iter()) {
            // assert!((a - b).abs() < 1e-12, "left={a}, right={b}");
            assert!(a.approx_eq(b, 1e-12));
        }
    }
}
