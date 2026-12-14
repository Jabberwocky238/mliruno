use super::*;

#[mlir::op(
    "nvvm.cp.async.shared.global",
    format = "$dst `,` $src `,` $size `,` `cache` `=` $modifier (`,` $cpSize^)? attr-dict `:` type(operands)",
    traits(I32Attr(size), LLVM_PointerInAddressSpace<3>(dst), LLVM_PointerInAddressSpace<1>(src), I32(cp_size), CpAsync(size, modifier))
)]
pub struct CpAsyncOp {
    pub dst: ValueId,
    pub src: ValueId,
    #[attr(int = "i32")]
    pub size: Attribute<'static>,
    #[attr(dialect = "nvvm<load_cache_modifier")]
    pub modifier: Attribute<'static>,
    #[name = "cpSize"]
    pub cp_size: Option<ValueId>,
}
