use super::*;

use mlircontext::Attr;

/// Loads and transposes a matrix from ds memory to registers (available in gfx1250+).
#[mlir::op(
    "rocdl.ds.load.tr6.b96",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)",
    traits(LLVM_PointerInAddressSpace<3>(ptr), LLVM_Type(res), Reads(ptr))
)]
pub struct DsLoadTr6B96Op {
    pub ptr: ValueId,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    pub res: Ty,
}
