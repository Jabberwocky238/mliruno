use super::*;

#[mlir::op(
    "vector.from_elements",
    format = "$elements attr-dict `:` type($dest)",
    traits(Pure, FixedVectorOfAnyRank<AnyType>(dest))
)]
pub struct FromElementsOp {
    #[dtype(el = dest)]
    pub elements: Vec<ValueId>,
    pub dest: Ty,
}
