#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.sdiv`: equivalent to bvsdiv in SMT-LIB
///
/// This operation performs two's complement signed division. The semantics are
/// equivalent to the `bvsdiv` operator defined in the SMT-LIB 2.7
/// standard. More precisely in the [theory of FixedSizeBitVectors](https://smtlib.cs.uiowa.edu/Theories/FixedSizeBitVectors.smt2)
/// and the [QF_BV logic](https://smtlib.cs.uiowa.edu/Logics/QF_BV.smt2)
/// describing closed quantifier-free formulas over the theory of fixed-size
/// bit-vectors.
#[mlir::op("smt.bv.sdiv", format = "$lhs `,` $rhs attr-dict `:` qualified(type($result))", results(result))]
pub struct BVSDivOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[dtype(strip = "smt.bv")]
    pub result: Type<'a>,
}
