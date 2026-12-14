use super::*;

/// tensor memory load instructions
#[mlir::op(
    "nvvm.tcgen05.ld",
    format = "$tmemAddr (`,` $offset^)? (`pack` $pack^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<Tcgen05LdStVector>(res), LLVM_PointerInAddressSpace<6>(tmem_addr), I64(offset), Tcgen05Ld(shape, offset, res))
)]
pub struct Tcgen05LdOp {
    pub pack: bool,
    #[attr(dialect = "nvvm.tcgen05_ldst_shape")]
    pub shape: Attribute<'static>,
    #[name = "tmemAddr"]
    pub tmem_addr: ValueId,
    #[dtype(is = i64)]
    pub offset: Option<ValueId>,
    pub res: Type<'static>,
}
