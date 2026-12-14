use super::*;

#[mlir::op(
    "llvm.inttoptr",
    format = "$arg (`dereferenceable` `` $dereferenceable^)? attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<AnySignlessInteger>(arg), LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(res))
)]
pub struct IntToPtrOp {
    pub arg: ValueId,
    #[attr(dialect = "llvm.dereferenceable")]
    pub dereferenceable: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
