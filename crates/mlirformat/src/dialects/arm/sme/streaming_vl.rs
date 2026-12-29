use crate::dialects::arm::TypeSize;
use super::*;

/// `arm.sme.streaming_vl`（上游 `arm_sme.streaming_vl`）：流模式下的向量长度，按 `type_size` 给的元素大小计数
#[mlir::op(
    "arm.sme.streaming_vl",
    format = "$type_size attr-dict",
    traits(Pure, Index(result))
)]
pub struct SmeStreamingVlOp {
    pub type_size: TypeSize,
    #[dtype(is = index)]
    pub result: Ty,
}
