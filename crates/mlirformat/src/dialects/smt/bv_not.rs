#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.not`: equivalent to bvnot in SMT-LIB
///
/// This operation performs bitwise negation. The semantics are
/// equivalent to the `bvnot` operator defined in the SMT-LIB 2.7
/// standard. More precisely in the [theory of FixedSizeBitVectors](https://smtlib.cs.uiowa.edu/Theories/FixedSizeBitVectors.smt2)
/// and the [QF_BV logic](https://smtlib.cs.uiowa.edu/Logics/QF_BV.smt2)
/// describing closed quantifier-free formulas over the theory of fixed-size
/// bit-vectors.
#[mlir::op("smt.bv.not", format = "$input attr-dict `:` qualified(type($result))", results(result))]
pub struct BVNotOp<'a> {
    #[slot(result)]
    pub input: ValueId,
    #[dtype(strip = "smt.bv")]
    pub result: Type<'a>,
}
