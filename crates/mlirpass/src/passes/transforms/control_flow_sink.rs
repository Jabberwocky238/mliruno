//! `ControlFlowSink`（`control-flow-sink`）：把只在某个 region 里用到的无副作用 op 下沉进这个 region（上游
//! `ControlFlowSink.cpp` 与 `ControlFlowSinkUtils.cpp`）。
//!
//! - 只看每执行一次 op、各 region 至多执行一次的 region 分支 op（`scf.if`、`scf.index_switch`，见
//!   `RegionBranch::regions_at_most_once`）：下沉不会让 op 多执行。
//! - region 顶层 op 的操作数由 region 外的 op 定义、这个 op 的全部使用都在 region 入口块支配的块里、且它没有内存副作用时，
//!   把它移到 region 入口块开头；移进来的 op 再看它自己的操作数（深度优先，同上游）。

use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{OpId, RegionId};
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::BlockDominance;
use crate::behaviors::MemEffects;
use crate::{Pass, PassError, PassRewriter};

/// `control-flow-sink`
#[derive(Default)]
pub struct ControlFlowSink;

impl ControlFlowSink {
    pub fn new() -> Self {
        Self
    }

    /// 上游 `Sinker::sinkRegion`
    fn sink_region(&self, rw: &mut PassRewriter<'_, '_>, region: RegionId) {
        let ssa = rw.ssa();
        let Some(&entry) = ssa.region(region).blocks().first() else { return };
        let mut stack: Vec<OpId> = ssa.region(region).blocks().iter().flat_map(|&b| ssa.block(b).ops()).collect();
        while let Some(user) = stack.pop() {
            for v in rw.ssa().op(user).operands().to_vec() {
                let ssa = rw.ssa();
                let Some(def) = ssa.value(v).defining_op() else { continue };
                if ssa.op(def).parent_block().and_then(|b| ssa.block(b).parent()) == Some(region) {
                    continue;
                }
                if self.users_dominated(rw.ssa(), def, entry) && rw.dialects().is_free(rw.ctx(), rw.ssa(), def) {
                    rw.move_to(def, At::Start(entry));
                    stack.push(def);
                }
            }
        }
    }

    /// 上游 `allUsersDominatedBy`：`def` 的每个使用所在的块都被 `entry` 支配
    fn users_dominated(&self, ssa: &StaticSingleAssignment<'_>, def: OpId, entry: mlircontext::BlockId) -> bool {
        let dom = BlockDominance::new(ssa);
        ssa.op(def).results().iter().flat_map(|&r| ssa.value(r).uses()).all(|u| ssa.op(u.op).parent_block().is_some_and(|b| dom.dominates(entry, b)))
    }
}

impl<E: Executor + Sync> Pass<E> for ControlFlowSink {
    fn name(&self) -> &str {
        "control-flow-sink"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        // 上游 walk 是后序
        for op in rw.ssa().op(root).postorder() {
            if !rw.behaviors().region().regions_at_most_once(rw.ssa(), op) {
                continue;
            }
            for r in rw.ssa().op(op).regions().to_vec() {
                self.sink_region(rw, r);
            }
        }
        Ok(())
    }
}
