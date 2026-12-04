#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.fence", format = "(`syncscope` `(` $syncscope^ `)`)? $ordering attr-dict", ods("ordering" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 4, 5, 6, 7]) }, "syncscope" = C::Str))]
pub struct FenceOp<'a> {
    #[attr(int = "i64")]
    pub ordering: AtomicOrdering,
    pub syncscope: Option<Attribute<'a>>,
}
