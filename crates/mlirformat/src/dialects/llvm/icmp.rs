use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.icmp", generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands)
)]
pub struct ICmpOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub predicate: ICmpPredicate,
    #[dtype(i1 = lhs)]
    pub res: Type<'static>,
}
