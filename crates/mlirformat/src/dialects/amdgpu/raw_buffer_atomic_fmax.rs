#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_atomic_fmax`: Raw Buffer Floating-point Atomic Max (non-GFX9)
///
/// The `amdgpu.raw_buffer_atomic_fmax` op is a wrapper around the
/// buffer-based atomic floating point max available on AMD GPUs (except GFX9).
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
    "amdgpu.raw_buffer_atomic_fmax",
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
    types(
        "value" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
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
        "oldValue" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ])
    ),
    matches(
        "all of {value, memref} have same element type" = Same(
            What::Elem,
            &[
                "value",
                "memref"
            ]
        ),
        "all of {oldValue, value} have same type" = Same(
            What::Type,
            &[
                "oldValue",
                "value"
            ]
        )
    )
)]
pub struct RawBufferAtomicFmaxOp<'a> {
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
    pub old_value: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for RawBufferAtomicFmaxOp<'a> {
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
        accept raw_buffer_atomic_fmax_accept_0 {
            input: r#"func.func @atomic_fmax_f64(%val: f64, %buffer: memref<?xf64>, %idx: i32) {
  gpu.printf "Begin\n"
  %old = amdgpu.raw_buffer_atomic_fmax %val -> %buffer[%idx] : f64 -> memref<?xf64>, i32
  gpu.printf "End\n"
  func.return
}
"#,
            custom: r#"module {
  func.func @atomic_fmax_f64(%arg0: f64, %arg1: memref<?xf64>, %arg2: i32) {
    gpu.printf "Begin\0A"
    %0 = amdgpu.raw_buffer_atomic_fmax %arg0 -> %arg1[%arg2] : f64 -> memref<?xf64>, i32
    gpu.printf "End\0A"
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, memref<?xf64>, i32) -> (), sym_name = "atomic_fmax_f64"}> ({
  ^bb0(%arg0: f64, %arg1: memref<?xf64>, %arg2: i32):
    "gpu.printf"() <{format = "Begin\0A"}> : () -> ()
    %0 = "amdgpu.raw_buffer_atomic_fmax"(%arg0, %arg1, %arg2) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (f64, memref<?xf64>, i32) -> f64
    "gpu.printf"() <{format = "End\0A"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_atomic_fmax_accept_1 {
            input: r#"func.func @atomic_fmax(%val: f32, %buffer: memref<?xf32>, %idx: i32) -> f32 {
  gpu.printf "Begin\n"
  %old = amdgpu.raw_buffer_atomic_fmax {foo, indexOffset = 4 : i32} %val -> %buffer[%idx] : f32 -> memref<?xf32>, i32
  gpu.printf "End\n"
  func.return %old : f32
}
"#,
            custom: r#"module {
  func.func @atomic_fmax(%arg0: f32, %arg1: memref<?xf32>, %arg2: i32) -> f32 {
    gpu.printf "Begin\0A"
    %0 = amdgpu.raw_buffer_atomic_fmax {foo, indexOffset = 4 : i32} %arg0 -> %arg1[%arg2] : f32 -> memref<?xf32>, i32
    gpu.printf "End\0A"
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<?xf32>, i32) -> f32, sym_name = "atomic_fmax"}> ({
  ^bb0(%arg0: f32, %arg1: memref<?xf32>, %arg2: i32):
    "gpu.printf"() <{format = "Begin\0A"}> : () -> ()
    %0 = "amdgpu.raw_buffer_atomic_fmax"(%arg0, %arg1, %arg2) <{boundsCheck = true, indexOffset = 4 : i32, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> {foo} : (f32, memref<?xf32>, i32) -> f32
    "gpu.printf"() <{format = "End\0A"}> : () -> ()
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_atomic_fmax_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, memref<?xf64>, i32) -> (), sym_name = "atomic_fmax_f64"}> ({
  ^bb0(%arg0: f64, %arg1: memref<?xf64>, %arg2: i32):
    "gpu.printf"() <{format = "Begin\0A"}> : () -> ()
    %0 = "amdgpu.raw_buffer_atomic_fmax"(%arg0, %arg1, %arg2, %arg2) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (f64, memref<?xf64>, i32, i32) -> f64
    "gpu.printf"() <{format = "End\0A"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @atomic_fmax_f64(%arg0: f64, %arg1: memref<?xf64>, %arg2: i32) {
    gpu.printf "Begin\0A"
    %0 = amdgpu.raw_buffer_atomic_fmax %arg0 -> %arg1[%arg2] sgprOffset %arg2 : f64 -> memref<?xf64>, i32
    gpu.printf "End\0A"
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, memref<?xf64>, i32) -> (), sym_name = "atomic_fmax_f64"}> ({
  ^bb0(%arg0: f64, %arg1: memref<?xf64>, %arg2: i32):
    "gpu.printf"() <{format = "Begin\0A"}> : () -> ()
    %0 = "amdgpu.raw_buffer_atomic_fmax"(%arg0, %arg1, %arg2, %arg2) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (f64, memref<?xf64>, i32, i32) -> f64
    "gpu.printf"() <{format = "End\0A"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify raw_buffer_atomic_fmax_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, memref<?xf64>, i32) -> (), sym_name = "atomic_fmax_f64"}> ({
  ^bb0(%arg0: f64, %arg1: memref<?xf64>, %arg2: i32):
    "gpu.printf"() <{format = "Begin\0A"}> : () -> ()
    %0 = "amdgpu.raw_buffer_atomic_fmax"(%arg0, %arg1) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (f64, memref<?xf64>) -> f64
    "gpu.printf"() <{format = "End\0A"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.raw_buffer_atomic_fmax' op expected 1 buffer indices, got 0"#,
        }
    }
}
