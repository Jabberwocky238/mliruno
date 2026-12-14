use super::*;

#[mlir::op(
    "rocdl.ds.read.tr16.b64",
    format = "$ptr attr-dict `:` type($ptr) `->` type($res)",
    traits(LLVM_PointerInAddressSpace<3>(ptr), LLVM_Type(res), Reads(ptr))
)]
pub struct DsReadTr16B64Op {
    #[dtype(stripped = "!llvm.ptr")]
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'static>>,
    pub noalias_scopes: Option<Attribute<'static>>,
    pub tbaa: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
