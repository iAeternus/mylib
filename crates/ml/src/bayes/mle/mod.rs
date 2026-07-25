pub mod bernoulli;
pub mod gradient_ascent;
pub mod mvn;
pub mod normal;

use ndarray::{Array1, Array2};
use ndarray_linalg::Inverse;

use crate::error::{MlError, MlResult};

/// 可进行最大似然估计的统计模型
///
/// 实现者需提供：
/// - `encode_parameters` / `decode_parameters`：参数的一维向量表示
/// - `fit`：从数据估计参数（可包含闭式解或调用优化器）
/// - `log_likelihood`、`gradient`、`fisher_information`：统计推断所需函数
///
/// 有闭式解的模型（如 NormalMLE、BernoulliMLE）在 `fit` 中直接计算；
/// 无闭式解的模型应在 `fit` 中调用优化器，并通过 `decode` 写回参数
pub trait MleModel {
    /// 将结构化参数编码为一维向量
    fn encode_parameters(&self) -> MlResult<Array1<f64>>;

    /// 用一维向量更新模型参数
    fn decode_parameters(&mut self, params: &Array1<f64>) -> MlResult<()>;

    /// 从数据拟合模型参数
    fn fit(&mut self, x: &Array2<f64>) -> MlResult<()>;

    /// 在当前参数下计算平均对数似然
    fn log_likelihood(&self, x: &Array2<f64>) -> MlResult<f64>;

    /// 对数似然关于编码后参数向量的梯度
    fn gradient(&self, x: &Array2<f64>) -> MlResult<Array1<f64>>;

    /// 计算 Fisher 信息矩阵
    fn fisher_information(&self, x: &Array2<f64>) -> MlResult<Array2<f64>>;

    /// 参数估计的标准误差
    fn standard_errors(&self, x: &Array2<f64>) -> MlResult<Array1<f64>> {
        let fisher = self.fisher_information(x)?;
        let n = x.nrows() as f64;
        let inv = fisher.inv()?;
        let mut se = Array1::zeros(inv.nrows());
        for (i, val) in inv.diag().iter().enumerate() {
            if *val <= 0.0 {
                return Err(MlError::Numerical(format!(
                    "negative variance at index {}",
                    i
                )));
            }
            se[i] = (*val / n).sqrt();
        }
        Ok(se)
    }
}
