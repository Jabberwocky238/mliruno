//! 区域 DCE 用的活性 [`RegionLive`]

use alloc::vec::Vec;
use std::collections::HashMap;

use mlircontext::{Context, IdSet, OpId, RegionId, Traits, ValueId};
use mlircontext::{Def, StaticSingleAssignment};
use mlirformat::Dialects;

use crate::analysis::post_order;
use crate::behaviors::MemEffects;
use crate::Behaviors;

/// 已证明活着的值与 op（结果按 op 算）
#[derive(Default)]
pub(crate) struct RegionLive {
    pub(crate) values: IdSet<ValueId>,
    pub(crate) ops: IdSet<OpId>,
}

impl RegionLive {
    pub(crate) fn has(&self, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
        match ssa.value(v).def() {
            Def::Result(o, _) => self.ops.contains(&o),
            _ => self.values.contains(&v),
        }
    }

    /// 活性（同 MLIR `runRegionDCE` 的 `propagateLiveness`，求同一个最小不动点）：先假定一切都死；终结符、有副作用的 op 活；
    /// 活 op 的操作数活（结果活即定义它的 op 活）；分支传给后继的操作数，只在对应的块参数活时才算；不知道传什么的终结符的
    /// 后继块参数都活。只看各 region 从入口走得到的块（不进 `skip` 里 op 的 region）。
    /// 编译速度：原来整遍扫各 region、直到一遍下来没有新活的为止，遍数随沿回边往回传的深度涨，每遍每个 op 都再看一次；
    /// 这里用工作表，每个 op / 值只在变活时处理一次。规则单调，最小不动点唯一，活性与原来一样
    pub(crate) fn solve(ctx: &Context, dialects: &Dialects, behaviors: &Behaviors, skip: &IdSet<OpId>, ssa: &StaticSingleAssignment<'_>, regions: &[RegionId]) -> Self {
        let mut live = RegionLive::default();
        // 块参数 → 前驱分支传给它的值（块参数活了，这些值才算被活着用到）
        let mut incoming: HashMap<ValueId, Vec<ValueId>> = HashMap::new();
        let mut work: Vec<OpId> = Vec::new();
        // 活的值：结果则定义它的 op 入表；块参数则记下并把传给它的值也标活
        fn mark(ssa: &StaticSingleAssignment<'_>, live: &mut RegionLive, incoming: &HashMap<ValueId, Vec<ValueId>>, work: &mut Vec<OpId>, v: ValueId) {
            // 多数值是 op 的结果，一步就完：先看 `v` 自己，要顺着块参数往回走时才用栈（空 `Vec` 不分配；次序同原来先压 `v` 再弹）
            let mut stack: Vec<ValueId> = Vec::new();
            let mut first = Some(v);
            while let Some(v) = first.take().or_else(|| stack.pop()) {
                match ssa.value(v).def() {
                    Def::Result(o, _) => {
                        if live.ops.insert(o) {
                            work.push(o);
                        }
                    }
                    _ => {
                        if live.values.insert(v) {
                            stack.extend(incoming.get(&v).into_iter().flatten().copied());
                        }
                    }
                }
            }
        }
        // 一遍：登记要看的 op，定下一开始就活的，记下分支往后继传的值
        let mut initial: Vec<ValueId> = Vec::new();
        let mut regions_todo: Vec<RegionId> = regions.to_vec();
        while let Some(r) = regions_todo.pop() {
            let Some(&entry) = ssa.region(r).blocks().first() else { continue };
            for b in post_order(ssa, entry) {
                for o in ssa.block(b).ops() {
            let d = ssa.op(o).data();
                    if !skip.contains(&o) {
                        regions_todo.extend(d.regions().iter().copied());
                    }
                    if ctx.has_trait(d, Traits::IS_TERMINATOR) {
                        live.ops.insert(o);
                        let operands = d.operands();
                        let branch = behaviors.branch();
                        let passed = if branch.is_branch(ssa, o) { branch.all_operands(ssa, o) } else { None };
                        match passed {
                            // 分支：传给后继的那几处等块参数活了再算，其余用处现在就活
                            Some(all_vs) => {
                                let mut via: HashMap<ValueId, usize> = HashMap::new();
                                for (&s, vs) in d.successors().iter().zip(&all_vs) {
                                    let args = ssa.block(s).args();
                                    for (k, &x) in vs.iter().enumerate() {
                                        if let Some(&a) = args.get(k) {
                                            *via.entry(x).or_default() += 1;
                                            incoming.entry(a).or_default().push(x);
                                        }
                                    }
                                }
                                for &x in operands {
                                    let n = operands.iter().filter(|&&y| y == x).count();
                                    if n > via.get(&x).copied().unwrap_or(0) {
                                        initial.push(x);
                                    }
                                }
                            }
                            None => {
                                initial.extend(operands.iter().copied());
                                // 不知道传给后继什么（不是分支）：后继的块参数都活
                                if !branch.is_branch(ssa, o) {
                                    for &s in d.successors() {
                                        initial.extend(ssa.block(s).args().iter().copied());
                                    }
                                }
                            }
                        }
                    } else if !dialects.would_be_trivially_dead(ctx, ssa, o) {
                        live.ops.insert(o);
                        work.push(o);
                    }
                }
            }
        }
        for v in initial {
            mark(ssa, &mut live, &incoming, &mut work, v);
        }
        // 活 op 的操作数都活（终结符的操作数上面已按规则处理过，不进表）
        while let Some(o) = work.pop() {
            if ctx.has_trait(ssa.op(o).data(), Traits::IS_TERMINATOR) {
                continue;
            }
            for &v in ssa.op(o).operands() {
                mark(ssa, &mut live, &incoming, &mut work, v);
            }
        }
        live
    }
}
