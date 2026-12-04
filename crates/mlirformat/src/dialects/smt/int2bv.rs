#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int2bv`: Convert an integer to an inferred-width bitvector.
///
/// Designed to lower directly to an operation of the same name in Z3. The Z3
/// C API describes the semantics as follows:
/// Create an n bit bit-vector from the integer argument t1.
/// The resulting bit-vector has n bits, where the i'th bit (counting from 0
/// to n-1) is 1 if (t1 div 2^i) mod 2 is 1.
/// The node t1 must have integer sort.
#[mlir::op("smt.int2bv", format = "$input attr-dict `:` qualified(type($result))", results(result))]
pub struct Int2BVOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = "!smt.int")]
    pub input_ty: Type<'a>,
    #[dtype(strip = "smt.bv")]
    pub result: Type<'a>,
}
