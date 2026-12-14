//! tosa 方言的分区（上游 `Tosa/IR/ShardingInterfaceImpl.cpp`）：逐元素的 op 克隆后结果换成切后的类型；
//! `tosa.negate` 同；`tosa.matmul` 上游只给了循环轴与 maps，分区走缺省的全复制

use mlirformat::dialects::tosa;

use super::{PartitionTable, Shared};

pub(super) fn register(t: &mut PartitionTable) {
    t.shared::<tosa::ClampOp>(Shared::Trivial).shared::<tosa::SigmoidOp>(Shared::Trivial).shared::<tosa::TanhOp>(Shared::Trivial);
    t.shared::<tosa::AddOp>(Shared::Trivial).shared::<tosa::ArithmeticRightShiftOp>(Shared::Trivial);
    t.shared::<tosa::BitwiseAndOp>(Shared::Trivial).shared::<tosa::BitwiseOrOp>(Shared::Trivial).shared::<tosa::BitwiseXorOp>(Shared::Trivial);
    t.shared::<tosa::IntdivOp>(Shared::Trivial).shared::<tosa::LogicalAndOp>(Shared::Trivial);
    t.shared::<tosa::LogicalLeftShiftOp>(Shared::Trivial).shared::<tosa::LogicalRightShiftOp>(Shared::Trivial);
    t.shared::<tosa::LogicalOrOp>(Shared::Trivial).shared::<tosa::LogicalXorOp>(Shared::Trivial);
    t.shared::<tosa::MaximumOp>(Shared::Trivial).shared::<tosa::MinimumOp>(Shared::Trivial).shared::<tosa::MulOp>(Shared::Trivial);
    t.shared::<tosa::PowOp>(Shared::Trivial).shared::<tosa::SubOp>(Shared::Trivial).shared::<tosa::AbsOp>(Shared::Trivial);
    t.shared::<tosa::BitwiseNotOp>(Shared::Trivial).shared::<tosa::CeilOp>(Shared::Trivial).shared::<tosa::ClzOp>(Shared::Trivial);
    t.shared::<tosa::ExpOp>(Shared::Trivial).shared::<tosa::FloorOp>(Shared::Trivial).shared::<tosa::LogOp>(Shared::Trivial);
    t.shared::<tosa::LogicalNotOp>(Shared::Trivial).shared::<tosa::ReciprocalOp>(Shared::Trivial).shared::<tosa::RsqrtOp>(Shared::Trivial);
    t.shared::<tosa::SelectOp>(Shared::Trivial).shared::<tosa::EqualOp>(Shared::Trivial);
    t.shared::<tosa::GreaterOp>(Shared::Trivial).shared::<tosa::GreaterEqualOp>(Shared::Trivial);
    t.shared::<tosa::NegateOp>(Shared::Trivial);
    t.shared::<tosa::MatmulOp>(Shared::Replicated);
}
