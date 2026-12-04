#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `mpi.reduce_scatter_block`: Equivalent to `MPI_Reduce_scatter_block(sendbuf, recvbuf, recvcount, dtype, op, comm)`
///
/// MPI_Reduce_scatter_block first performs an element-wise reduction on the
/// sendbuf across all processes in the communicator, then scatters the result
/// by distributing equal-sized blocks to each process into recvbuf.
///
/// The `op` attribute specifies the reduction operation to be performed.
/// Currently only the `MPI_Op` predefined in the standard (e.g. `MPI_SUM`) are
/// supported.
///
/// This operation can optionally return an `!mpi.retval` value that can be used
/// to check for errors.
#[mlir::op(
    "mpi.reduce_scatter_block",
    format = "`(` $sendbuf `,` $recvbuf `,` $op `,` $comm `)` attr-dict `:` type($sendbuf) `,` type($recvbuf) (`->` type($retval)^)?",
    results(retval),
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    ods("op" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13
        ])
    }),
    kinds(operands = [
        K::MemRef,
        K::MemRef,
        K::Any
    ]),
    types(
        "sendbuf" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            )
        ]),
        "recvbuf" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            )
        ]),
        "comm" = Tp::Dialect("mpi.comm"),
        "retval" = Tp::Dialect("mpi.retval")
    )
)]
pub struct ReduceScatterBlockOp<'a> {
    #[slot(sendbuf_ty)]
    pub sendbuf: ValueId,
    #[slot(recvbuf_ty)]
    pub recvbuf: ValueId,
    #[slot(comm_ty)]
    pub comm: ValueId,
    #[attr(int = "i32")]
    pub op: MPI_ReductionOpEnum,
    pub sendbuf_ty: Type<'a>,
    pub recvbuf_ty: Type<'a>,
    #[dtype(is = "!mpi.comm")]
    pub comm_ty: Type<'a>,
    #[dtype(is = "!mpi.retval")]
    pub retval: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduce_scatter_block_upstream {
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
        accept reduce_scatter_block_cover_0 {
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
