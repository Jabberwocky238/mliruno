#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.zip.x2`: Multi-vector two-way zip op
///
/// This operation interleaves elements from two input SVE vectors, returning
/// two new SVE vectors (`resultV1` and `resultV2`), which contain the low and
/// high halves of the result respectively.
///
/// Example:
/// ```mlir
/// // sourceV1 = [ A1, A2, A3, ... An ]
/// // sourceV2 = [ B1, B2, B3, ... Bn ]
/// // (resultV1, resultV2) = [ A1, B1, A2, B2, A3, B3, ... An, Bn ]
/// %resultV1, %resultV2 = arm_sve.zip.x2 %sourceV1, %sourceV2 : vector<[16]xi8>
/// ```
///
/// Note: This requires SME 2 (`+sme2` in LLVM target features)
///
/// [Source](https://developer.arm.com/documentation/ddi0602/2023-12/SME-Instructions/ZIP--two-registers---Interleave-elements-from-two-vectors-?lang=en)
#[mlir::op("arm_sve.zip.x2", format = "$sourceV1 `,` $sourceV2 attr-dict `:` type($sourceV1)", results(result_v1, result_v2), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ZipX2Op<'a> {
    #[slot(result_v1, name = "sourceV1")]
    pub source_v1: ValueId,
    #[slot(result_v1, name = "sourceV2")]
    pub source_v2: ValueId,
    pub result_v1: Type<'a>,
    #[dtype(eq = result_v1)]
    pub result_v2: Type<'a>,
}
