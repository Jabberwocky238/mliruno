#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.frexp", format = "`(` $val `)` attr-dict `:` functional-type($val, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")))]
pub struct FractionExpOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub val_ty: Type<'a>,
    pub res: Type<'a>,
}
