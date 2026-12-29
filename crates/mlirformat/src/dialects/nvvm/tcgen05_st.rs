use super::*;

use mlircontext::Attr;

/// tensor memory store instructions
#[mlir::op(
    "nvvm.tcgen05.st",
    format = "$tmemAddr `,` $val (`,` $offset^)? (`unpack` $unpack^)? attr-dict `:` type($val)",
    traits(AnyTypeOf<Tcgen05LdStVector>(val), LLVM_PointerInAddressSpace<6>(tmem_addr), I64(offset), Tcgen05St(shape, val, offset))
)]
pub struct Tcgen05StOp {
    pub unpack: bool,
    #[attr(dialect = "nvvm.tcgen05_ldst_shape")]
    pub shape: Attr,
    #[name = "tmemAddr"]
    pub tmem_addr: ValueId,
    pub val: ValueId,
    #[dtype(is = i64)]
    pub offset: Option<ValueId>,
}
