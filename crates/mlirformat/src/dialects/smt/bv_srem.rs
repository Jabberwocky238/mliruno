#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.srem`: equivalent to bvsrem in SMT-LIB
///
/// This operation performs two's complement signed remainder (sign follows dividend). The semantics are
/// equivalent to the `bvsrem` operator defined in the SMT-LIB 2.7
/// standard. More precisely in the [theory of FixedSizeBitVectors](https://smtlib.cs.uiowa.edu/Theories/FixedSizeBitVectors.smt2)
/// and the [QF_BV logic](https://smtlib.cs.uiowa.edu/Logics/QF_BV.smt2)
/// describing closed quantifier-free formulas over the theory of fixed-size
/// bit-vectors.
#[mlir::op("smt.bv.srem", format = "$lhs `,` $rhs attr-dict `:` qualified(type($result))", results(result))]
pub struct BVSRemOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[dtype(strip = "smt.bv")]
    pub result: Type<'a>,
}
