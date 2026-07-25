use ndarray::{Array1, Array2, Axis, s};
use serde::{Deserialize, Serialize};

use crate::{
    bayes::MleModel,
    error::{MlError, MlResult},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalMLE {
    mu: Option<Array1<f64>>,
    sigma: Option<Array2<f64>>,
    n_samples: usize,
    n_features: usize,
}

impl NormalMLE {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mu(&self) -> MlResult<&Array1<f64>> {
        self.mu.as_ref().ok_or(MlError::NotFitted)
    }

    pub fn sigma(&self) -> MlResult<&Array2<f64>> {
        self.sigma.as_ref().ok_or(MlError::NotFitted)
    }
}

impl Default for NormalMLE {
    fn default() -> Self {
        Self {
            mu: None,
            sigma: None,
            n_samples: 0,
            n_features: 0,
        }
    }
}

impl MleModel for NormalMLE {
    fn encode_parameters(&self) -> MlResult<Array1<f64>> {
        let mu = self.mu()?;
        let sigma = self.sigma()?;
        let d = mu.len();
        let mut flat = Array1::zeros(d + d * d);
        flat.slice_mut(s![..d]).assign(mu);
        flat.slice_mut(s![d..]).assign(
            &sigma
                .as_standard_layout()
                .to_owned()
                .into_shape_with_order(d * d)
                .unwrap(),
        );
        Ok(flat)
    }

    fn decode_parameters(&mut self, params: &Array1<f64>) -> MlResult<()> {
        let d = self.n_features;
        if params.len() != d + d * d {
            return Err(MlError::Numerical("wrong parameter length".into()));
        }
        let mu = params.slice(s![..d]).to_owned();
        let sigma = Array2::from_shape_vec((d, d), params.slice(s![d..]).to_vec())
            .map_err(|_| MlError::Numerical("shape error".into()))?;
        self.mu = Some(mu);
        self.sigma = Some(sigma);
        Ok(())
    }

    fn fit(&mut self, x: &Array2<f64>) -> MlResult<()> {
        let (n, d) = (x.nrows(), x.ncols());
        if n == 0 || d == 0 {
            return Err(MlError::EmptyTrainingData);
        }
        let mu = x.mean_axis(Axis(0)).unwrap();
        let centered = x - &mu;
        let sigma = centered.t().dot(&centered) / n as f64;
        self.mu = Some(mu);
        self.sigma = Some(sigma);
        self.n_samples = n;
        self.n_features = d;
        Ok(())
    }

    fn gradient(&self, x: &Array2<f64>) -> MlResult<Array1<f64>> {
        todo!()
    }

    fn log_likelihood(&self, x: &Array2<f64>) -> MlResult<f64> {
        todo!()
    }

    fn fisher_information(&self, x: &Array2<f64>) -> MlResult<Array2<f64>> {
        todo!()
    }
}
