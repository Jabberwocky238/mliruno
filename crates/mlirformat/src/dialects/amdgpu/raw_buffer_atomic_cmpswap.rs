#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_atomic_cmpswap`: Raw Buffer Atomic compare-and-swap
///
/// The `amdgpu.raw_buffer_atomic_cmpswap` op is a wrapper around the
/// buffer-based atomic compare-and-swap min available on AMD GPUs.
///
/// The index into the buffer is computed as for `memref.store` with the addition
/// of `indexOffset` (which is used to aid in emitting vectorized code) and,
/// if present `sgprOffset` (which is added after bounds checks and includes
/// any non-zero offset on the memref type).
///
/// All indexing components are given in terms of the memref's element size, not
/// the byte lengths required by the intrinsic.
///
/// Out of bounds atomic operations are ignored in hardware.
///
/// See `amdgpu.raw_buffer_load` for a description of how the underlying
/// instruction is constructed.
#[mlir::op(
    "amdgpu.raw_buffer_atomic_cmpswap",
    verifier,
    format = "attr-dict $src `,` $cmp `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) `,` type($indices)",
    results(value),
    traits(AttrSizedOperandSegments),
    effects(
        read(operand = 2),
        write(operand = 2)
    ),
    ods(
        "boundsCheck" = C::Bool,
        "indexOffset" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types(
        "src" = Tp::Not(&Tp::Token),
        "cmp" = Tp::Not(&Tp::Token),
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "sgprOffset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "value" = Tp::Not(&Tp::Token)
    ),
    matches(
        "all of {src, cmp, value} have same type" = Same(
            What::Type,
            &[
                "src",
                "cmp",
                "value"
            ]
        ),
        "all of {value, memref} have same element type" = Same(
            What::Elem,
            &[
                "value",
                "memref"
            ]
        )
    )
)]
pub struct RawBufferAtomicCmpswapOp<'a> {
    #[slot(value)]
    pub src: ValueId,
    #[slot(value)]
    pub cmp: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(sgpr_offset_ty, name = "sgprOffset")]
    pub sgpr_offset: Vec<ValueId>,
    #[attr(name = "boundsCheck", default = "true")]
    pub bounds_check: Option<Attribute<'a>>,
    #[attr(name = "indexOffset", int = "i32")]
    pub index_offset: Option<Attribute<'a>>,
    pub memref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub indices_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sgpr_offset_ty: Type<'a>,
    pub value: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for RawBufferAtomicCmpswapOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 2, 3) {
                return Err(alloc::format!("expected {rank} buffer indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept raw_buffer_atomic_cmpswap_upstream {
            input: r#"func.func @amdgpu_raw_buffer_atomic_cmpswap_v2f16(%src : vector<2xf16>, %cmp : vector<2xf16>, %buf : memref<64xf16>, %idx: i32) -> vector<2xf16> {
  %dst = amdgpu.raw_buffer_atomic_cmpswap {boundsCheck = true} %src, %cmp -> %buf[%idx] : vector<2xf16> -> memref<64xf16>, i32
  func.return %dst : vector<2xf16>
}
"#,
            custom: r#"module {
  func.func @amdgpu_raw_buffer_atomic_cmpswap_v2f16(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: memref<64xf16>, %arg3: i32) -> vector<2xf16> {
    %0 = amdgpu.raw_buffer_atomic_cmpswap %arg0, %arg1 -> %arg2[%arg3] : vector<2xf16> -> memref<64xf16>, i32
    return %0 : vector<2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, memref<64xf16>, i32) -> vector<2xf16>, sym_name = "amdgpu_raw_buffer_atomic_cmpswap_v2f16"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: memref<64xf16>, %arg3: i32):
    %0 = "amdgpu.raw_buffer_atomic_cmpswap"(%arg0, %arg1, %arg2, %arg3) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (vector<2xf16>, vector<2xf16>, memref<64xf16>, i32) -> vector<2xf16>
    "func.return"(%0) : (vector<2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_atomic_cmpswap_cover_0 {
            input: r#"func.func @raw_buffer_atomic_cmpswap_f32(%src : f32, %cmp : f32, %dst : memref<128x64x32x16xf32>, %offset : i32, %idx0 : i32, %idx1 : i32, %idx2 : i32, %idx3 : i32) {
  amdgpu.raw_buffer_atomic_cmpswap {boundsCheck = true, indexOffset = 1 : i32} %src, %cmp -> %dst[%idx0, %idx1, %idx2, %idx3] sgprOffset %offset : f32 -> memref<128x64x32x16xf32>, i32, i32, i32, i32
  func.return
}
"#,
            custom: r#"module {
  func.func @raw_buffer_atomic_cmpswap_f32(%arg0: f32, %arg1: f32, %arg2: memref<128x64x32x16xf32>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32) {
    %0 = amdgpu.raw_buffer_atomic_cmpswap {indexOffset = 1 : i32} %arg0, %arg1 -> %arg2[%arg4, %arg5, %arg6, %arg7] sgprOffset %arg3 : f32 -> memref<128x64x32x16xf32>, i32, i32, i32, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, memref<128x64x32x16xf32>, i32, i32, i32, i32, i32) -> (), sym_name = "raw_buffer_atomic_cmpswap_f32"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: memref<128x64x32x16xf32>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32):
    %0 = "amdgpu.raw_buffer_atomic_cmpswap"(%arg0, %arg1, %arg2, %arg4, %arg5, %arg6, %arg7, %arg3) <{boundsCheck = true, indexOffset = 1 : i32, operandSegmentSizes = array<i32: 1, 1, 1, 4, 1>}> : (f32, f32, memref<128x64x32x16xf32>, i32, i32, i32, i32, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify raw_buffer_atomic_cmpswap_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, memref<64xf16>, i32) -> vector<2xf16>, sym_name = "amdgpu_raw_buffer_atomic_cmpswap_v2f16"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: memref<64xf16>, %arg3: i32):
    %0 = "amdgpu.raw_buffer_atomic_cmpswap"(%arg0, %arg1, %arg2) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>}> : (vector<2xf16>, vector<2xf16>, memref<64xf16>) -> vector<2xf16>
    "func.return"(%0) : (vector<2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.raw_buffer_atomic_cmpswap' op expected 1 buffer indices, got 0"#,
        }
    }
}
