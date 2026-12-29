use super::*;

#[mlir::op(
    "llvm.intr.prefetch",
    traits(LLVM_AnyPointer(addr), I32Attr(rw), I32Attr(hint), I32Attr(cache))
)]
pub struct Prefetch {
    pub addr: ValueId,
    #[attr(int = "i32")]
    pub rw: Attribute<'static>,
    #[attr(int = "i32")]
    pub hint: Attribute<'static>,
    #[attr(int = "i32")]
    pub cache: Attribute<'static>,
}

// 没有 custom 形式
impl crate::IRParse<'_> for Prefetch {}

impl crate::IRPrint for Prefetch {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
