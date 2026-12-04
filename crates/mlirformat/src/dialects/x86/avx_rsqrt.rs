#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.rsqrt`: Rsqrt
#[mlir::op("x86.avx.rsqrt", format = "$a attr-dict `:` type($a)", results(b), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType, X86IntrinsicOp), effects(), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct RsqrtOp<'a> {
    #[slot(b)]
    pub a: ValueId,
    pub b: Type<'a>,
}
