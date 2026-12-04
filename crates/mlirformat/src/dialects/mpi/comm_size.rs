#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.comm_size`: Get the size of the group associated to the communicator, equivalent to `MPI_Comm_size(comm, &size)`
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op("mpi.comm_size", format = "`(` $comm `)` attr-dict `:` type($retval, $size)", results(retval, size), effects())]
pub struct CommSizeOp<'a> {
    #[slot(comm_ty)]
    pub comm: ValueId,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub size: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept comm_size_accept_0 {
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
    }
}
