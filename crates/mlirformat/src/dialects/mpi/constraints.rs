//! mpi 方言自己的结构约束（`MPIOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::string::String;

use mlircontext::{Context, MemRefType, OpId, ShapedType as _, ValueId};

use crate::{Constraint, SsaCfg};

/// `SameBufferElementType(sendbuf, recvbuf)`：两个缓冲区元素类型相同（`ReduceScatterBlockOp::verify`）
pub struct SameBufferElementType;

impl Constraint<(&ValueId, &ValueId)> for SameBufferElementType {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (send, recv): (&ValueId, &ValueId)) -> Result<(), String> {
        let (Ok(a), Ok(b)) = (MemRefType::try_from(ssa.value(*send).ty()), MemRefType::try_from(ssa.value(*recv).ty())) else { return Ok(()) };
        if a.elem() != b.elem() {
            return Err(String::from("sendbuf and recvbuf must have the same element type"));
        }
        Ok(())
    }
}

/// 类型是 `!mpi.<name>`
fn is_mpi(ty: &mlircontext::Type<'_>, name: &str) -> bool {
    matches!(ty, mlircontext::Type::Extended(e) if e.name.strip_prefix("mpi.") == Some(name))
}

/// `MPI_Comm`：`!mpi.comm`
#[allow(non_camel_case_types)]
pub struct MPI_Comm;

impl crate::TypeConstraint for MPI_Comm {
    fn holds(ty: &mlircontext::Type<'_>) -> bool {
        is_mpi(ty, "comm")
    }

    fn summary() -> String {
        String::from("MPI communicator handler")
    }
}

/// `MPI_Retval`：`!mpi.retval`
#[allow(non_camel_case_types)]
pub struct MPI_Retval;

impl crate::TypeConstraint for MPI_Retval {
    fn holds(ty: &mlircontext::Type<'_>) -> bool {
        is_mpi(ty, "retval")
    }

    fn summary() -> String {
        String::from("MPI function call return value (!mpi.retval)")
    }
}

/// `MPI_Request`：`!mpi.request`
#[allow(non_camel_case_types)]
pub struct MPI_Request;

impl crate::TypeConstraint for MPI_Request {
    fn holds(ty: &mlircontext::Type<'_>) -> bool {
        is_mpi(ty, "request")
    }

    fn summary() -> String {
        String::from("MPI asynchronous request handler")
    }
}

/// `AnyNon0RankedMemRef`：秩大于 0 的有秩 memref
pub struct AnyNon0RankedMemRef;

impl crate::TypeConstraint for AnyNon0RankedMemRef {
    fn holds(ty: &mlircontext::Type<'_>) -> bool {
        MemRefType::try_from(ty).ok().and_then(|m| m.rank()).is_some_and(|r| r > 0)
    }

    fn summary() -> String {
        String::from("non-0-ranked.memref of any non-token type values")
    }
}

/// `MPI_ErrorClassAttr`：`#mpi.errclass<..>`
#[allow(non_camel_case_types)]
pub struct MPI_ErrorClassAttr;

impl crate::AttrConstraint for MPI_ErrorClassAttr {
    fn holds(a: &mlircontext::Attribute<'_>) -> bool {
        matches!(a, mlircontext::Attribute::Extended { ext, .. } if &*ext.name == "mpi.errclass")
    }

    fn summary() -> String {
        String::from("MPI error class name")
    }
}
