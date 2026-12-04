#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.cp.async.wait.group", format = "$n attr-dict", ods("n" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct CpAsyncWaitGroupOp<'a> {
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
}
