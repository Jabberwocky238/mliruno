#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.irecv`: Equivalent to `MPI_Irecv(ptr, size, dtype, source, tag, comm, &req)`
///
/// MPI_Irecv begins a non-blocking receive of `size` elements of type `dtype`
/// from rank `source`. The `tag` value and communicator enables the library to
/// determine the matching of multiple sends and receives between the same
/// ranks.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op(
    "mpi.irecv",
    format = "`(` $ref `,` $tag `,` $source `,` $comm`)` attr-dict `:` type($ref) `,` type($tag) `,` type($source)`->` type($retval, $req)",
    results(
        retval,
        req
    ),
    effects(
        read(op),
        write(op),
        write(operand = 0)
    ),
    kinds(operands = [
        K::MemRef,
        K::Integer,
        K::Integer,
        K::Any
    ]),
    types(
        "ref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "tag" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "source" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "comm" = Tp::Dialect("mpi.comm"),
        "retval" = Tp::Dialect("mpi.retval"),
        "req" = Tp::Dialect("mpi.request")
    )
)]
pub struct IRecvOp<'a> {
    #[slot(ref_ty, name = "ref")]
    pub ref_: ValueId,
    #[slot(tag_ty)]
    pub tag: ValueId,
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(comm_ty)]
    pub comm: ValueId,
    pub ref_ty: Type<'a>,
    #[dtype(is = i32)]
    pub tag_ty: Type<'a>,
    #[dtype(is = i32)]
    pub source_ty: Type<'a>,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
    #[dtype(is = "!mpi.request")]
    pub req: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept irecv_upstream {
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
