//! mpi 方言（按上游 MPIOps.td 由 td_dialect.py 生成）。
//! 注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use alloc::string::String;
#[allow(unused_imports)]
use alloc::vec::Vec;

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, RegionId, Ty, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

mod constraints;
use constraints::{MPI_Comm, MPI_ErrorClassAttr, MPI_Request, MPI_Retval, SameBufferElementType};

/// 归约运算（上游 `MPI_ReductionOpEnum`，`I32EnumAttr`：custom 形式写关键字，通用形式存 `i32`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
#[allow(non_camel_case_types)]
pub enum MPI_ReductionOpEnum {
    MPI_OP_NULL,
    MPI_MAX,
    MPI_MIN,
    MPI_SUM,
    MPI_PROD,
    MPI_LAND,
    MPI_BAND,
    MPI_LOR,
    MPI_BOR,
    MPI_LXOR,
    MPI_BXOR,
    MPI_MINLOC,
    MPI_MAXLOC,
    MPI_REPLACE,
}

#[mlir::dialect("mpi")]
pub struct MpiDialect;

impl MpiDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Mpi)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AllGatherOp>();
        d.register_op::<AllReduceOp>();
        d.register_op::<BarrierOp>();
        d.register_op::<CommRankOp>();
        d.register_op::<CommSizeOp>();
        d.register_op::<CommSplitOp>();
        d.register_op::<CommWorldOp>();
        d.register_op::<ErrorClassOp>();
        d.register_op::<FinalizeOp>();
        d.register_op::<IRecvOp>();
        d.register_op::<ISendOp>();
        d.register_op::<InitOp>();
        d.register_op::<RecvOp>();
        d.register_op::<ReduceScatterBlockOp>();
        d.register_op::<RetvalCheckOp>();
        d.register_op::<SendOp>();
        d.register_op::<WaitOp>();
        d
    }
}

mod allgather;
mod allreduce;
mod barrier;
mod comm_rank;
mod comm_size;
mod comm_split;
mod comm_world;
mod error_class;
mod finalize;
mod irecv;
mod isend;
mod init;
mod recv;
mod reduce_scatter_block;
mod retval_check;
mod send;
mod wait;

pub use allgather::AllGatherOp;
pub use allreduce::AllReduceOp;
pub use barrier::BarrierOp;
pub use comm_rank::CommRankOp;
pub use comm_size::CommSizeOp;
pub use comm_split::CommSplitOp;
pub use comm_world::CommWorldOp;
pub use error_class::ErrorClassOp;
pub use finalize::FinalizeOp;
pub use irecv::IRecvOp;
pub use isend::ISendOp;
pub use init::InitOp;
pub use recv::RecvOp;
pub use reduce_scatter_block::ReduceScatterBlockOp;
pub use retval_check::RetvalCheckOp;
pub use send::SendOp;
pub use wait::WaitOp;

/// `type(results)`：可选的 `!mpi.retval` 在前，再一个必有结果的类型
fn parse_results<'a>(p: &mut Cursor<'_, 'a>, ssa: &SsaCfg<'a>) -> Result<(Vec<Ty>, Ty), ParseError> {
    let itn = ssa.interners();
    let first = itn.legacy_ty(&p.ty()?);
    if p.eat(",") {
        let second = itn.legacy_ty(&p.ty()?);
        return Ok((alloc::vec![first], second));
    }
    Ok((Vec::new(), first))
}

fn print_results(ssa: &SsaCfg<'_>, retval: &[Ty], last: Ty) -> String {
    let itn = ssa.interners();
    let last = itn.legacy_type(last);
    match retval {
        [r] => alloc::format!("{}, {last}", itn.legacy_type(*r)),
        _ => alloc::format!("{last}"),
    }
}

/// `(%a, %b, ..)` 里的操作数
fn parse_operands<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, n: usize) -> Result<Vec<ValueId>, ParseError> {
    p.expect("(")?;
    let mut vs = Vec::new();
    for i in 0..n {
        if i > 0 {
            p.expect(",")?;
        }
        vs.push(p.value(ssa)?);
    }
    p.expect(")")?;
    Ok(vs)
}
