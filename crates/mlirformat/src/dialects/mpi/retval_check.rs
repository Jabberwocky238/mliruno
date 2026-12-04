#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.retval_check`: Check an MPI return value against an error class
///
/// This operation compares MPI status codes to known error class
/// constants such as `MPI_SUCCESS`, or `MPI_ERR_COMM`.
#[mlir::op(
    "mpi.retval_check",
    format = "$val `=` $errclass attr-dict `:` type($res)",
    results(res),
    effects(),
    ods("errclass" = C::DialectCases(
        "mpi.errclass",
        Pick::OneOf(&[
            "MPI_SUCCESS",
            "MPI_ERR_ACCESS",
            "MPI_ERR_AMODE",
            "MPI_ERR_ARG",
            "MPI_ERR_ASSERT",
            "MPI_ERR_BAD_FILE",
            "MPI_ERR_BASE",
            "MPI_ERR_BUFFER",
            "MPI_ERR_COMM",
            "MPI_ERR_CONVERSION",
            "MPI_ERR_COUNT",
            "MPI_ERR_DIMS",
            "MPI_ERR_DISP",
            "MPI_ERR_DUP_DATAREP",
            "MPI_ERR_ERRHANDLER",
            "MPI_ERR_FILE",
            "MPI_ERR_FILE_EXISTS",
            "MPI_ERR_FILE_IN_USE",
            "MPI_ERR_GROUP",
            "MPI_ERR_INFO",
            "MPI_ERR_INFO_KEY",
            "MPI_ERR_INFO_NOKEY",
            "MPI_ERR_INFO_VALUE",
            "MPI_ERR_IN_STATUS",
            "MPI_ERR_INTERN",
            "MPI_ERR_IO",
            "MPI_ERR_KEYVAL",
            "MPI_ERR_LOCKTYPE",
            "MPI_ERR_NAME",
            "MPI_ERR_NO_MEM",
            "MPI_ERR_NO_SPACE",
            "MPI_ERR_NO_SUCH_FILE",
            "MPI_ERR_NOT_SAME",
            "MPI_ERR_OP",
            "MPI_ERR_OTHER",
            "MPI_ERR_PENDING",
            "MPI_ERR_PORT",
            "MPI_ERR_PROC_ABORTED",
            "MPI_ERR_QUOTA",
            "MPI_ERR_RANK",
            "MPI_ERR_READ_ONLY",
            "MPI_ERR_REQUEST",
            "MPI_ERR_RMA_ATTACH",
            "MPI_ERR_RMA_CONFLICT",
            "MPI_ERR_RMA_FLAVOR",
            "MPI_ERR_RMA_RANGE",
            "MPI_ERR_RMA_SHARED",
            "MPI_ERR_RMA_SYNC",
            "MPI_ERR_ROOT",
            "MPI_ERR_SERVICE",
            "MPI_ERR_SESSION",
            "MPI_ERR_SIZE",
            "MPI_ERR_SPAWN",
            "MPI_ERR_TAG",
            "MPI_ERR_TOPOLOGY",
            "MPI_ERR_TRUNCATE",
            "MPI_ERR_TYPE",
            "MPI_ERR_UNKNOWN",
            "MPI_ERR_UNSUPPORTED_DATAREP",
            "MPI_ERR_UNSUPPORTED_OPERATION",
            "MPI_ERR_VALUE_TOO_LARGE",
            "MPI_ERR_WIN",
            "MPI_ERR_LASTCODE"
        ])
    )),
    kinds(results = [K::Integer]),
    types(
        "val" = Tp::Dialect("mpi.retval"),
        "res" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct RetvalCheckOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(dialect = "mpi.errclass")]
    pub errclass: Attribute<'a>,
    #[dtype(is = "!mpi.retval")]
    pub val_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept retval_check_upstream {
            input: r#"func.func @mpi_test(%ref : memref<100xf32>) -> () {
    // Note: the !mpi.retval result is optional on all operations except mpi.error_class

    %err = mpi.init : !mpi.retval

    %comm = mpi.comm_world : !mpi.comm

    %rank = mpi.comm_rank(%comm) : i32

    %retval, %rank_1 = mpi.comm_rank(%comm) : !mpi.retval, i32

    %size = mpi.comm_size(%comm) : i32

    %retval_0, %size_1 = mpi.comm_size(%comm) : !mpi.retval, i32

    %new_comm = mpi.comm_split(%comm, %rank, %rank) : !mpi.comm

    %retval_1, %new_comm_1 = mpi.comm_split(%comm, %rank, %rank) : !mpi.retval, !mpi.comm

    mpi.send(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32

    %retval_2 = mpi.send(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.retval

    mpi.recv(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32

    %retval_3 = mpi.recv(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.retval

    %err4, %req2 = mpi.isend(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.retval, !mpi.request

    %req1 = mpi.isend(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.request

    %req3 = mpi.irecv(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.request

    %err5, %req4 = mpi.irecv(%ref, %rank, %rank, %comm) : memref<100xf32>, i32, i32 -> !mpi.retval, !mpi.request

    mpi.wait(%req4) : !mpi.request

    %err6 = mpi.wait(%req2) : !mpi.request -> !mpi.retval

    mpi.barrier(%comm)

    %err7 = mpi.barrier(%comm) -> !mpi.retval

    %err3 = mpi.allgather(%ref, %ref, %comm) : memref<100xf32>, memref<100xf32> -> !mpi.retval

    mpi.allgather(%ref, %ref, %comm) : memref<100xf32>, memref<100xf32>

    %err8 = mpi.allreduce(%ref, %ref, MPI_SUM, %comm) : memref<100xf32>, memref<100xf32> -> !mpi.retval

    mpi.allreduce(%ref, %ref, MPI_SUM, %comm) : memref<100xf32>, memref<100xf32>

    %err9 = mpi.reduce_scatter_block(%ref, %ref, MPI_SUM, %comm) : memref<100xf32>, memref<100xf32> -> !mpi.retval

    mpi.reduce_scatter_block(%ref, %ref, MPI_SUM, %comm) : memref<100xf32>, memref<100xf32>

    %rval = mpi.finalize : !mpi.retval

    %res = mpi.retval_check %retval = <MPI_SUCCESS> : i1

    %errclass = mpi.error_class %err : !mpi.retval

    func.return
}
"#,
            custom: r#"module {
  func.func @mpi_test(%arg0: memref<100xf32>) {
    %0 = mpi.init : !mpi.retval
    %1 = mpi.comm_world : !mpi.comm
    %rank = mpi.comm_rank(%1) : i32
    %retval, %rank_0 = mpi.comm_rank(%1) : !mpi.retval, i32
    %size = mpi.comm_size(%1) : i32
    %retval_1, %size_2 = mpi.comm_size(%1) : !mpi.retval, i32
    %newcomm = mpi.comm_split(%1, %rank, %rank) : !mpi.comm
    %retval_3, %newcomm_4 = mpi.comm_split(%1, %rank, %rank) : !mpi.retval, !mpi.comm
    mpi.send(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32
    %2 = mpi.send(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32 -> !mpi.retval
    mpi.recv(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32
    %3 = mpi.recv(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32 -> !mpi.retval
    %retval_5, %req = mpi.isend(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32 -> !mpi.retval, !mpi.request
    %req_6 = mpi.isend(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32 -> !mpi.request
    %req_7 = mpi.irecv(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32 -> !mpi.request
    %retval_8, %req_9 = mpi.irecv(%arg0, %rank, %rank, %1) : memref<100xf32>, i32, i32 -> !mpi.retval, !mpi.request
    mpi.wait(%req_9) : !mpi.request
    %4 = mpi.wait(%req) : !mpi.request -> !mpi.retval
    mpi.barrier(%1)
    %5 = mpi.barrier(%1) -> !mpi.retval
    %6 = mpi.allgather(%arg0, %arg0, %1) : memref<100xf32>, memref<100xf32> -> !mpi.retval
    mpi.allgather(%arg0, %arg0, %1) : memref<100xf32>, memref<100xf32>
    %7 = mpi.allreduce(%arg0, %arg0, MPI_SUM, %1) : memref<100xf32>, memref<100xf32> -> !mpi.retval
    mpi.allreduce(%arg0, %arg0, MPI_SUM, %1) : memref<100xf32>, memref<100xf32>
    %8 = mpi.reduce_scatter_block(%arg0, %arg0, MPI_SUM, %1) : memref<100xf32>, memref<100xf32> -> !mpi.retval
    mpi.reduce_scatter_block(%arg0, %arg0, MPI_SUM, %1) : memref<100xf32>, memref<100xf32>
    %9 = mpi.finalize : !mpi.retval
    %10 = mpi.retval_check %retval = <MPI_SUCCESS> : i1
    %11 = mpi.error_class %0 : !mpi.retval
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<100xf32>) -> (), sym_name = "mpi_test"}> ({
  ^bb0(%arg0: memref<100xf32>):
    %0 = "mpi.init"() : () -> !mpi.retval
    %1 = "mpi.comm_world"() : () -> !mpi.comm
    %2 = "mpi.comm_rank"(%1) : (!mpi.comm) -> i32
    %3:2 = "mpi.comm_rank"(%1) : (!mpi.comm) -> (!mpi.retval, i32)
    %4 = "mpi.comm_size"(%1) : (!mpi.comm) -> i32
    %5:2 = "mpi.comm_size"(%1) : (!mpi.comm) -> (!mpi.retval, i32)
    %6 = "mpi.comm_split"(%1, %2, %2) : (!mpi.comm, i32, i32) -> !mpi.comm
    %7:2 = "mpi.comm_split"(%1, %2, %2) : (!mpi.comm, i32, i32) -> (!mpi.retval, !mpi.comm)
    "mpi.send"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %8 = "mpi.send"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    "mpi.recv"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> ()
    %9 = "mpi.recv"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.retval
    %10:2 = "mpi.isend"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> (!mpi.retval, !mpi.request)
    %11 = "mpi.isend"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.request
    %12 = "mpi.irecv"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> !mpi.request
    %13:2 = "mpi.irecv"(%arg0, %2, %2, %1) : (memref<100xf32>, i32, i32, !mpi.comm) -> (!mpi.retval, !mpi.request)
    "mpi.wait"(%13#1) : (!mpi.request) -> ()
    %14 = "mpi.wait"(%10#1) : (!mpi.request) -> !mpi.retval
    "mpi.barrier"(%1) : (!mpi.comm) -> ()
    %15 = "mpi.barrier"(%1) : (!mpi.comm) -> !mpi.retval
    %16 = "mpi.allgather"(%arg0, %arg0, %1) : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> !mpi.retval
    "mpi.allgather"(%arg0, %arg0, %1) : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    %17 = "mpi.allreduce"(%arg0, %arg0, %1) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> !mpi.retval
    "mpi.allreduce"(%arg0, %arg0, %1) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    %18 = "mpi.reduce_scatter_block"(%arg0, %arg0, %1) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> !mpi.retval
    "mpi.reduce_scatter_block"(%arg0, %arg0, %1) <{op = 3 : i32}> : (memref<100xf32>, memref<100xf32>, !mpi.comm) -> ()
    %19 = "mpi.finalize"() : () -> !mpi.retval
    %20 = "mpi.retval_check"(%3#0) <{errclass = #mpi.errclass<MPI_SUCCESS>}> : (!mpi.retval) -> i1
    %21 = "mpi.error_class"(%0) : (!mpi.retval) -> !mpi.retval
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
