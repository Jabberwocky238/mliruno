pub(crate) mod canonicalize;
#[cfg(feature = "dialect.linalg")]
mod to_linalg;

#[cfg(feature = "dialect.linalg")]
pub use to_linalg::{TensorToLinalg};
pub use canonicalize::TensorCanon;

