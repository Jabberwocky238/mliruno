use mlircontext::{Ty, ValueId};

use crate::mlir;
use super::Pred;

#[mlir::op(
    "t.cmpi",
    format = "$predicate `,` $lhs `,` $rhs attr-dict `:` type($lhs)",
    traits(AllTypesMatch(lhs, rhs))
)]
pub struct CmpI {
    pub predicate: Pred,
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[dtype(map(lhs, crate::Shaped::i1_like))]
    pub result: Ty,
}
