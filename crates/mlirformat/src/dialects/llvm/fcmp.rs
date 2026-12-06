use super::*;

// TODO: 旧版为手写 custom 形式（Parse/Print），需手写 IRParse / IRPrint
#[mlir::op(
    "llvm.fcmp", generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands)
)]
pub struct FCmpOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(int = "i64")]
    pub predicate: FCmpPredicate,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    #[dtype(i1 = lhs)]
    pub res: Type<'static>,
}
