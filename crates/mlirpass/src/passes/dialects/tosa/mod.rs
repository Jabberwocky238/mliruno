//! tosa 方言专属的 pass

mod layerwise_constant_fold;

pub use layerwise_constant_fold::TosaLayerwiseConstantFold;
