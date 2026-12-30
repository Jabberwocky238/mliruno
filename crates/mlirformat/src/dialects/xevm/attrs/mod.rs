//! xevm 方言的属性；参数、写法，取值的名字、数值与次序同上游 ODS。

mod addr_space;
mod elem_type;
mod extf_dst_elem_type;
mod extf_dst_elem_types;
mod extf_src_elem_type;
mod extf_src_elem_types;
mod load_cache_control;
mod mem_scope;
mod mma_shape;
mod mma_types;
mod store_cache_control;
mod target;
mod truncf_dst_elem_type;
mod truncf_dst_elem_types;
mod truncf_src_elem_type;
mod truncf_src_elem_types;

pub use addr_space::AddrSpace;
pub use elem_type::ElemType;
pub use extf_dst_elem_type::ExtfDstElemType;
pub use extf_dst_elem_types::ExtfDstElemTypes;
pub use extf_src_elem_type::ExtfSrcElemType;
pub use extf_src_elem_types::ExtfSrcElemTypes;
pub use load_cache_control::LoadCacheControl;
pub use mem_scope::MemScope;
pub use mma_shape::MMAShape;
pub use mma_types::MMATypes;
pub use store_cache_control::StoreCacheControl;
pub use target::XeVMTarget;
pub use truncf_dst_elem_type::TruncfDstElemType;
pub use truncf_dst_elem_types::TruncfDstElemTypes;
pub use truncf_src_elem_type::TruncfSrcElemType;
pub use truncf_src_elem_types::TruncfSrcElemTypes;
