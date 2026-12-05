#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.transpose_load`: MLIR wrapper for CDNA transpose Load instructions
///
/// The `amdgpu.transpose_load` op is a wrapper around the `ds_read_tr` instructions
/// on gfx9 and the `ds_load_tr` family of instructions on gfx1250.
///
/// The transpose load op represents a subgroup load from LDS memory,
/// where the subgroup of threads collectively reads a matrix from the source
/// memref, with each thread reading a vector of the matrix, and gets a transposed matrix
/// in as the result. That is, each thread reads a vector of the col-major matrix at different
/// indices, and the thread's read result is a vector of the corresponding row of the transposed
/// matrix.
///
/// This op is a direct wrapper around the ROCDL `ds_read_tr` family intrinsics on
/// gfx950 and the `ds_load_tr` family of instructions on gfx1250. Please refer
/// to the respective ISA documentation for more details about its exact semantics.
///
/// Format example:
/// ```text
/// %0 = amdgpu.transpose_load %src[%srcIndices] : memref<128x256xf16> -> vector<4xf16>
/// ```
/// Operands:
/// * `$src`: LDS memref to read from.
/// * `$srcIndices`: indices into `$src` to read from for this thread. Indices
///   must be non-negative and in-bounds for the corresponding dimension of
///   `$src`, matching the constraints of `memref.load`.
/// * `$result`: target register this transpose load instruction will write to.
///
/// Note: Lowering is only supported on gfx950 and gfx1250, with different
/// permitted load types.
#[mlir::op(
    "amdgpu.transpose_load",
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
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct TransposeLoadOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for TransposeLoadOp<'a> {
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
        accept transpose_load_accept_0 {
            input: r#"func.func @transpose_load_to_rocdl_8xi8(%idx1 : index, %idx2 : index, %wgmem : memref<128x128xi8, 3>) -> vector<8xi8> {
  %0 = amdgpu.transpose_load %wgmem[%idx1, %idx2] : memref<128x128xi8, 3> -> vector<8xi8>
  return %0 : vector<8xi8>
}
"#,
            custom: r#"module {
  func.func @transpose_load_to_rocdl_8xi8(%arg0: index, %arg1: index, %arg2: memref<128x128xi8, 3>) -> vector<8xi8> {
    %0 = amdgpu.transpose_load %arg2[%arg0, %arg1] : memref<128x128xi8, 3> -> vector<8xi8>
    return %0 : vector<8xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, memref<128x128xi8, 3>) -> vector<8xi8>, sym_name = "transpose_load_to_rocdl_8xi8"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: memref<128x128xi8, 3>):
    %0 = "amdgpu.transpose_load"(%arg2, %arg0, %arg1) : (memref<128x128xi8, 3>, index, index) -> vector<8xi8>
    "func.return"(%0) : (vector<8xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_load_accept_1 {
            input: r#"func.func @transpose_load_to_rocdl_16xi4(%idx1 : index, %idx2 : index, %wgmem : memref<128x32xi8, 3>) -> vector<16xi4> {
  %0 = amdgpu.transpose_load %wgmem[%idx1, %idx2] : memref<128x32xi8, 3> -> vector<16xi4>
  return %0 : vector<16xi4>
}
"#,
            custom: r#"module {
  func.func @transpose_load_to_rocdl_16xi4(%arg0: index, %arg1: index, %arg2: memref<128x32xi8, 3>) -> vector<16xi4> {
    %0 = amdgpu.transpose_load %arg2[%arg0, %arg1] : memref<128x32xi8, 3> -> vector<16xi4>
    return %0 : vector<16xi4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, memref<128x32xi8, 3>) -> vector<16xi4>, sym_name = "transpose_load_to_rocdl_16xi4"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: memref<128x32xi8, 3>):
    %0 = "amdgpu.transpose_load"(%arg2, %arg0, %arg1) : (memref<128x32xi8, 3>, index, index) -> vector<16xi4>
    "func.return"(%0) : (vector<16xi4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_load_accept_2 {
            input: r#"func.func @transpose_load_to_rocdl_16xi6(%idx1 : index, %idx2 : index, %wgmem : memref<128x32xi8, 3>) -> vector<16xi6> {
  %0 = amdgpu.transpose_load %wgmem[%idx1, %idx2] : memref<128x32xi8, 3> -> vector<16xi6>
  return %0 : vector<16xi6>
}
"#,
            custom: r#"module {
  func.func @transpose_load_to_rocdl_16xi6(%arg0: index, %arg1: index, %arg2: memref<128x32xi8, 3>) -> vector<16xi6> {
    %0 = amdgpu.transpose_load %arg2[%arg0, %arg1] : memref<128x32xi8, 3> -> vector<16xi6>
    return %0 : vector<16xi6>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, memref<128x32xi8, 3>) -> vector<16xi6>, sym_name = "transpose_load_to_rocdl_16xi6"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: memref<128x32xi8, 3>):
    %0 = "amdgpu.transpose_load"(%arg2, %arg0, %arg1) : (memref<128x32xi8, 3>, index, index) -> vector<16xi6>
    "func.return"(%0) : (vector<16xi6>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify transpose_load_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, memref<128x128xi8, 3>) -> vector<8xi8>, sym_name = "transpose_load_to_rocdl_8xi8"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: memref<128x128xi8, 3>):
    %0 = "amdgpu.transpose_load"(%arg2) : (memref<128x128xi8, 3>) -> vector<8xi8>
    "func.return"(%0) : (vector<8xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.transpose_load' op expected 2 source indices, got 0"#,
        }
    }
}
