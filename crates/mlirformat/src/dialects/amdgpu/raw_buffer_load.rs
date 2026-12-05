#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.raw_buffer_load`: Raw Buffer load, exposing GCN features
///
/// The `amdgpu.raw_buffer_load` op is a wrapper around the buffer load intrinsics
/// available on AMD GPUs, including extensions in newer GPUs.
///
/// The index into the buffer is computed as for `memref.load` with the additon
/// of `indexOffset` and `sgprOffset` (which **may or may not** be considered
/// in bounds checks and includes any offset present on the memref type if it's
/// non-zero).
///
/// All indices and offsets are in units of the memref's data type and are
/// converted to bytes during lowering.
///
/// When a load is out of bounds, the instruction returns zero.
/// Partially-out of bounds have chipset-dependent behavior: whether reading
/// 2 elements starting at index 7 of a `memref<8xf32>` returns the last element
/// in the first vector component depends on the architecture.
///
/// The memref struct is converted into a buffer resource (a V#) and the arguments
/// are translated to intrinsic arguments as follows:
/// - The base address of the buffer is the base address of the memref
/// - The stride is 0 to enable raw mode
/// - The number of records is the size of the memref, in bytes
///   In the case of dynamically-shaped memrefs, this is computed at runtime
///   as max_d (size(d) * stride(d)) * sizeof(elementType(memref))
/// - The offset enable bit is 1, the index enable bit is 0.
/// - The thread ID addition bit is off
/// - If `boundsCheck` is false and the target chipset is RDNA, OOB_SELECT is set
///   to 2 to disable bounds checks, otherwise it is 3
/// - The cache coherency bits are off
#[mlir::op(
    "amdgpu.raw_buffer_load",
    verifier,
    format = "attr-dict $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($memref) (`,` type($indices)^)? `->` type($value)",
    results(value),
    traits(AttrSizedOperandSegments),
    effects(read(operand = 0)),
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
    matches("all of {value, memref} have same element type" = Same(
        What::Elem,
        &[
            "value",
            "memref"
        ]
    ))
)]
pub struct RawBufferLoadOp<'a> {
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

impl<'a> crate::VerifyOp<'a> for RawBufferLoadOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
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
        accept raw_buffer_load_accept_0 {
            input: r#"func.func @unranked(%arg0: memref<?xf32>) -> f32 {
  %c4_i32 = arith.constant 4 : i32
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %arg0[%c4_i32] : memref<?xf32>, i32 -> f32
  func.return %0 : f32
}
"#,
            custom: r#"module {
  func.func @unranked(%arg0: memref<?xf32>) -> f32 {
    %c4_i32 = arith.constant 4 : i32
    %0 = amdgpu.raw_buffer_load %arg0[%c4_i32] : memref<?xf32>, i32 -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> f32, sym_name = "unranked"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "amdgpu.raw_buffer_load"(%arg0, %0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<?xf32>, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_load_accept_1 {
            input: r#"func.func @no_oob_check(%arg0: memref<4xf32>) -> f32 {
  %c4_i32 = arith.constant 4 : i32
  %0 = amdgpu.raw_buffer_load {boundsCheck = false} %arg0[%c4_i32] : memref<4xf32>, i32 -> f32
  func.return %0 : f32
}
"#,
            custom: r#"module {
  func.func @no_oob_check(%arg0: memref<4xf32>) -> f32 {
    %c4_i32 = arith.constant 4 : i32
    %0 = amdgpu.raw_buffer_load {boundsCheck = false} %arg0[%c4_i32] : memref<4xf32>, i32 -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>) -> f32, sym_name = "no_oob_check"}> ({
  ^bb0(%arg0: memref<4xf32>):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "amdgpu.raw_buffer_load"(%arg0, %0) <{boundsCheck = false, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<4xf32>, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_load_accept_2 {
            input: r#"func.func @known_oob_load(%arg0: memref<4xf32>) -> f32 {
  %c4_i32 = arith.constant 4 : i32
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %arg0[%c4_i32] : memref<4xf32>, i32 -> f32
  func.return %0 : f32
}
"#,
            custom: r#"module {
  func.func @known_oob_load(%arg0: memref<4xf32>) -> f32 {
    %c4_i32 = arith.constant 4 : i32
    %0 = amdgpu.raw_buffer_load %arg0[%c4_i32] : memref<4xf32>, i32 -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>) -> f32, sym_name = "known_oob_load"}> ({
  ^bb0(%arg0: memref<4xf32>):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "amdgpu.raw_buffer_load"(%arg0, %0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<4xf32>, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_load_cover_0 {
            input: r#"func.func @raw_buffer_load_scalar(%src : memref<f32>) -> f32 {
  %0 = amdgpu.raw_buffer_load {indexOffset = 1 : i32} %src[] : memref<f32> -> f32
  func.return %0 : f32
}
"#,
            custom: r#"module {
  func.func @raw_buffer_load_scalar(%arg0: memref<f32>) -> f32 {
    %0 = amdgpu.raw_buffer_load {indexOffset = 1 : i32} %arg0[] : memref<f32> -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> f32, sym_name = "raw_buffer_load_scalar"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "amdgpu.raw_buffer_load"(%arg0) <{boundsCheck = true, indexOffset = 1 : i32, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_buffer_load_cover_1 {
            input: r#"func.func @unknown_load(%arg0: memref<4xf32>, %arg1: i32) -> f32 {
  %c4_i32 = arith.constant 4 : i32
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %arg0[%arg1] sgprOffset %c4_i32 : memref<4xf32>, i32 -> f32
  func.return %0 : f32
}
"#,
            custom: r#"module {
  func.func @unknown_load(%arg0: memref<4xf32>, %arg1: i32) -> f32 {
    %c4_i32 = arith.constant 4 : i32
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] sgprOffset %c4_i32 : memref<4xf32>, i32 -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xf32>, i32) -> f32, sym_name = "unknown_load"}> ({
  ^bb0(%arg0: memref<4xf32>, %arg1: i32):
    %0 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %1 = "amdgpu.raw_buffer_load"(%arg0, %arg1, %0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<4xf32>, i32, i32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
