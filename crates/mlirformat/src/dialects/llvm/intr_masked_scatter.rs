use super::*;

#[mlir::op(
    "llvm.intr.masked.scatter",
    format = "$value `,` $ptrs `,` $mask attr-dict `:` type($value) `,` type($mask) `into` type($ptrs)"
)]
pub struct MaskedScatterOp {
    pub value: ValueId,
    pub ptrs: ValueId,
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
}
