use super::*;

/// Tcgen05 tensor memory load and reduce instructions
#[mlir::op(
    "nvvm.tcgen05.ld.red",
    format = "$op $addr (`,` $offset^)? attr-dict `:` type($data) `,` type($redVal)",
    traits(AnyAttrOf<(NVVM_ReductionKindAttr,)>(op), AnyTypeOf<Tcgen05LdRedVector>(data), LLVM_PointerInAddressSpace<6>(addr), I64(offset), AnyTypeOf<(I32, F32)>(red_val), Tcgen05LdRed(op, abs, nan, data, red_val))
)]
pub struct Tcgen05LdRedOp {
    #[attr(dialect = "nvvm.tcgen05_ldst_shape")]
    pub shape: Attribute<'static>,
    #[attr(dialect = "nvvm<reduction_kind")]
    pub op: Attribute<'static>,
    pub abs: bool,
    pub nan: bool,
    pub addr: ValueId,
    #[dtype(is = i64)]
    pub offset: Option<ValueId>,
    pub data: Type<'static>,
    #[name = "redVal"]
    pub red_val: Type<'static>,
}
