use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.reduction",
    format = "$kind `,` $vector (`,` $acc^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($vector) `into` type($dest)",
    traits(Pure, AllTypesMatch(acc, dest), Reduction(vector, kind, dest))
)]
pub struct ReductionOp {
    pub vector: ValueId,
    pub acc: Vec<ValueId>,
    #[attr(dialect = "vector.kind")]
    pub kind: Attr,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attr>,
    pub dest: Ty,
}
