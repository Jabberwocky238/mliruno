//! mpi 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `MPIOps.cpp`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::string::String;

use mlircontext::{Context, Ty, TypeTrait};

use crate::Constraint;
use crate::shaped::Shaped;
use crate::dialects::mpi::{CommType, RequestType, RetvalType};

/// `SameBufferElementType(sendbuf, recvbuf)`：两个缓冲区元素类型相同（`ReduceScatterBlockOp::verify`）
pub struct SameBufferElementType;

impl Constraint<(Ty, Ty)> for SameBufferElementType {
    fn check(ctx: &Context, (send, recv): (Ty, Ty)) -> Result<(), String> {
        let (Some(a), Some(b)) = (Shaped::memref(send, ctx), Shaped::memref(recv, ctx)) else { return Ok(()) };
        if a.elem != b.elem {
            return Err(String::from("sendbuf and recvbuf must have the same element type"));
        }
        Ok(())
    }
}

/// `MPI_Comm`：`!mpi.comm`
#[allow(non_camel_case_types)]
pub struct MPI_Comm;

impl crate::TypeConstraint for MPI_Comm {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        CommType::of(ty, ctx).is_some()
    }

    fn summary() -> String {
        String::from("MPI communicator handler")
    }
}

/// `MPI_Retval`：`!mpi.retval`
#[allow(non_camel_case_types)]
pub struct MPI_Retval;

impl crate::TypeConstraint for MPI_Retval {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        RetvalType::of(ty, ctx).is_some()
    }

    fn summary() -> String {
        String::from("MPI function call return value (!mpi.retval)")
    }
}

/// `MPI_Request`：`!mpi.request`
#[allow(non_camel_case_types)]
pub struct MPI_Request;

impl crate::TypeConstraint for MPI_Request {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        RequestType::of(ty, ctx).is_some()
    }

    fn summary() -> String {
        String::from("MPI asynchronous request handler")
    }
}

