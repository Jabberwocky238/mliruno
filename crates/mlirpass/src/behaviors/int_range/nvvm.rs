//! nvvm 方言读特殊寄存器的 op 的整数范围（MLIR `nvvmInferResultRanges`）：有 `range` 属性时取 `[lower, upper]`
//! （同上游，上界也算在内），没有时取整个类型的范围。

use mlircontext::Op;
use mlirformat::ApInt;
use mlirformat::dialects::llvm::ConstantRange;
use mlirformat::dialects::nvvm;

use super::{by_fn, result_width, ConstantIntRanges, Handler, Table};

pub(super) fn register(t: &mut Table<dyn Handler>) {
    sreg(t, |o: &nvvm::BlockInClusterIdXOp| o.range);
    sreg(t, |o: &nvvm::BlockInClusterIdYOp| o.range);
    sreg(t, |o: &nvvm::BlockInClusterIdZOp| o.range);
    sreg(t, |o: &nvvm::ClusterIdOp| o.range);
    sreg(t, |o: &nvvm::ClusterDimBlocksXOp| o.range);
    sreg(t, |o: &nvvm::ClusterDimBlocksYOp| o.range);
    sreg(t, |o: &nvvm::ClusterDimBlocksZOp| o.range);
    sreg(t, |o: &nvvm::ClusterDimOp| o.range);
    sreg(t, |o: &nvvm::ClusterIdXOp| o.range);
    sreg(t, |o: &nvvm::ClusterIdYOp| o.range);
    sreg(t, |o: &nvvm::ClusterIdZOp| o.range);
    sreg(t, |o: &nvvm::BlockIdXOp| o.range);
    sreg(t, |o: &nvvm::BlockIdYOp| o.range);
    sreg(t, |o: &nvvm::BlockIdZOp| o.range);
    sreg(t, |o: &nvvm::GridIdOp| o.range);
    sreg(t, |o: &nvvm::LaneIdOp| o.range);
    sreg(t, |o: &nvvm::ClusterDimXOp| o.range);
    sreg(t, |o: &nvvm::ClusterDimYOp| o.range);
    sreg(t, |o: &nvvm::ClusterDimZOp| o.range);
    sreg(t, |o: &nvvm::GridDimXOp| o.range);
    sreg(t, |o: &nvvm::GridDimYOp| o.range);
    sreg(t, |o: &nvvm::GridDimZOp| o.range);
    sreg(t, |o: &nvvm::SmDimOp| o.range);
    sreg(t, |o: &nvvm::BlockDimXOp| o.range);
    sreg(t, |o: &nvvm::BlockDimYOp| o.range);
    sreg(t, |o: &nvvm::BlockDimZOp| o.range);
    sreg(t, |o: &nvvm::WarpDimOp| o.range);
    sreg(t, |o: &nvvm::SmIdOp| o.range);
    sreg(t, |o: &nvvm::ThreadIdXOp| o.range);
    sreg(t, |o: &nvvm::ThreadIdYOp| o.range);
    sreg(t, |o: &nvvm::ThreadIdZOp| o.range);
    sreg(t, |o: &nvvm::WarpIdOp| o.range);
    sreg(t, |o: &nvvm::WarpSizeOp| o.range);
}

/// 登记读特殊寄存器的 op `T`：范围由它的 `range` 属性（`<iN, lower, upper>`）给出
fn sreg<T: Op + 'static>(t: &mut Table<dyn Handler>, range: impl Fn(&T) -> Option<ConstantRange> + Send + Sync + 'static) {
    by_fn(t, move |o: &T, ssa, op, _| {
        let w = result_width(ssa, op);
        if w == 0 {
            return None;
        }
        let Some(a) = range(o) else { return Some(ConstantIntRanges::max_range(w)) };
        let (lo, hi) = (ApInt::new(w, a.lower.signed()), ApInt::new(w, a.upper.signed()));
        Some(ConstantIntRanges { umin: lo, umax: hi, smin: lo, smax: hi })
    });
}
