//! amdgpu 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

mod address_space;
mod cache_scope;
mod dpp_perm;
mod load_temporal_hint;

pub use address_space::AddressSpace;
pub use cache_scope::CacheScope;
pub use dpp_perm::DPPPerm;
pub use load_temporal_hint::LoadTemporalHint;
