#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.ldexp", format = "`(` $val `,` $power `)` attr-dict `:` functional-type($val $power, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("fastmathFlags" = C::Dialect("llvm.fastmath")), kinds(operands = [K::Any, K::Integer]))]
pub struct LoadExpOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(power_ty)]
    pub power: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub val_ty: Type<'a>,
    pub power_ty: Type<'a>,
    pub res: Type<'a>,
}
