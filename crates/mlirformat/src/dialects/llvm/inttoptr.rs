use super::*;

#[mlir::op(
    "llvm.inttoptr",
    format = "$arg (`dereferenceable` `` $dereferenceable^)? attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct IntToPtrOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dialect = "llvm.dereferenceable")]
    pub dereferenceable: Option<Attribute<'static>>,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
