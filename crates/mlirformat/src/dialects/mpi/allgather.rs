#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.allgather`: Equivalent to `MPI_Allgather(sendbuf, sendcount, sendtype,                                  recvbuf, recvcount, recvtype,                                  comm)`.
///
/// MPI_Allgather collects data from all processes in a given communicator and
/// stores the gathered data in the receive buffer of each process.
///
/// Each process contributes the same amount of data defined by `sendbuf`.
/// The MPI call specifies the number of elements contributed by each process
/// via the `recvcount` parameter. However, this operation, assumes `recvbuf`
/// to be sufficiently large to hold the data contributed by all processes.
/// Therefore, `recvcount` is implicitly defined as
/// `num_elements(recvbuf) / MPI_Comm_size(comm)`.
///
/// This operation may optionally return an !mpi.retval value, which can be
/// used for error checking.
#[mlir::op("mpi.allgather", format = "`(` $sendbuf `,` $recvbuf `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?", results(retval), effects(read(operand = 0), write(operand = 1)), kinds(operands = [K::MemRef, K::MemRef, K::Any]))]
pub struct AllGatherOp<'a> {
    #[slot(sendbuf_ty)]
    pub sendbuf: ValueId,
    #[slot(recvbuf_ty)]
    pub recvbuf: ValueId,
    #[slot(comm_ty)]
    pub comm: ValueId,
    pub sendbuf_ty: Type<'a>,
    pub recvbuf_ty: Type<'a>,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept allgather_accept_0 {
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
