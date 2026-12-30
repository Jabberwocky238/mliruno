use super::*;

#[mlir::op(
    "llvm.insertelement",
    format = "$value `,` $vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    traits(Pure, AllTypesMatch(vector, res))
)]
pub struct InsertElementOp {
    pub vector: ValueId,
    #[dtype(map(res, crate::Shaped::elem_of))]
    pub value: ValueId,
    pub position: ValueId,
    pub res: Ty,
}
