//! NEON（上游 `arm_neon`）：定长 128 / 64 位向量上的点积、矩阵乘累加、长乘。

#[allow(unused_imports)]
use mlircontext::{Attribute, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::mlir;

mod constraints;

use constraints::{NeonVectorOfLength, Sdot2dShapes, SdotResult, SmullWidened};

mod intr_bfmmla;
mod intr_smmla;
mod intr_ummla;
mod intr_usmmla;
mod intr_smull;
mod intr_sdot;
mod op_2d_sdot;

pub use intr_bfmmla::NeonBfmmlaOp;
pub use intr_smmla::NeonSmmlaOp;
pub use intr_ummla::NeonUmmlaOp;
pub use intr_usmmla::NeonUsmmlaOp;
pub use intr_smull::NeonSmullOp;
pub use intr_sdot::NeonSdotOp;
pub use op_2d_sdot::Neon2dSdotOp;
