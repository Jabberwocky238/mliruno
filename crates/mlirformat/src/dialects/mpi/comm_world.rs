#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.comm_world`: Get the World communicator, equivalent to `MPI_COMM_WORLD`
///
/// This operation returns the predefined MPI_COMM_WORLD communicator.
#[mlir::op(
    "mpi.comm_world",
    format = "attr-dict `:` qualified(type($comm))",
    results(comm),
    effects(),
    types("comm" = Tp::Dialect("mpi.comm"))
)]
pub struct CommWorldOp<'a> {
    #[dtype(is = "!mpi.comm")]
    pub comm: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept comm_world_accept_0 {
            input: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_size" = 12, "MPI:comm_world_rank" = 5> } {
  func.func @mpi_test(%ref : memref<100xf32>) -> (i32, i32) {
    %comm = mpi.comm_world : !mpi.comm
    %sz = mpi.comm_size(%comm) : i32
    %rk = mpi.comm_rank(%comm) : i32
    return %sz, %rk : i32, i32
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_size" = 12 : i64, "MPI:comm_world_rank" = 5 : i64>} {
  func.func @mpi_test(%arg0: memref<100xf32>) -> (i32, i32) {
    %0 = mpi.comm_world : !mpi.comm
    %size = mpi.comm_size(%0) : i32
    %rank = mpi.comm_rank(%0) : i32
    return %size, %rank : i32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<100xf32>) -> (i32, i32), sym_name = "mpi_test"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "mpi.comm_world"() : () -> !mpi.comm
    %1 = "mpi.comm_size"(%0) : (!mpi.comm) -> i32
    %2 = "mpi.comm_rank"(%0) : (!mpi.comm) -> i32
    "func.return"(%1, %2) : (i32, i32) -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:comm_world_size" = 12 : i64, "MPI:comm_world_rank" = 5 : i64>} : () -> ()

"#,
        }
        accept comm_world_accept_1 {
            input: r#"module attributes {mpi.dlti = #dlti.map<"MPI:Implementation" = "MPICH", "MPI:comm_world_size" = 4, "MPI:comm_world_rank" = 1> } {
  func.func @test_fold(%arg0: memref<100xf32>) {
    %comm = mpi.comm_world : !mpi.comm

    %err3 = mpi.allgather(%arg0, %arg0, %comm) : memref<100xf32>, memref<100xf32> -> !mpi.retval
    return
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:Implementation" = "MPICH", "MPI:comm_world_size" = 4 : i64, "MPI:comm_world_rank" = 1 : i64>} {
  func.func @test_fold(%arg0: memref<100xf32>) {
    %0 = mpi.comm_world : !mpi.comm
    %1 = mpi.allgather(%arg0, %arg0, %0) : memref<100xf32>, memref<100xf32> -> !mpi.retval
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "test_fold"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "mpi.comm_world"() : () -> !mpi.comm
    %1 = "mpi.allgather"(%arg0, %arg0, %0) : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:Implementation" = "MPICH", "MPI:comm_world_size" = 4 : i64, "MPI:comm_world_rank" = 1 : i64>} : () -> ()

"#,
        }
    }
}
