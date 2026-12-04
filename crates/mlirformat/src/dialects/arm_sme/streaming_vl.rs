#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.streaming_vl`: Query the streaming vector length
///
/// This operation returns the streaming vector length (SVL) for a given type
/// size. Unlike `vector.vscale` the value returned is invariant to the
/// streaming mode.
///
/// Example:
/// ```mlir
/// // Streaming vector length in:
/// // - bytes (8-bit, SVL.B)
/// %svl_b = arm_sme.streaming_vl <byte>
/// // - half words (16-bit, SVL.H)
/// %svl_h = arm_sme.streaming_vl <half>
/// // - words (32-bit, SVL.W)
/// %svl_w = arm_sme.streaming_vl <word>
/// // - double words (64-bit, SVL.D)
/// %svl_d = arm_sme.streaming_vl <double>
/// ```
#[mlir::op("arm_sme.streaming_vl", format = "$type_size attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("type_size" = C::DialectCases("arm_sme.type_size", Pick::OneOf(&["byte", "half", "word", "double"]))), kinds(results = [K::Index]))]
pub struct StreamingVLOp<'a> {
    #[attr(dialect = "arm_sme.type_size")]
    pub type_size: Attribute<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
