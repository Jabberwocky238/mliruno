use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.icmp",
    generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameTypeOperands)
)]
pub struct ICmpOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub predicate: ICmpPredicate,
    #[dtype(i1 = lhs)]
    pub res: Type<'static>,
}
