//! nvvm 方言读特殊寄存器的 op 的整数范围（MLIR `nvvmInferResultRanges`）：有 `range` 属性时取 `[lower, upper]`
//! （同上游，上界也算在内），没有时取整个类型的范围。

use mlircontext::Op;
use mlirformat::ApInt;
use mlirformat::dialects::llvm::ConstantRange;
use mlirformat::dialects::nvvm;

use super::{by_fn, result_width, Behaviors, ConstantIntRanges};

pub(super) fn register(b: &mut Behaviors) {
    sreg(b, |o: &nvvm::BlockInClusterIdXOp| o.range);
    sreg(b, |o: &nvvm::BlockInClusterIdYOp| o.range);
    sreg(b, |o: &nvvm::BlockInClusterIdZOp| o.range);
    sreg(b, |o: &nvvm::ClusterIdOp| o.range);
    sreg(b, |o: &nvvm::ClusterDimBlocksXOp| o.range);
    sreg(b, |o: &nvvm::ClusterDimBlocksYOp| o.range);
    sreg(b, |o: &nvvm::ClusterDimBlocksZOp| o.range);
    sreg(b, |o: &nvvm::ClusterDimOp| o.range);
    sreg(b, |o: &nvvm::ClusterIdXOp| o.range);
    sreg(b, |o: &nvvm::ClusterIdYOp| o.range);
    sreg(b, |o: &nvvm::ClusterIdZOp| o.range);
    sreg(b, |o: &nvvm::BlockIdXOp| o.range);
    sreg(b, |o: &nvvm::BlockIdYOp| o.range);
    sreg(b, |o: &nvvm::BlockIdZOp| o.range);
    sreg(b, |o: &nvvm::GridIdOp| o.range);
    sreg(b, |o: &nvvm::LaneIdOp| o.range);
    sreg(b, |o: &nvvm::ClusterDimXOp| o.range);
    sreg(b, |o: &nvvm::ClusterDimYOp| o.range);
    sreg(b, |o: &nvvm::ClusterDimZOp| o.range);
    sreg(b, |o: &nvvm::GridDimXOp| o.range);
    sreg(b, |o: &nvvm::GridDimYOp| o.range);
    sreg(b, |o: &nvvm::GridDimZOp| o.range);
    sreg(b, |o: &nvvm::SmDimOp| o.range);
    sreg(b, |o: &nvvm::BlockDimXOp| o.range);
    sreg(b, |o: &nvvm::BlockDimYOp| o.range);
    sreg(b, |o: &nvvm::BlockDimZOp| o.range);
    sreg(b, |o: &nvvm::WarpDimOp| o.range);
    sreg(b, |o: &nvvm::SmIdOp| o.range);
    sreg(b, |o: &nvvm::ThreadIdXOp| o.range);
    sreg(b, |o: &nvvm::ThreadIdYOp| o.range);
    sreg(b, |o: &nvvm::ThreadIdZOp| o.range);
    sreg(b, |o: &nvvm::WarpIdOp| o.range);
    sreg(b, |o: &nvvm::WarpSizeOp| o.range);
}

/// 登记读特殊寄存器的 op `T`：范围由它的 `range` 属性（`<iN, lower, upper>`）给出
fn sreg<T: Op + 'static>(b: &mut Behaviors, range: impl Fn(&T) -> Option<ConstantRange> + Send + Sync + 'static) {
    by_fn(b, move |o: &T, ssa, op, _| {
        let w = result_width(ssa, op);
        if w == 0 {
            return None;
        }
        let Some(a) = range(o) else { return Some(ConstantIntRanges::max_range(w)) };
        let (lo, hi) = (ApInt::new(w, a.lower.signed()), ApInt::new(w, a.upper.signed()));
        Some(ConstantIntRanges { umin: lo, umax: hi, smin: lo, smax: hi })
    });
}
