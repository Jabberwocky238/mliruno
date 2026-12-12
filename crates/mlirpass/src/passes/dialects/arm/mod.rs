//! arm 方言（上游 `arm_neon` / `arm_sve` / `arm_sme` 合并）专属的 pass

mod enable_streaming;
mod legalize_vector_storage;
mod outer_product_fusion;

pub use outer_product_fusion::ArmSmeOuterProductFusion;
pub use legalize_vector_storage::ArmSveLegalizeVectorStorage;
pub use enable_streaming::{EnableArmStreaming, ArmStreamingMode, ArmZaMode};
