#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.fence", format = "(`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict")]
pub struct FenceOp<'a> {
    #[attr(int = "i64")]
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'a>>,
}
