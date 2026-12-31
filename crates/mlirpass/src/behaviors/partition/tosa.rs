//! tosa 方言的分区（上游 `Tosa/IR/ShardingInterfaceImpl.cpp`）：逐元素的 op 克隆后结果换成切后的类型；
//! `tosa.negate` 同；`tosa.matmul` 上游只给了循环轴与 maps，分区走缺省的全复制

use mlirformat::dialects::tosa;

use super::{Behaviors, SharedPartition};

pub(super) fn register(b: &mut Behaviors) {
    b.op::<tosa::ClampOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::SigmoidOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::TanhOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::AddOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::ArithmeticRightShiftOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::BitwiseAndOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::BitwiseOrOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::BitwiseXorOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::IntdivOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::LogicalAndOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::LogicalLeftShiftOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::LogicalRightShiftOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::LogicalOrOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::LogicalXorOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::MaximumOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::MinimumOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::MulOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::PowOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::SubOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::AbsOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::BitwiseNotOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::CeilOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::ClzOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::ExpOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::FloorOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::LogOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::LogicalNotOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::ReciprocalOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::RsqrtOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::SelectOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::EqualOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::GreaterOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::GreaterEqualOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::NegateOp>().partition_shared(SharedPartition::Trivial);
    b.op::<tosa::MatmulOp>().partition_shared(SharedPartition::Replicated);
}
