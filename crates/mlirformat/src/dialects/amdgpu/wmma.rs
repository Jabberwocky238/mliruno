#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.wmma`: MLIR wrapper for wmma instructions
///
/// The `amdgpu.wmma` op is an MLIR wrapper around intrinsics for various `wmma`
/// instructions in the AMDGPU architecture, which perform matrix multiplication.
///
/// On gfx11/RDNA3, wmma intrinsics have M=N=K=16 dimensions.
///
/// On gfx12/RDNA4, wmma intrinsics have M=N=16 dimensions and support K=16 for
/// all element types, and K=32 for i4 sources.
///
/// On gfx1250, wmma intrinsics have M=N=16 and K dimensions of 4, 32, 64, or 128,
/// depending on the element types.
///
/// On gfx11/RDNA3, emitting f16->f16 (or bf16->bf16) wmma the output is a 16xf16
/// (or 16xbf16) vector containing only 8 valid values:
///   - If `subwordOffset` is 0, then the output is stored at indices 0, 2, 4, ..., 14.
///   - If `subwordOffset` is 1, then the output is stored at indices 1, 3, 5, ..., 15.
/// On gfx12/RDNA4 and gfx1250, the result is instead returned as vector where all
/// the values are valid and the `subwordOffset` must be `0`, as it cannot be used.
///
/// `unsignedA` and `unsignedB` flag that the `int8` LLVM inputs are unsigned.
///
/// The `clamp` flag is used to saturate the output of type T to `numeric_limits<T>::max()`
/// in case of overflow.
///
/// The `wave64`attribute indicates whether an op is designed for 64 threads wavefont.
///
/// Example:
/// ```mlir
///   %0 = amdgpu.wmma 16x16x16 %matA * %matB + %matC : vector<8xf16>, vector<8xf16>, vector<8xf16>
///
///   %1 = amdgpu.wmma 16x16x64 %matD * %matE + %matF : vector<32xi8>, vector<8xf32>, vector<8xf32>
///
///   %2 = amdgpu.wmma 16x16x128 %matG * %matH + %matI : vector<64xf4E2M1FN>, vector<64xf4E2M1FN>, vector<8xf32>
///
///   %3 = amdgpu.wmma 16x16x4 %matJ * %matK + %matL : vector<2xf32>, vector<2xf32>, vector<8xf32>
/// ```
#[mlir::op("amdgpu.wmma", format = "custom<MNKDimensionList>($m, $n, $k) $sourceA `*` $sourceB `+` $destC attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)", results(dest_d), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("unsignedA" = C::Unit, "unsignedB" = C::Unit, "clamp" = C::Unit))]
pub struct WMMAOp<'a> {
    #[slot(source_a_ty, name = "sourceA")]
    pub source_a: ValueId,
    #[slot(source_b_ty, name = "sourceB")]
    pub source_b: ValueId,
    #[slot(dest_d, name = "destC")]
    pub dest_c: ValueId,
    #[attr(int = "i32")]
    pub m: Attribute<'a>,
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
    #[attr(int = "i32")]
    pub k: Attribute<'a>,
    #[attr(name = "subwordOffset", int = "i32", default = "0")]
    pub subword_offset: Option<Attribute<'a>>,
    #[attr(name = "unsignedA")]
    pub unsigned_a: bool,
    #[attr(name = "unsignedB")]
    pub unsigned_b: bool,
    pub clamp: bool,
    pub source_a_ty: Type<'a>,
    pub source_b_ty: Type<'a>,
    pub dest_d: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wmma_doc {
            input: r#"func.func @f(%matA: vector<8xf16>, %matB: vector<8xf16>, %matC: vector<8xf16>) {
    %0 = amdgpu.wmma 16x16x16 %matA * %matB + %matC : vector<8xf16>, vector<8xf16>, vector<8xf16>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<8xf16>, %arg1: vector<8xf16>, %arg2: vector<8xf16>) {
    %0 = amdgpu.wmma 16x16x16 %arg0 * %arg1 + %arg2 : vector<8xf16>, vector<8xf16>, vector<8xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf16>, vector<8xf16>, vector<8xf16>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<8xf16>, %arg1: vector<8xf16>, %arg2: vector<8xf16>):
    %0 = "amdgpu.wmma"(%arg0, %arg1, %arg2) <{k = 16 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<8xf16>, vector<8xf16>, vector<8xf16>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
