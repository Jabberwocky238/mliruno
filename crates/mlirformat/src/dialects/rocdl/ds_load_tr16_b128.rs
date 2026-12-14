use super::*;

/// Loads and transposes a matrix from ds memory to registers (available in gfx1250+).
#[mlir::op(
    "rocdl.ds.load.tr16.b128",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)",
    traits(LLVM_PointerInAddressSpace<3>(ptr), LLVM_Type(res), Reads(ptr))
)]
pub struct DsLoadTr16B128Op {
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
