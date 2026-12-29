//! xegpu 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

mod block_tensor_desc;
mod cache_policy;
mod distribute_layout;
mod fence_scope;
mod layout_attr;
mod mem_layout;
mod memory_space;
mod slice_attr;

pub use block_tensor_desc::BlockTensorDesc;
pub use cache_policy::CachePolicy;
pub use distribute_layout::DistributeLayout;
pub use fence_scope::FenceScope;
pub use layout_attr::LayoutAttr;
pub use mem_layout::MemLayout;
pub use memory_space::MemorySpace;
pub use slice_attr::SliceAttr;
