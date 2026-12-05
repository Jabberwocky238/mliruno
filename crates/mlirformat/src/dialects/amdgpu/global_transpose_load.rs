#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.global_transpose_load`: MLIR wrapper for global memory transpose load instructions
///
/// The `amdgpu.global_transpose_load` op is a wrapper around the
/// `global_load_tr` family of instructions introduced in gfx1200.
///
/// Each thread reads a column of a matrix stored in global memory and receives
/// the corresponding row of the transposed matrix in its result register.
/// The subgroup collectively performs a transpose of the tile.
///
/// This op is a direct wrapper around the ROCDL `global.load.tr` family
/// intrinsics. Refer to the ISA manual for exact semantics.
///
/// Format example:
/// ```mlir
/// %0 = amdgpu.global_transpose_load %src[%i, %j]
///        : memref<128x256xf16, #gpu.address_space<global>> -> vector<8xf16>
/// ```
///
/// Operands:
/// * `$src`: Global address space memref to read from.
/// * `$srcIndices`: indices into `$src` for this thread. Indices must be
///   non-negative and in-bounds for the corresponding dimension of `$src`,
///   matching the constraints of `memref.load`.
/// * `$result`: register this transpose load instruction writes to.
///
/// Valid (element bits, num elements) pairs:
/// * (4, 16)  -> global_load_tr4_b64  (gfx1250+)
/// * (6, 16)  -> global_load_tr6_b96  (gfx1250+)
/// * (8, 8)   -> global_load_tr_b64   (gfx1200+)
/// * (16, 8)  -> global_load_tr_b128  (gfx1200+)
///
/// Note: 8-bit and 16-bit element lowering requires gfx1200+.
///       4-bit and 6-bit element lowering requires gfx1250+.
#[mlir::op(
    "amdgpu.global_transpose_load",
    verifier,
    format = "$src `[` $srcIndices `]` attr-dict `:` type($src) `->` type($result)",
    results(result),
    effects(read(operand = 0)),
    types(
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "srcIndices" = Tp::Index,
        "result" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F8E5M2FNUZ),
                    Tp::Float(FloatKind::F8E4M3FNUZ),
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ]),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F4E2M1FN),
                    Tp::Int(
                        Some(6),
                        Some(Sign::Signless)
                    ),
                    Tp::Float(FloatKind::F6E2M3FN),
                    Tp::Float(FloatKind::F6E3M2FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ])
    )
)]
pub struct GlobalTransposeLoadOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GlobalTransposeLoadOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("expected {rank} source indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_transpose_load_accept_0 {
            input: r#"#gpu_global_addrspace = #gpu.address_space<global>

func.func @test_global_transpose_load_expand_shape(%src: memref<8192xf16, #gpu_global_addrspace>, %i: index, %j: index) -> vector<8xf16> {

  %expand_src = memref.expand_shape %src [[0, 1]] output_shape [64, 128]
    : memref<8192xf16, #gpu_global_addrspace>
    into memref<64x128xf16, #gpu_global_addrspace>
  %result = amdgpu.global_transpose_load %expand_src[%i, %j]
    : memref<64x128xf16, #gpu_global_addrspace> -> vector<8xf16>
  return %result : vector<8xf16>
}
"#,
            custom: r#"module {
  func.func @test_global_transpose_load_expand_shape(%arg0: memref<8192xf16, #gpu.address_space<global>>, %arg1: index, %arg2: index) -> vector<8xf16> {
    %expand_shape = memref.expand_shape %arg0 [[0, 1]] output_shape [64, 128] : memref<8192xf16, #gpu.address_space<global>> into memref<64x128xf16, #gpu.address_space<global>>
    %0 = amdgpu.global_transpose_load %expand_shape[%arg1, %arg2] : memref<64x128xf16, #gpu.address_space<global>> -> vector<8xf16>
    return %0 : vector<8xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8192xf16, #gpu.address_space<global>>, index, index) -> vector<8xf16>, sym_name = "test_global_transpose_load_expand_shape"}> ({
  ^bb0(%arg0: memref<8192xf16, #gpu.address_space<global>>, %arg1: index, %arg2: index):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1]], static_output_shape = array<i64: 64, 128>}> : (memref<8192xf16, #gpu.address_space<global>>) -> memref<64x128xf16, #gpu.address_space<global>>
    %1 = "amdgpu.global_transpose_load"(%0, %arg1, %arg2) : (memref<64x128xf16, #gpu.address_space<global>>, index, index) -> vector<8xf16>
    "func.return"(%1) : (vector<8xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify global_transpose_load_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8192xf16, #gpu.address_space<global>>, index, index) -> vector<8xf16>, sym_name = "test_global_transpose_load_expand_shape"}> ({
  ^bb0(%arg0: memref<8192xf16, #gpu.address_space<global>>, %arg1: index, %arg2: index):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1]], static_output_shape = array<i64: 64, 128>}> : (memref<8192xf16, #gpu.address_space<global>>) -> memref<64x128xf16, #gpu.address_space<global>>
    %1 = "amdgpu.global_transpose_load"(%0) : (memref<64x128xf16, #gpu.address_space<global>>) -> vector<8xf16>
    "func.return"(%1) : (vector<8xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.global_transpose_load' op expected 2 source indices, got 0"#,
        }
    }
}
