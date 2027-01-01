//! 机器层的调用位置 [`CallSites`]，与一个值是否活过某次调用 [`AcrossCall`]。

mod after;

pub(crate) use after::{AfterCall, CallFacts};

use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, OpId, RegionId, ValueId};
use mlircontext::StaticSingleAssignment;

use crate::behaviors::Roles;

/// 各 op 在自己块里的次序、各块里调用的次序。之后只插、只删不是调用的 op 时照样能用（原有的 op 先后不变）
pub(crate) struct CallSites {
    /// 从 1 起（0 是块入口，块参数在那里定义）
    at: IdMap<OpId, u32>,
    /// 由小到大；没有调用的块不在里面
    calls: IdMap<BlockId, Vec<u32>>,
}

impl CallSites {
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, blocks: &[BlockId], roles: Roles<'_>) -> Self {
        let mut x = Self { at: IdMap::default(), calls: IdMap::default() };
        for &b in blocks {
            for (k, o) in (1..).zip(ssa.block(b).ops()) {
                x.at.insert(o, k);
                if roles.is_call(ssa, o) {
                    x.calls.entry(b).or_default().push(k);
                }
            }
        }
        x
    }

    /// 不在看过的块里为 0
    pub(crate) fn at(&self, o: OpId) -> u32 {
        self.at.get(&o).copied().unwrap_or(0)
    }

    /// 一个调用都没有
    pub(crate) fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }

    /// 块 `b` 里有调用
    pub(crate) fn any_in(&self, b: BlockId) -> bool {
        self.calls.contains_key(&b)
    }

    /// 块 `b` 里次序在 `from` 与 `to` 之间（两头都不含）有调用
    pub(crate) fn between(&self, b: BlockId, from: u32, to: u32) -> bool {
        self.calls.get(&b).is_some_and(|c| c.get(c.partition_point(|&k| k <= from)).is_some_and(|&k| k < to))
    }
}

/// 问一个值是否活过某次调用（调用之后还要用、不是调用自己的结果）：从各使用处沿前驱往回走到定义，看路上有没有调用。
/// 只走问到的值活跃的块；对整个函数求活跃集合要反复扫到不动点，长的直线代码里块数、集合大小、轮数一起涨，是立方级
pub(crate) struct AcrossCall<'s, 'a> {
    ssa: &'s StaticSingleAssignment<'a>,
    sites: CallSites,
    /// 各块最近一次是为第几个值走到的
    seen: IdMap<BlockId, u32>,
    round: u32,
    todo: Vec<BlockId>,
}

impl<'s, 'a> AcrossCall<'s, 'a> {
    pub(crate) fn new(ssa: &'s StaticSingleAssignment<'a>, region: RegionId, roles: Roles<'_>) -> Self {
        // 没有调用的块里次序不影响答案（[`CallSites::between`] 恒为否），不编号
        let calling: Vec<BlockId> = ssa.region(region).blocks().iter().copied().filter(|&b| ssa.block(b).ops().any(|o| roles.is_call(ssa, o))).collect();
        Self { ssa, sites: CallSites::new(ssa, &calling, roles), seen: IdMap::default(), round: 0, todo: Vec::new() }
    }

    pub(crate) fn contains(&mut self, v: ValueId) -> bool {
        if self.sites.calls.is_empty() {
            return false;
        }
        let ssa = self.ssa;
        let v = ssa.value(v);
        let (home, def) = (v.block(), v.defining_op().map_or(0, |o| self.sites.at(o)));
        self.round += 1;
        self.todo.clear();
        for u in v.uses() {
            let Some(b) = ssa.op(u.op).parent_block() else { continue };
            let here = home == Some(b);
            if self.sites.between(b, if here { def } else { 0 }, self.sites.at(u.op)) {
                return true;
            }
            if !here {
                self.todo.extend(ssa.block(b).preds().iter().filter_map(|p| ssa.op(p.op).parent_block()));
            }
        }
        // 走到的块：值在它的出口还活着
        while let Some(b) = self.todo.pop() {
            if self.seen.insert(b, self.round) == Some(self.round) {
                continue;
            }
            let here = home == Some(b);
            if self.sites.between(b, if here { def } else { 0 }, u32::MAX) {
                return true;
            }
            if !here {
                self.todo.extend(ssa.block(b).preds().iter().filter_map(|p| ssa.op(p.op).parent_block()));
            }
        }
        false
    }
}
