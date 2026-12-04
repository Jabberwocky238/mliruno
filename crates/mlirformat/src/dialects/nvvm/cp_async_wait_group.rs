#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.cp.async.wait.group", format = "$n attr-dict")]
pub struct CpAsyncWaitGroupOp<'a> {
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
}
