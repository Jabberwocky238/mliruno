#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.select", format = "$condition `,` $trueValue `,` $falseValue attr-dict `:` type($condition) `,` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")))]
pub struct SelectOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(res, name = "trueValue")]
    pub true_value: ValueId,
    #[slot(res, name = "falseValue")]
    pub false_value: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub condition_ty: Type<'a>,
    pub res: Type<'a>,
}
