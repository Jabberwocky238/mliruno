//! amdgpu 方言的类型；参数、写法同上游 ODS。

mod ds_barrier_state_type;
mod tdm_base_type;
mod tdm_descriptor_type;
mod tdm_gather_base_type;

pub use ds_barrier_state_type::DsBarrierStateType;
pub use tdm_base_type::TDMBaseType;
pub use tdm_descriptor_type::TDMDescriptorType;
pub use tdm_gather_base_type::TDMGatherBaseType;
