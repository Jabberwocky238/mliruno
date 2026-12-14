use super::*;

/// Loads and transposes a matrix from global memory to registers (available in gfx1250+).
#[mlir::op(
    "rocdl.global.load.tr.b128",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)",
    traits(LLVM_PointerInAddressSpace<1>(ptr), LLVM_Type(res), Reads(ptr))
)]
pub struct GlobalLoadTr8B128Op {
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
