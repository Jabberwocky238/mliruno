#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv2int`: Convert an SMT bit-vector to an SMT integer.
///
/// Create an integer from the bit-vector argument `input`. If `is_signed` is
/// present, the bit-vector is treated as two's complement signed.  Otherwise,
/// it is treated as an unsigned integer in the range [0..2^N-1], where N is
/// the number of bits in `input`.
#[mlir::op("smt.bv2int", format = "$input (`signed` $is_signed^)? attr-dict `:` qualified(type($input))", results(result))]
pub struct BV2IntOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub is_signed: bool,
    #[dtype(strip = "smt.bv")]
    pub input_ty: Type<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}
