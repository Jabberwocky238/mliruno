#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_atomic_fadd`: Raw Buffer Floating-point Atomic Add (MI-* only)
///
/// The `amdgpu.raw_buffer_atomic_fadd` op is a wrapper around the
/// buffer-based atomic floating point addition available on the MI-* series
/// of AMD GPUs.
///
/// The index into the buffer is computed as for `memref.store` with the addition
/// of `indexOffset` (which is used to aid in emitting vectorized code) and,
/// if present `sgprOffset` (which is added after bounds checks and includes
/// any non-zero offset on the memref type).
///
/// All indexing components are given in terms of the memref's element size, not
/// the byte lengths required by the intrinsic.
///
/// The op returns the value observed before the atomic update.
///
/// See `amdgpu.raw_buffer_load` for a description of how the underlying
/// instruction is constructed.
#[mlir::op(
    "amdgpu.raw_buffer_atomic_fadd",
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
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
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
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
pub struct RawBufferAtomicFaddOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for RawBufferAtomicFaddOp<'a> {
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
        accept raw_buffer_atomic_fadd_accept_0 {
            input: r#"func.func @oob_atomic_add(%arg0: memref<4xf32>, %arg1: f32) -> f32 {
  %c4_i32 = arith.constant 4 : i32
  %0 = amdgpu.raw_buffer_atomic_fadd {boundsCheck = true} %arg1 -> %arg0[%c4_i32] : f32 -> memref<4xf32>, i32
  func.return %0 : f32
}
"#,
            custom: r#"module {
  func.func @oob_atomic_add(%arg0: memref<4xf32>, %arg1: f32) -> f32 {
    %c4_i32 = arith.constant 4 : i32
    %0 = amdgpu.raw_buffer_atomic_fadd %arg1 -> %arg0[%c4_i32] : f32 -> memref<4xf32>, i32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>, f32) -> f32, sym_name = "oob_atomic_add"}> ({
  ^bb0(%arg0: memref<4xf32>, %arg1: f32):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "amdgpu.raw_buffer_atomic_fadd"(%arg1, %arg0, %0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (f32, memref<4xf32>, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_atomic_fadd_accept_1 {
            input: r#"func.func @atomic_fadd(%val: f32, %buffer: memref<?xf32>, %idx: i32) {
  %old = amdgpu.raw_buffer_atomic_fadd %val -> %buffer[%idx] : f32 -> memref<?xf32>, i32
  func.return
}

func.func @atomic_fadd_v2f16(%val: vector<2xf16>, %buffer: memref<?xf16>, %idx: i32) {
  %old = amdgpu.raw_buffer_atomic_fadd %val -> %buffer[%idx] : vector<2xf16> -> memref<?xf16>, i32
  func.return
}

func.func @atomic_fadd_v2bf16(%val: vector<2xbf16>, %buffer: memref<?xbf16>, %idx: i32) {
  %old = amdgpu.raw_buffer_atomic_fadd %val -> %buffer[%idx] : vector<2xbf16> -> memref<?xbf16>, i32
  func.return
}
"#,
            custom: r#"module {
  func.func @atomic_fadd(%arg0: f32, %arg1: memref<?xf32>, %arg2: i32) {
    %0 = amdgpu.raw_buffer_atomic_fadd %arg0 -> %arg1[%arg2] : f32 -> memref<?xf32>, i32
    return
  }
  func.func @atomic_fadd_v2f16(%arg0: vector<2xf16>, %arg1: memref<?xf16>, %arg2: i32) {
    %0 = amdgpu.raw_buffer_atomic_fadd %arg0 -> %arg1[%arg2] : vector<2xf16> -> memref<?xf16>, i32
    return
  }
  func.func @atomic_fadd_v2bf16(%arg0: vector<2xbf16>, %arg1: memref<?xbf16>, %arg2: i32) {
    %0 = amdgpu.raw_buffer_atomic_fadd %arg0 -> %arg1[%arg2] : vector<2xbf16> -> memref<?xbf16>, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<?xf32>, i32) -> (), sym_name = "atomic_fadd"}> ({
  ^bb0(%arg6: f32, %arg7: memref<?xf32>, %arg8: i32):
    %2 = "amdgpu.raw_buffer_atomic_fadd"(%arg6, %arg7, %arg8) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (f32, memref<?xf32>, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, memref<?xf16>, i32) -> (), sym_name = "atomic_fadd_v2f16"}> ({
  ^bb0(%arg3: vector<2xf16>, %arg4: memref<?xf16>, %arg5: i32):
    %1 = "amdgpu.raw_buffer_atomic_fadd"(%arg3, %arg4, %arg5) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (vector<2xf16>, memref<?xf16>, i32) -> vector<2xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, memref<?xbf16>, i32) -> (), sym_name = "atomic_fadd_v2bf16"}> ({
  ^bb0(%arg0: vector<2xbf16>, %arg1: memref<?xbf16>, %arg2: i32):
    %0 = "amdgpu.raw_buffer_atomic_fadd"(%arg0, %arg1, %arg2) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (vector<2xbf16>, memref<?xbf16>, i32) -> vector<2xbf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_atomic_fadd_cover_0 {
            input: r#"func.func @raw_buffer_atomic_fadd_f32_to_rank_1(%value : f32, %dst : memref<128xf32>, %offset : i32, %idx0 : i32) {
  %old = amdgpu.raw_buffer_atomic_fadd {boundsCheck = true, indexOffset = 1 : i32} %value -> %dst[%idx0] sgprOffset %offset : f32 -> memref<128xf32>, i32
  func.return
}
"#,
            custom: r#"module {
  func.func @raw_buffer_atomic_fadd_f32_to_rank_1(%arg0: f32, %arg1: memref<128xf32>, %arg2: i32, %arg3: i32) {
    %0 = amdgpu.raw_buffer_atomic_fadd {indexOffset = 1 : i32} %arg0 -> %arg1[%arg3] sgprOffset %arg2 : f32 -> memref<128xf32>, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<128xf32>, i32, i32) -> (), sym_name = "raw_buffer_atomic_fadd_f32_to_rank_1"}> ({
  ^bb0(%arg0: f32, %arg1: memref<128xf32>, %arg2: i32, %arg3: i32):
    %0 = "amdgpu.raw_buffer_atomic_fadd"(%arg0, %arg1, %arg3, %arg2) <{boundsCheck = true, indexOffset = 1 : i32, operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (f32, memref<128xf32>, i32, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify raw_buffer_atomic_fadd_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>, f32) -> f32, sym_name = "oob_atomic_add"}> ({
  ^bb0(%arg0: memref<4xf32>, %arg1: f32):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "amdgpu.raw_buffer_atomic_fadd"(%arg1, %arg0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (f32, memref<4xf32>) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.raw_buffer_atomic_fadd' op expected 1 buffer indices, got 0"#,
        }
    }
}
