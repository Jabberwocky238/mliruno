#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.scmp", format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands), effects())]
pub struct SCmpOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    pub res: Type<'a>,
}
