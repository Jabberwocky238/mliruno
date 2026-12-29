//! mpi 方言的类型；参数、写法同上游 ODS。

mod comm_type;
mod request_type;
mod retval_type;
mod status_type;

pub use comm_type::CommType;
pub use request_type::RequestType;
pub use retval_type::RetvalType;
pub use status_type::StatusType;
