#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_store`: Raw Buffer Store, exposing GCN features
///
/// The `amdgpu.raw_buffer_store` op is a wrapper around the buffer store
/// intrinsics available on AMD GPUs, including extensions in newer GPUs.
///
/// The store index is computed as in `memref.store` with the addition of
/// `indexOffset` (which is included for uniformity with atomics and may be useful
/// when writing vectorized code) and `sgprOffset` (which is added after bounds
/// checks and implicitly includes the offset of the memref type if non-zero).
/// All index components are in terms of the elements of the memref, not bytes,
/// and are scaled up appropriately.
///
/// Out of bounds stores are ignored in hardware.
/// Wthether a vector write that includes some in-bounds and soeme out-of-bounds
/// components is partically completed is chipset-dependent.
///
/// See `amdgpu.raw_buffer_load` for a description of how the underlying
/// instruction is constructed.
#[mlir::op(
    "amdgpu.raw_buffer_store",
    verifier,
    format = "attr-dict $value `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) (`,` type($indices)^)?",
    traits(AttrSizedOperandSegments),
    effects(write(operand = 1)),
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
        "value" = Tp::Not(&Tp::Token),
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
        )
    ),
    matches("all of {value, memref} have same element type" = Same(
        What::Elem,
        &[
            "value",
            "memref"
        ]
    ))
)]
pub struct RawBufferStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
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
    pub value_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub indices_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sgpr_offset_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for RawBufferStoreOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 1, 2) {
                return Err(alloc::format!("expected {rank} buffer indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept raw_buffer_store_accept_0 {
            input: r#"func.func @dead_store(%arg0: memref<4xf32>, %arg1: f32) {
  %c4_i32 = arith.constant 4 : i32
  amdgpu.raw_buffer_store {boundsCheck = true} %arg1 -> %arg0[%c4_i32] : f32 -> memref<4xf32>, i32
  func.return
}
"#,
            custom: r#"module {
  func.func @dead_store(%arg0: memref<4xf32>, %arg1: f32) {
    %c4_i32 = arith.constant 4 : i32
    amdgpu.raw_buffer_store %arg1 -> %arg0[%c4_i32] : f32 -> memref<4xf32>, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>, f32) -> (), sym_name = "dead_store"}> ({
  ^bb0(%arg0: memref<4xf32>, %arg1: f32):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    "amdgpu.raw_buffer_store"(%arg1, %arg0, %0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (f32, memref<4xf32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_store_cover_0 {
            input: r#"func.func @raw_buffer_store_scalar(%value : f32, %dst : memref<f32>) {
  amdgpu.raw_buffer_store {indexOffset = 1 : i32} %value -> %dst[] : f32 -> memref<f32>
  func.return
}
"#,
            custom: r#"module {
  func.func @raw_buffer_store_scalar(%arg0: f32, %arg1: memref<f32>) {
    amdgpu.raw_buffer_store {indexOffset = 1 : i32} %arg0 -> %arg1[] : f32 -> memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<f32>) -> (), sym_name = "raw_buffer_store_scalar"}> ({
  ^bb0(%arg0: f32, %arg1: memref<f32>):
    "amdgpu.raw_buffer_store"(%arg0, %arg1) <{boundsCheck = true, indexOffset = 1 : i32, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (f32, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_store_cover_1 {
            input: r#"func.func @raw_buffer_store_f32_to_rank_1(%value : f32, %dst : memref<128xf32>, %offset : i32, %idx0 : i32) {
  amdgpu.raw_buffer_store {boundsCheck = true, indexOffset = 1 : i32} %value -> %dst[%idx0] sgprOffset %offset : f32 -> memref<128xf32>, i32
  func.return
}
"#,
            custom: r#"module {
  func.func @raw_buffer_store_f32_to_rank_1(%arg0: f32, %arg1: memref<128xf32>, %arg2: i32, %arg3: i32) {
    amdgpu.raw_buffer_store {indexOffset = 1 : i32} %arg0 -> %arg1[%arg3] sgprOffset %arg2 : f32 -> memref<128xf32>, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<128xf32>, i32, i32) -> (), sym_name = "raw_buffer_store_f32_to_rank_1"}> ({
  ^bb0(%arg0: f32, %arg1: memref<128xf32>, %arg2: i32, %arg3: i32):
    "amdgpu.raw_buffer_store"(%arg0, %arg1, %arg3, %arg2) <{boundsCheck = true, indexOffset = 1 : i32, operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (f32, memref<128xf32>, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
