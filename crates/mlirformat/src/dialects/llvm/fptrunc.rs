#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.fptrunc", format = "$arg (`fastmath` `` $fastmathFlags^)? attr-dict `:` type($arg) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")))]
pub struct FPTruncOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}
