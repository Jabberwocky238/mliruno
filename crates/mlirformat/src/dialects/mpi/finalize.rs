#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.finalize`: Finalize the MPI library, equivalent to `MPI_Finalize()`
///
/// This function cleans up the MPI state. Afterwards, no MPI methods may
/// be invoked (excpet for MPI_Get_version, MPI_Initialized, and MPI_Finalized).
/// Notably, MPI_Init cannot be called again in the same program.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op(
    "mpi.finalize",
    format = "attr-dict (`:` type($retval)^)?",
    results(retval),
    effects(
        read(op),
        write(op)
    ),
    types("retval" = Tp::Dialect("mpi.retval"))
)]
pub struct FinalizeOp<'a> {
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept finalize_upstream {
            input: r#"module attributes { dlti.map = #dlti.map<"MPI:Implementation" = "OpenMPI"> } {

  func.func @test_init_finalize_openmpi() {
    %0 = mpi.init : !mpi.retval
    %1 = mpi.finalize : !mpi.retval
    return
  }

  func.func @test_comm_rank_openmpi() {
    %comm = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%comm) : !mpi.retval, i32
    return
  }

  func.func @test_send_openmpi(%arg0: memref<100xf32>) {
    %comm = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%comm) : !mpi.retval, i32
    // COM: Test send without retval
    mpi.send(%arg0, %rank, %rank, %comm) : memref<100xf32>, i32, i32
    // COM: Test send with retval
    %1 = mpi.send(%arg0, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.retval
    return
  }

  func.func @test_recv_openmpi(%arg0: memref<100xf32>) {
    %comm = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%comm) : !mpi.retval, i32
    // COM: Test recv without retval
    mpi.recv(%arg0, %rank, %rank, %comm) : memref<100xf32>, i32, i32
    // COM: Test recv with retval
    %2 = mpi.recv(%arg0, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.retval
    return
  }

  func.func @test_comm_split_openmpi() {
    %comm = mpi.comm_world : !mpi.comm
    %color = arith.constant 10 : i32
    %key = arith.constant 22 : i32
    %split = mpi.comm_split(%comm, %color, %key) : !mpi.comm
    return
  }

  func.func @test_allgather_openmpi(%arg0: memref<100xf32>) {
    %comm = mpi.comm_world : !mpi.comm
    mpi.allgather(%arg0, %arg0, %comm) : memref<100xf32>, memref<100xf32>
    return
  }

  func.func @test_allreduce_openmpi(%arg0: memref<100xf32>) {
    %comm = mpi.comm_world : !mpi.comm
    mpi.allreduce(%arg0, %arg0, MPI_SUM, %comm) : memref<100xf32>, memref<100xf32>
    return
  }

  func.func @test_reduce_scatter_block_openmpi(%arg0: memref<100xf32>) {
    %comm = mpi.comm_world : !mpi.comm
    mpi.reduce_scatter_block(%arg0, %arg0, MPI_SUM, %comm) : memref<100xf32>, memref<100xf32>
    return
  }
}
"#,
            custom: r#"module attributes {dlti.map = #dlti.map<"MPI:Implementation" = "OpenMPI">} {
  func.func @test_init_finalize_openmpi() {
    %0 = mpi.init : !mpi.retval
    %1 = mpi.finalize : !mpi.retval
    return
  }
  func.func @test_comm_rank_openmpi() {
    %0 = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%0) : !mpi.retval, i32
    return
  }
  func.func @test_send_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%0) : !mpi.retval, i32
    mpi.send(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32
    %1 = mpi.send(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32 -> !mpi.retval
    return
  }
  func.func @test_recv_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%0) : !mpi.retval, i32
    mpi.recv(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32
    %1 = mpi.recv(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32 -> !mpi.retval
    return
  }
  func.func @test_comm_split_openmpi() {
    %0 = mpi.comm_world : !mpi.comm
    %c10_i32 = arith.constant 10 : i32
    %c22_i32 = arith.constant 22 : i32
    %newcomm = mpi.comm_split(%0, %c10_i32, %c22_i32) : !mpi.comm
    return
  }
  func.func @test_allgather_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    mpi.allgather(%arg0, %arg0, %0) : memref<100xf32>, memref<100xf32>
    return
  }
  func.func @test_allreduce_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    mpi.allreduce(%arg0, %arg0, MPI_SUM, %0) : memref<100xf32>, memref<100xf32>
    return
  }
  func.func @test_reduce_scatter_block_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    mpi.reduce_scatter_block(%arg0, %arg0, MPI_SUM, %0) : memref<100xf32>, memref<100xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_init_finalize_openmpi"}> ({
    %15 = "mpi.init"() : () -> !mpi.retval
    %16 = "mpi.finalize"() : () -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_comm_rank_openmpi"}> ({
    %13 = "mpi.comm_world"() : () -> !mpi.comm
    %14:2 = "mpi.comm_rank"(%13) : (!mpi.comm) -> (!mpi.retval, i32)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_send_openmpi"}> ({
  ^bb0(%arg4: memref<100xf32>):
    %10 = "mpi.comm_world"() : () -> !mpi.comm
    %11:2 = "mpi.comm_rank"(%10) : (!mpi.comm) -> (!mpi.retval, i32)
    "mpi.send"(%arg4, %11#1, %11#1, %10) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %12 = "mpi.send"(%arg4, %11#1, %11#1, %10) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_recv_openmpi"}> ({
  ^bb0(%arg3: memref<100xf32>):
    %7 = "mpi.comm_world"() : () -> !mpi.comm
    %8:2 = "mpi.comm_rank"(%7) : (!mpi.comm) -> (!mpi.retval, i32)
    "mpi.recv"(%arg3, %8#1, %8#1, %7) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %9 = "mpi.recv"(%arg3, %8#1, %8#1, %7) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_comm_split_openmpi"}> ({
    %3 = "mpi.comm_world"() : () -> !mpi.comm
    %4 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 22 : i32}> : () -> i32
    %6 = "mpi.comm_split"(%3, %4, %5) : (!mpi.comm, i32, i32) -> !mpi.comm
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_allgather_openmpi"}> ({
  ^bb0(%arg2: memref<100xf32>):
    %2 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.allgather"(%arg2, %arg2, %2) : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_allreduce_openmpi"}> ({
  ^bb0(%arg1: memref<100xf32>):
    %1 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.allreduce"(%arg1, %arg1, %1) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_reduce_scatter_block_openmpi"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.reduce_scatter_block"(%arg0, %arg0, %0) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {dlti.map = #dlti.map<"MPI:Implementation" = "OpenMPI">} : () -> ()

"#,
        }
        accept finalize_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_init_finalize_openmpi"}> ({
    %15 = "mpi.init"() : () -> !mpi.retval
    "mpi.finalize"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_comm_rank_openmpi"}> ({
    %13 = "mpi.comm_world"() : () -> !mpi.comm
    %14:2 = "mpi.comm_rank"(%13) : (!mpi.comm) -> (!mpi.retval, i32)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_send_openmpi"}> ({
  ^bb0(%arg4: memref<100xf32>):
    %10 = "mpi.comm_world"() : () -> !mpi.comm
    %11:2 = "mpi.comm_rank"(%10) : (!mpi.comm) -> (!mpi.retval, i32)
    "mpi.send"(%arg4, %11#1, %11#1, %10) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %12 = "mpi.send"(%arg4, %11#1, %11#1, %10) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_recv_openmpi"}> ({
  ^bb0(%arg3: memref<100xf32>):
    %7 = "mpi.comm_world"() : () -> !mpi.comm
    %8:2 = "mpi.comm_rank"(%7) : (!mpi.comm) -> (!mpi.retval, i32)
    "mpi.recv"(%arg3, %8#1, %8#1, %7) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %9 = "mpi.recv"(%arg3, %8#1, %8#1, %7) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_comm_split_openmpi"}> ({
    %3 = "mpi.comm_world"() : () -> !mpi.comm
    %4 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 22 : i32}> : () -> i32
    %6 = "mpi.comm_split"(%3, %4, %5) : (!mpi.comm, i32, i32) -> !mpi.comm
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_allgather_openmpi"}> ({
  ^bb0(%arg2: memref<100xf32>):
    %2 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.allgather"(%arg2, %arg2, %2) : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_allreduce_openmpi"}> ({
  ^bb0(%arg1: memref<100xf32>):
    %1 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.allreduce"(%arg1, %arg1, %1) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_reduce_scatter_block_openmpi"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.reduce_scatter_block"(%arg0, %arg0, %0) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {dlti.map = #dlti.map<"MPI:Implementation" = "OpenMPI">} : () -> ()

"#,
            custom: r#"module attributes {dlti.map = #dlti.map<"MPI:Implementation" = "OpenMPI">} {
  func.func @test_init_finalize_openmpi() {
    %0 = mpi.init : !mpi.retval
    mpi.finalize
    return
  }
  func.func @test_comm_rank_openmpi() {
    %0 = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%0) : !mpi.retval, i32
    return
  }
  func.func @test_send_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%0) : !mpi.retval, i32
    mpi.send(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32
    %1 = mpi.send(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32 -> !mpi.retval
    return
  }
  func.func @test_recv_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    %retval, %rank = mpi.comm_rank(%0) : !mpi.retval, i32
    mpi.recv(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32
    %1 = mpi.recv(%arg0, %rank, %rank, %0) : memref<100xf32>, i32, i32 -> !mpi.retval
    return
  }
  func.func @test_comm_split_openmpi() {
    %0 = mpi.comm_world : !mpi.comm
    %c10_i32 = arith.constant 10 : i32
    %c22_i32 = arith.constant 22 : i32
    %newcomm = mpi.comm_split(%0, %c10_i32, %c22_i32) : !mpi.comm
    return
  }
  func.func @test_allgather_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    mpi.allgather(%arg0, %arg0, %0) : memref<100xf32>, memref<100xf32>
    return
  }
  func.func @test_allreduce_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    mpi.allreduce(%arg0, %arg0, MPI_SUM, %0) : memref<100xf32>, memref<100xf32>
    return
  }
  func.func @test_reduce_scatter_block_openmpi(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    mpi.reduce_scatter_block(%arg0, %arg0, MPI_SUM, %0) : memref<100xf32>, memref<100xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_init_finalize_openmpi"}> ({
    %15 = "mpi.init"() : () -> !mpi.retval
    "mpi.finalize"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_comm_rank_openmpi"}> ({
    %13 = "mpi.comm_world"() : () -> !mpi.comm
    %14:2 = "mpi.comm_rank"(%13) : (!mpi.comm) -> (!mpi.retval, i32)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_send_openmpi"}> ({
  ^bb0(%arg4: memref<100xf32>):
    %10 = "mpi.comm_world"() : () -> !mpi.comm
    %11:2 = "mpi.comm_rank"(%10) : (!mpi.comm) -> (!mpi.retval, i32)
    "mpi.send"(%arg4, %11#1, %11#1, %10) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %12 = "mpi.send"(%arg4, %11#1, %11#1, %10) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_recv_openmpi"}> ({
  ^bb0(%arg3: memref<100xf32>):
    %7 = "mpi.comm_world"() : () -> !mpi.comm
    %8:2 = "mpi.comm_rank"(%7) : (!mpi.comm) -> (!mpi.retval, i32)
    "mpi.recv"(%arg3, %8#1, %8#1, %7) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %9 = "mpi.recv"(%arg3, %8#1, %8#1, %7) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_comm_split_openmpi"}> ({
    %3 = "mpi.comm_world"() : () -> !mpi.comm
    %4 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 22 : i32}> : () -> i32
    %6 = "mpi.comm_split"(%3, %4, %5) : (!mpi.comm, i32, i32) -> !mpi.comm
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_allgather_openmpi"}> ({
  ^bb0(%arg2: memref<100xf32>):
    %2 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.allgather"(%arg2, %arg2, %2) : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_allreduce_openmpi"}> ({
  ^bb0(%arg1: memref<100xf32>):
    %1 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.allreduce"(%arg1, %arg1, %1) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_reduce_scatter_block_openmpi"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "mpi.comm_world"() : () -> !mpi.comm
    "mpi.reduce_scatter_block"(%arg0, %arg0, %0) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {dlti.map = #dlti.map<"MPI:Implementation" = "OpenMPI">} : () -> ()

"#,
        }
    }
}
