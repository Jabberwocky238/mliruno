#[cfg(feature = "dialect.linalg")]
mod convert_tensor_to_linalg;

#[cfg(feature = "dialect.linalg")]
pub use convert_tensor_to_linalg::{ConvertTensorToLinalg};

