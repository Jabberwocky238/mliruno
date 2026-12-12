//! tosa 方言专属的 pass

mod arith_const_to_tosa_const;
mod convert_integer_type_to_signless;
mod layerwise_constant_fold;
mod optional_decompositions;

pub use arith_const_to_tosa_const::TosaArithConstantToTosaConst;
pub use convert_integer_type_to_signless::TosaConvertIntegerTypeToSignless;
pub use layerwise_constant_fold::TosaLayerwiseConstantFold;
pub use optional_decompositions::TosaOptionalDecompositions;
