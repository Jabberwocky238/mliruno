#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.zip.x4`: Multi-vector four-way zip op
///
/// This operation interleaves elements from four input SVE vectors, returning
/// four new SVE vectors, each of which contain a quarter of the result. The
/// first quarter will be in `resultV1`, second in `resultV2`, third in
/// `resultV3`, and fourth in `resultV4`.
///
/// ```mlir
/// // sourceV1 = [ A1, A2, ... An ]
/// // sourceV2 = [ B1, B2, ... Bn ]
/// // sourceV3 = [ C1, C2, ... Cn ]
/// // sourceV4 = [ D1, D2, ... Dn ]
/// // (resultV1, resultV2, resultV3, resultV4)
/// //   = [ A1, B1, C1, D1, A2, B2, C2, D2, ... An, Bn, Cn, Dn ]
/// %resultV1, %resultV2, %resultV3, %resultV4 = arm_sve.zip.x4
///   %sourceV1, %sourceV2, %sourceV3, %sourceV4 : vector<[16]xi8>
/// ```
///
/// **Warning:** The result of this op is undefined for 64-bit elements on
/// hardware with less than 256-bit vectors!
///
/// Note: This requires SME 2 (`+sme2` in LLVM target features)
///
/// [Source](https://developer.arm.com/documentation/ddi0602/2023-12/SME-Instructions/ZIP--four-registers---Interleave-elements-from-four-vectors-?lang=en)
#[mlir::op("arm_sve.zip.x4", format = "$sourceV1 `,` $sourceV2 `,` $sourceV3 `,` $sourceV4 attr-dict `:` type($sourceV1)", results(result_v1, result_v2, result_v3, result_v4), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ZipX4Op<'a> {
    #[slot(result_v1, name = "sourceV1")]
    pub source_v1: ValueId,
    #[slot(result_v1, name = "sourceV2")]
    pub source_v2: ValueId,
    #[slot(result_v1, name = "sourceV3")]
    pub source_v3: ValueId,
    #[slot(result_v1, name = "sourceV4")]
    pub source_v4: ValueId,
    pub result_v1: Type<'a>,
    #[dtype(eq = result_v1)]
    pub result_v2: Type<'a>,
    #[dtype(eq = result_v1)]
    pub result_v3: Type<'a>,
    #[dtype(eq = result_v1)]
    pub result_v4: Type<'a>,
}
