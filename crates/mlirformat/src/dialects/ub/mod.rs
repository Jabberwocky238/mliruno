use crate::Attribute;
use crate::Type;
use crate::mlir;

mod poison;
pub use poison::*;
mod unreachable;
pub use unreachable::*;

#[mlir::dialect(
    "ub",
    ops = [PoisonOp, UnreachableOp],
    materializer
)]
pub struct UbDialect;
