use super::*;

#[mlir::op(
    "llvm.trunc",
    format = "$arg (`overflow` `` $overflowFlags^)? attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct TruncOp {
    pub arg: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "llvm.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
