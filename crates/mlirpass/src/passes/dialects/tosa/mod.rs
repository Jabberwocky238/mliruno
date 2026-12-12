//! tosa 方言专属的 pass

mod layerwise_constant_fold;
mod optional_decompositions;

pub use layerwise_constant_fold::TosaLayerwiseConstantFold;
pub use optional_decompositions::TosaOptionalDecompositions;
