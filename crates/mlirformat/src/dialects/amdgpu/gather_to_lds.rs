#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.gather_to_lds`: MLIR wrapper for CDNA Gather to LDS instructions
///
/// The `amdgpu.gather_to_lds` op is a wrapper around the `global_load_lds` instructions.
///
/// Operands:
/// * `$src`: global memory (including fat buffer) memref to read from.
/// * `$srcIndices`: indices into `$src` to read from for this thread.
///   These indices must be non-negative and in-bounds when `$src` is not a
///   fat raw buffer. Fat raw buffer sources permit out-of-bounds indices with
///   raw buffer semantics.
/// * `$dst`: LDS memory memref to write to.
/// * `$dstIndices`: base indices into `$dst` to write to for the subgroup of this thread.
///   These indices must be non-negative and in-bounds.
///   The elements gathered by the subgroup will be written contiguously in order of lane ID
///   starting at `$dst[$dstIndices]`. Byte-sized (ex. i8) or short-sized (ex. i16)
///   types will be zero-padded/extended to 32 bits before being written. 96-bit types
///   (ex. vector<3xf32>) will be zero-padded to 128 bits before being written. Only the
///   offsets held by lane 0 are used.
/// * `$transferType`: type of the data to be transferred by each thread. This is used to determine
///   the size of the data to be transferred and the number of threads in the subgroup.
///   The transfer type must be a scalar type or a vector type with a single element type.
/// * If `$async` is set, the compiler will not attempt to infer the
///   memory waits needed to ensure that the DMA operation has succeeded
///   before a load that might access the stored-to LDS is performed.
///   Instead, the `rocdl.asyncmark` and `rocdl.wait.asyncmark N`
///   operations must be used to explicitly indicate the desired completion
///   behavior. This enables more precise calculation of these waits at the
///   cost of requiring user management of asynchrony.
///
/// The `$dst`, along with its indices, points to the memory location the subgroup of this thread
/// will write to.
///
/// Note: only supported on gfx9 and gfx10.
#[mlir::op(
    "amdgpu.gather_to_lds",
    verifier,
    format = "(`async` $async^)? $src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` attr-dict `:` $transferType `,` type($src) `,` type($dst)",
    traits(AttrSizedOperandSegments),
    effects(
        read(operand = 0),
        write(operand = 2)
    ),
    ods(
        "transferType" = C::Type(None),
        "async" = C::Unit
    ),
    types(
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "srcIndices" = Tp::Index,
        "dst" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dstIndices" = Tp::Index
    )
)]
pub struct GatherToLDSOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(dst_indices_ty, name = "dstIndices")]
    pub dst_indices: Vec<ValueId>,
    #[attr(name = "transferType")]
    pub transfer_type: Attribute<'a>,
    #[attr(name = "async")]
    pub async_: bool,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    pub dst_ty: Type<'a>,
    #[dtype(is = index)]
    pub dst_indices_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GatherToLDSOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("expected {rank} source indices, got {n}"));
            }
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 2, 3) {
                return Err(alloc::format!("expected {rank} destination indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gather_to_lds_accept_0 {
            input: r#"func.func @fold_gather_to_lds_of_cast(%global: memref<128x72xf32, 1>, %lds: memref<64x64xf32, 3>) {
  %c0 = arith.constant 0 : index
  %0 = memref.cast %global : memref<128x72xf32, 1> to memref<?x?xf32, 1>
  amdgpu.gather_to_lds %0[%c0, %c0], %lds[%c0, %c0]
    : f32, memref<?x?xf32, 1>, memref<64x64xf32, 3>
  func.return
}
"#,
            custom: r#"module {
  func.func @fold_gather_to_lds_of_cast(%arg0: memref<128x72xf32, 1>, %arg1: memref<64x64xf32, 3>) {
    %c0 = arith.constant 0 : index
    %cast = memref.cast %arg0 : memref<128x72xf32, 1> to memref<?x?xf32, 1>
    amdgpu.gather_to_lds %cast[%c0, %c0], %arg1[%c0, %c0] : f32, memref<?x?xf32, 1>, memref<64x64xf32, 3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x72xf32, 1>, memref<64x64xf32, 3>) -> (), sym_name = "fold_gather_to_lds_of_cast"}> ({
  ^bb0(%arg0: memref<128x72xf32, 1>, %arg1: memref<64x64xf32, 3>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.cast"(%arg0) : (memref<128x72xf32, 1>) -> memref<?x?xf32, 1>
    "amdgpu.gather_to_lds"(%1, %0, %0, %arg1, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 1, 2>, transferType = f32}> : (memref<?x?xf32, 1>, index, index, memref<64x64xf32, 3>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_to_lds_accept_1 {
            input: r#"func.func @fold_gather_to_lds_of_cast_dest(%global: memref<128x72xf32, 1>, %lds: memref<64x64xf32, 3>) {
  %c0 = arith.constant 0 : index
  %0 = memref.cast %lds : memref<64x64xf32, 3> to memref<?x?xf32, 3>
  amdgpu.gather_to_lds %global[%c0, %c0], %0[%c0, %c0]
    : f32, memref<128x72xf32, 1>, memref<?x?xf32, 3>
  func.return
}
"#,
            custom: r#"module {
  func.func @fold_gather_to_lds_of_cast_dest(%arg0: memref<128x72xf32, 1>, %arg1: memref<64x64xf32, 3>) {
    %c0 = arith.constant 0 : index
    %cast = memref.cast %arg1 : memref<64x64xf32, 3> to memref<?x?xf32, 3>
    amdgpu.gather_to_lds %arg0[%c0, %c0], %cast[%c0, %c0] : f32, memref<128x72xf32, 1>, memref<?x?xf32, 3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x72xf32, 1>, memref<64x64xf32, 3>) -> (), sym_name = "fold_gather_to_lds_of_cast_dest"}> ({
  ^bb0(%arg0: memref<128x72xf32, 1>, %arg1: memref<64x64xf32, 3>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.cast"(%arg1) : (memref<64x64xf32, 3>) -> memref<?x?xf32, 3>
    "amdgpu.gather_to_lds"(%arg0, %0, %0, %1, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 1, 2>, transferType = f32}> : (memref<128x72xf32, 1>, index, index, memref<?x?xf32, 3>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_to_lds_accept_2 {
            input: r#"#gpu_lds_addrspace = #gpu.address_space<workgroup>

func.func @test_nop(%mem : memref<8192xf16, #amdgpu.address_space<fat_raw_buffer>>, %offset_i: index, %offset_j: index) {

  %alloc = memref.alloc() : memref<4096xf16, #gpu_lds_addrspace>
  amdgpu.gather_to_lds %mem[%offset_i], %alloc[%offset_j]
    : vector<8xf16>, memref<8192xf16, #amdgpu.address_space<fat_raw_buffer>>, memref<4096xf16, #gpu_lds_addrspace>
  func.return
}
"#,
            custom: r#"module {
  func.func @test_nop(%arg0: memref<8192xf16, #amdgpu.address_space<fat_raw_buffer>>, %arg1: index, %arg2: index) {
    %alloc = memref.alloc() : memref<4096xf16, #gpu.address_space<workgroup>>
    amdgpu.gather_to_lds %arg0[%arg1], %alloc[%arg2] : vector<8xf16>, memref<8192xf16, #amdgpu.address_space<fat_raw_buffer>>, memref<4096xf16, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8192xf16, #amdgpu.address_space<fat_raw_buffer>>, index, index) -> (), sym_name = "test_nop"}> ({
  ^bb0(%arg0: memref<8192xf16, #amdgpu.address_space<fat_raw_buffer>>, %arg1: index, %arg2: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4096xf16, #gpu.address_space<workgroup>>
    "amdgpu.gather_to_lds"(%arg0, %arg1, %0, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, transferType = vector<8xf16>}> : (memref<8192xf16, #amdgpu.address_space<fat_raw_buffer>>, index, memref<4096xf16, #gpu.address_space<workgroup>>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_to_lds_cover_0 {
            input: r#"func.func @global_load_to_rocdl_0d(%global : memref<f32>) {
  %alloc = memref.alloc() : memref<f32, #gpu.address_space<workgroup>>



  amdgpu.gather_to_lds %global[], %alloc[]
    : f32, memref<f32>, memref<f32, #gpu.address_space<workgroup>>
  func.return
}
"#,
            custom: r#"module {
  func.func @global_load_to_rocdl_0d(%arg0: memref<f32>) {
    %alloc = memref.alloc() : memref<f32, #gpu.address_space<workgroup>>
    amdgpu.gather_to_lds %arg0[], %alloc[] : f32, memref<f32>, memref<f32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "global_load_to_rocdl_0d"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32, #gpu.address_space<workgroup>>
    "amdgpu.gather_to_lds"(%arg0, %0) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, transferType = f32}> : (memref<f32>, memref<f32, #gpu.address_space<workgroup>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_to_lds_cover_1 {
            input: r#"func.func @gather_to_lds_0d(%mem1 : memref<f16>, %smem1 : memref<f16, #gpu.address_space<workgroup>>) {
  amdgpu.gather_to_lds async %mem1[], %smem1[] : vector<2xf16>, memref<f16>, memref<f16, #gpu.address_space<workgroup>>
  rocdl.asyncmark
  rocdl.wait.asyncmark 0
  func.return
}
"#,
            custom: r#"module {
  func.func @gather_to_lds_0d(%arg0: memref<f16>, %arg1: memref<f16, #gpu.address_space<workgroup>>) {
    amdgpu.gather_to_lds async %arg0[], %arg1[] : vector<2xf16>, memref<f16>, memref<f16, #gpu.address_space<workgroup>>
    rocdl.asyncmark
    rocdl.wait.asyncmark 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f16>, memref<f16, #gpu.address_space<workgroup>>) -> (), sym_name = "gather_to_lds_0d"}> ({
  ^bb0(%arg0: memref<f16>, %arg1: memref<f16, #gpu.address_space<workgroup>>):
    "amdgpu.gather_to_lds"(%arg0, %arg1) <{async, operandSegmentSizes = array<i32: 1, 0, 1, 0>, transferType = vector<2xf16>}> : (memref<f16>, memref<f16, #gpu.address_space<workgroup>>) -> ()
    "rocdl.asyncmark"() : () -> ()
    "rocdl.wait.asyncmark"() <{count = 0 : i16}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
