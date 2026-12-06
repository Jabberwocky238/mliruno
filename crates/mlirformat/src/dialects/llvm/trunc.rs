use super::*;

#[mlir::op(
    "llvm.trunc",
    format = "$arg ($overflowFlags^)? attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct TruncOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(name = "overflowFlags", int = "i32", default = "0", bits = "overflow/, /none=0;nsw=1;nuw=2")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
