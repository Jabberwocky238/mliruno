use super::*;

use mlircontext::Attr;

/// Loads and transposes a matrix from global memory to registers (available in gfx1250+).
#[mlir::op(
    "rocdl.global.load.tr.b128",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)",
    traits(LLVM_PointerInAddressSpace<1>(ptr), LLVM_Type(res), Reads(ptr))
)]
pub struct GlobalLoadTr8B128Op {
    pub ptr: ValueId,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    pub res: Ty,
}
