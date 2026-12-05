#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_atomic_umin`: Raw Buffer Unsigned Integer Atomic Min
///
/// The `amdgpu.raw_buffer_atomic_umin` op is a wrapper around the
/// buffer-based atomic signed integer min available on AMD GPUs.
///
/// The index into the buffer is computed as for `memref.store` with the addition
/// of `indexOffset` (which is used to aid in emitting vectorized code) and,
/// if present `sgprOffset` (which is added after bounds checks and includes
/// any non-zero offset on the memref type).
///
/// All indexing components are given in terms of the memref's element size, not
/// the byte lengths required by the intrinsic.
///
/// The op returns the value observed before the atomic update. Out of bounds
/// atomic operations are ignored in hardware.
///
/// See `amdgpu.raw_buffer_load` for a description of how the underlying
/// instruction is constructed.
#[mlir::op(
    "amdgpu.raw_buffer_atomic_umin",
    verifier,
    format = "attr-dict $value `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) `,` type($indices)",
    results(old_value),
    traits(AttrSizedOperandSegments),
    effects(
        read(operand = 1),
        write(operand = 1)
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
    kinds(results = [K::Integer]),
    types(
        "value" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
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
        "oldValue" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    ),
    matches("all of {oldValue, value} have same type" = Same(
        What::Type,
        &[
            "oldValue",
            "value"
        ]
    ))
)]
pub struct RawBufferAtomicUminOp<'a> {
    #[slot(old_value)]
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
    pub memref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub indices_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sgpr_offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub old_value: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for RawBufferAtomicUminOp<'a> {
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
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept raw_buffer_atomic_umin_upstream {
            input: r#"func.func @gpu_gcn_raw_buffer_atomic_umin_i32(%value: i32, %buf: memref<64xi32>, %idx: i32) -> i32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %old = amdgpu.raw_buffer_atomic_umin {boundsCheck = true} %value -> %buf[%idx] : i32 -> memref<64xi32>, i32
  func.return %old : i32
}
"#,
            custom: r#"module {
  func.func @gpu_gcn_raw_buffer_atomic_umin_i32(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32) -> i32 {
    %0 = amdgpu.raw_buffer_atomic_umin %arg0 -> %arg1[%arg2] : i32 -> memref<64xi32>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_umin_i32"}> ({
  ^bb0(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32):
    %0 = "amdgpu.raw_buffer_atomic_umin"(%arg0, %arg1, %arg2) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (i32, memref<64xi32>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_atomic_umin_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_umin_i32"}> ({
  ^bb0(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32):
    %0 = "amdgpu.raw_buffer_atomic_umin"(%arg0, %arg1, %arg2) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>, indexOffset = 0 : i32}> : (i32, memref<64xi32>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @gpu_gcn_raw_buffer_atomic_umin_i32(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32) -> i32 {
    %0 = amdgpu.raw_buffer_atomic_umin {indexOffset = 0 : i32} %arg0 -> %arg1[%arg2] : i32 -> memref<64xi32>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_umin_i32"}> ({
  ^bb0(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32):
    %0 = "amdgpu.raw_buffer_atomic_umin"(%arg0, %arg1, %arg2) <{boundsCheck = true, indexOffset = 0 : i32, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (i32, memref<64xi32>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_atomic_umin_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_umin_i32"}> ({
  ^bb0(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32):
    %0 = "amdgpu.raw_buffer_atomic_umin"(%arg0, %arg1, %arg2, %arg0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (i32, memref<64xi32>, i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @gpu_gcn_raw_buffer_atomic_umin_i32(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32) -> i32 {
    %0 = amdgpu.raw_buffer_atomic_umin %arg0 -> %arg1[%arg2] sgprOffset %arg0 : i32 -> memref<64xi32>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_umin_i32"}> ({
  ^bb0(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32):
    %0 = "amdgpu.raw_buffer_atomic_umin"(%arg0, %arg1, %arg2, %arg0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (i32, memref<64xi32>, i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify raw_buffer_atomic_umin_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_umin_i32"}> ({
  ^bb0(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32):
    %0 = "amdgpu.raw_buffer_atomic_umin"(%arg0, %arg1) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (i32, memref<64xi32>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.raw_buffer_atomic_umin' op expected 1 buffer indices, got 0"#,
        }
    }
}
