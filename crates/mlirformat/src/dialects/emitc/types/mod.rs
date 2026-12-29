//! emitc 方言的类型；参数、写法同上游 ODS。

mod array_type;
mod l_value_type;
mod opaque_type;
mod pointer_type;
mod ptr_diff_t_type;
mod signed_size_t_type;
mod size_t_type;

pub use array_type::ArrayType;
pub use l_value_type::LValueType;
pub use opaque_type::OpaqueType;
pub use pointer_type::PointerType;
pub use ptr_diff_t_type::PtrDiffTType;
pub use signed_size_t_type::SignedSizeTType;
pub use size_t_type::SizeTType;
