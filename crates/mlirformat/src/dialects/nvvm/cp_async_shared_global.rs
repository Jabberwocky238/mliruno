use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvvm.cp.async.shared.global",
    format = "$dst `,` $src `,` $size `,` `cache` `=` $modifier (`,` $cpSize^)? attr-dict `:` type(operands)",
    traits(I32Attr(size), LLVM_PointerInAddressSpace<3>(dst), LLVM_PointerInAddressSpace<1>(src), I32(cp_size), CpAsync(size, modifier))
)]
pub struct CpAsyncOp {
    pub dst: ValueId,
    pub src: ValueId,
    #[attr(int = "i32")]
    pub size: Attr,
    #[attr(dialect = "nvvm<load_cache_modifier")]
    pub modifier: Attr,
    #[name = "cpSize"]
    pub cp_size: Option<ValueId>,
}
