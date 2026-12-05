#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_async_barrier_arrive`: Asynchronously arrive at an in-LDS barrier.
///
/// Add a arrival to the LDS barrier at `base[indices]` to the sequence of pending
/// asynchronous memory operations.
///
/// The indices must be non-negative and in-bounds for the corresponding
/// dimensions of `base`.
///
/// This will add an "asynchronous memory operation" to the in-order list of pending
/// asynchronous loads from global memory to LDS. When the queue of such operations
/// issued before this operation is complete, the specified barrier will be arrived at,
/// decrementing the pending count by 1 **per lane that executes it** and rolling
/// over the phase if applicable.
///
/// This operation does not return the old barrier state.
///
/// Example:
/// ```mlir
/// amdgpu.ds_async_barrier_arrive %barrier[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
/// ```
///
/// This operation is only available on gfx1250+.
#[mlir::op(
    "amdgpu.ds_async_barrier_arrive",
    verifier,
    format = "$base `[` $indices `]` attr-dict `:` type($base)",
    effects(
        read(operand = 0),
        write(operand = 0)
    ),
    types(
        "base" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Dialect("amdgpu.ds_barrier_state"))
        ]),
        "indices" = Tp::Index
    )
)]
pub struct DsAsyncBarrierArriveOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for DsAsyncBarrierArriveOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("expected {rank} barrier indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ds_async_barrier_arrive_accept_0 {
            input: r#"#gpu_wg = #gpu.address_space<workgroup>

func.func @test_ds_barrier_ops_expand_shape(%barrier: memref<16x!amdgpu.ds_barrier_state, #gpu_wg>, %i: index, %j: index, %participants: i32, %count: i64) -> !amdgpu.ds_barrier_state {

  %expand_barrier = memref.expand_shape %barrier [[0, 1]] output_shape [4, 4]
    : memref<16x!amdgpu.ds_barrier_state, #gpu_wg>
    into memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>
  amdgpu.ds_barrier_init %expand_barrier[%i, %j], %participants
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>, i32
  %state = amdgpu.ds_barrier_poll_state %expand_barrier[%i, %j]
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg> -> !amdgpu.ds_barrier_state
  amdgpu.ds_async_barrier_arrive %expand_barrier[%i, %j]
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>
  %old_state = amdgpu.ds_barrier_arrive %expand_barrier[%i, %j], %count
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>, i64 -> !amdgpu.ds_barrier_state
  return %old_state : !amdgpu.ds_barrier_state
}
"#,
            custom: r#"module {
  func.func @test_ds_barrier_ops_expand_shape(%arg0: memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg1: index, %arg2: index, %arg3: i32, %arg4: i64) -> !amdgpu.ds_barrier_state {
    %expand_shape = memref.expand_shape %arg0 [[0, 1]] output_shape [4, 4] : memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> into memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    amdgpu.ds_barrier_init %expand_shape[%arg1, %arg2], %arg3 : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32
    %0 = amdgpu.ds_barrier_poll_state %expand_shape[%arg1, %arg2] : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> -> !amdgpu.ds_barrier_state
    amdgpu.ds_async_barrier_arrive %expand_shape[%arg1, %arg2] : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    %1 = amdgpu.ds_barrier_arrive %expand_shape[%arg1, %arg2], %arg4 : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64 -> !amdgpu.ds_barrier_state
    return %1 : !amdgpu.ds_barrier_state
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index, i32, i64) -> !amdgpu.ds_barrier_state, sym_name = "test_ds_barrier_ops_expand_shape"}> ({
  ^bb0(%arg0: memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg1: index, %arg2: index, %arg3: i32, %arg4: i64):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1]], static_output_shape = array<i64: 4, 4>}> : (memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    "amdgpu.ds_barrier_init"(%0, %arg1, %arg2, %arg3) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index, i32) -> ()
    %1 = "amdgpu.ds_barrier_poll_state"(%0, %arg1, %arg2) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.ds_barrier_state
    "amdgpu.ds_async_barrier_arrive"(%0, %arg1, %arg2) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index) -> ()
    %2 = "amdgpu.ds_barrier_arrive"(%0, %arg1, %arg2, %arg4) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index, i64) -> !amdgpu.ds_barrier_state
    "func.return"(%2) : (!amdgpu.ds_barrier_state) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_async_barrier_arrive_cover_0 {
            input: r#"func.func @ds_async_barrier_arrive(%barrier: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) {
  amdgpu.ds_async_barrier_arrive %barrier[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
  func.return
}
"#,
            custom: r#"module {
  func.func @ds_async_barrier_arrive(%arg0: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) {
    amdgpu.ds_async_barrier_arrive %arg0[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> (), sym_name = "ds_async_barrier_arrive"}> ({
  ^bb0(%arg0: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>):
    "amdgpu.ds_async_barrier_arrive"(%arg0) : (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
