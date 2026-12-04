#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.constant`: produce a constant bit-vector
///
/// This operation produces an SSA value equal to the bit-vector constant
/// specified by the 'value' attribute.
/// Refer to the `BitVectorAttr` documentation for more information about
/// the semantics of bit-vector constants, their format, and associated sort.
/// The result type always matches the attribute's type.
///
/// Examples:
/// ```mlir
/// %c92_bv8 = smt.bv.constant #smt.bv<92> : !smt.bv<8>
/// %c5_bv4 = smt.bv.constant #smt.bv<5> : !smt.bv<4>
/// ```
#[mlir::op("smt.bv.constant", format = "qualified($value) attr-dict", results(result))]
pub struct BVConstantOp<'a> {
    #[attr(dialect = "smt.bv")]
    pub value: Attribute<'a>,
    #[dtype(of = value, strip = "smt.bv")]
    pub result: Type<'a>,
}
