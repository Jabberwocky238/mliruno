#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.extract`: bit-vector extraction
///
/// This operation extracts the range of bits starting at the 'lowBit' index
/// (inclusive) up to the 'lowBit' + result-width index (exclusive). The
/// semantics are equivalent to the `extract` operator defined in the SMT-LIB
/// 2.7 standard. More precisely in the
/// [theory of FixedSizeBitVectors](https://smtlib.cs.uiowa.edu/Theories/FixedSizeBitVectors.smt2)
/// and the [QF_BV logic](https://smtlib.cs.uiowa.edu/Logics/QF_BV.smt2)
/// describing closed quantifier-free formulas over the theory of fixed-size
/// bit-vectors.
///
/// Note that `smt.bv.extract %bv from 2 : (!smt.bv<32>) -> !smt.bv<16>` is
/// equivalent to `((_ extract 17 2) bv)`, i.e., the SMT-LIB operator takes the
/// low and high indices where both are inclusive. The following equivalence
/// holds: `(= ((_ extract 3 0) #x0f) #xf)`
#[mlir::op("smt.bv.extract", format = "$input `from` $lowBit attr-dict `:` functional-type($input, $result)", results(result))]
pub struct ExtractOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(name = "lowBit", int = "i32")]
    pub low_bit: Attribute<'a>,
    #[dtype(strip = "smt.bv")]
    pub input_ty: Type<'a>,
    #[dtype(strip = "smt.bv")]
    pub result: Type<'a>,
}
