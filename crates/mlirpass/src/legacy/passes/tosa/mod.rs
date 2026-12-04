mod tosa_to_arith;
mod tosa_to_linalg;
mod tosa_to_linalg_named;
mod tosa_to_scf;
mod tosa_to_tensor;
#[cfg(all(feature = "dialect.func", feature = "target.spirv"))]
mod tosa_to_spirv_tosa;

pub use tosa_to_arith::{TosaToArithPass};
pub use tosa_to_linalg::{TosaToLinalgPass};
pub use tosa_to_linalg_named::{TosaToLinalgNamedPass};
pub use tosa_to_scf::{TosaToScfPass};
pub use tosa_to_tensor::{TosaToTensorPass};
#[cfg(all(feature = "dialect.func", feature = "target.spirv"))]
pub use tosa_to_spirv_tosa::{TosaToSpirvTosaMarkGraphConstantsPass, TosaToSpirvTosaPass};
#[cfg(feature = "dialect.ml_program")]
mod tosa_to_ml_program;
#[cfg(feature = "dialect.ml_program")]
pub use tosa_to_ml_program::TosaToMlProgramPass;
