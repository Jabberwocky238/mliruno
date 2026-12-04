pub(crate) mod canonicalize;
mod to_std;

pub use to_std::{ShapeToStd};
pub use canonicalize::ShapeCanon;
#[cfg(feature = "dialect.cf")]
mod constraints;
#[cfg(feature = "dialect.cf")]
pub use constraints::ShapeConstraints;
