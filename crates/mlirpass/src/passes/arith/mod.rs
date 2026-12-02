

#[cfg(all(feature = "dialect.amdgpu", feature = "dialect.vector"))]
mod convert_arith_to_amdgpu;
#[cfg(all(feature = "dialect.amdgpu", feature = "dialect.vector"))]
pub use convert_arith_to_amdgpu::ConvertArithToAmdgpu;
