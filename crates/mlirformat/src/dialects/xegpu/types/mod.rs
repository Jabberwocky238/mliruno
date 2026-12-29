//! xegpu 方言没有参数的类型。

mod mem_desc;
mod nbarrier_type;
mod tensor_desc;

pub use mem_desc::MemDesc;
pub use nbarrier_type::NbarrierType;
pub use tensor_desc::TensorDesc;
