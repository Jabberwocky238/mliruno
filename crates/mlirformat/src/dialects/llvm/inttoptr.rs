#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.inttoptr", format = "$arg (`dereferenceable` `` $dereferenceable^)? attr-dict `:` type($arg) `to` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct IntToPtrOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dialect = "llvm.dereferenceable")]
    pub dereferenceable: Option<Attribute<'a>>,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}
