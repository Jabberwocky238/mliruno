//! mpi 方言自己的结构约束（`MPIOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::string::String;

use mlircontext::{Interners, Ty};

use crate::shaped::{Shaped, dialect_type};
use crate::Constraint;

/// `SameBufferElementType(sendbuf, recvbuf)`：两个缓冲区元素类型相同（`ReduceScatterBlockOp::verify`）
pub struct SameBufferElementType;

impl Constraint<(Ty, Ty)> for SameBufferElementType {
    fn check(itn: &Interners, (send, recv): (Ty, Ty)) -> Result<(), String> {
        let (Some(a), Some(b)) = (Shaped::memref(send, itn), Shaped::memref(recv, itn)) else { return Ok(()) };
        if a.elem != b.elem {
            return Err(String::from("sendbuf and recvbuf must have the same element type"));
        }
        Ok(())
    }
}

/// 类型是 `!mpi.<name>`
fn is_mpi(itn: &Interners, ty: Ty, name: &str) -> bool {
    dialect_type(itn, ty).and_then(|n| n.strip_prefix("mpi.")) == Some(name)
}

/// `MPI_Comm`：`!mpi.comm`
#[allow(non_camel_case_types)]
pub struct MPI_Comm;

impl crate::TypeConstraint for MPI_Comm {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        is_mpi(itn, ty, "comm")
    }

    fn summary() -> String {
        String::from("MPI communicator handler")
    }
}

/// `MPI_Retval`：`!mpi.retval`
#[allow(non_camel_case_types)]
pub struct MPI_Retval;

impl crate::TypeConstraint for MPI_Retval {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        is_mpi(itn, ty, "retval")
    }

    fn summary() -> String {
        String::from("MPI function call return value (!mpi.retval)")
    }
}

/// `MPI_Request`：`!mpi.request`
#[allow(non_camel_case_types)]
pub struct MPI_Request;

impl crate::TypeConstraint for MPI_Request {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        is_mpi(itn, ty, "request")
    }

    fn summary() -> String {
        String::from("MPI asynchronous request handler")
    }
}

/// `MPI_ErrorClassAttr`：`#mpi.errclass<..>`
#[allow(non_camel_case_types)]
pub struct MPI_ErrorClassAttr;

impl crate::AttrConstraint for MPI_ErrorClassAttr {
    fn holds(_: &Interners, a: &mlircontext::Attribute<'_>) -> bool {
        matches!(a, mlircontext::Attribute::Extended { ext, .. } if &*ext.name == "mpi.errclass")
    }

    fn summary() -> String {
        String::from("MPI error class name")
    }
}
