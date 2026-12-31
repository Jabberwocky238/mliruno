//! 把一组值的定义（连同它们依赖的纯 op）挪到某个 op 之前，使其在那里可用（MLIR `RegionUtils.cpp` 的
//! `moveValueDefinitions`）。

use alloc::vec::Vec;

use mlircontext::{Def, OpId, ValueId};

use crate::RuleRewriter;

/// 挪动值定义的规划：只查不改
pub(super) struct DefinitionMover<'r, 's, 'a> {
    pub(super) rw: &'r mut RuleRewriter<'s, 'a>,
}

impl DefinitionMover<'_, '_, '_> {
    /// 值 `v` 严格支配 op `p`：结果的定义 op 在 `p` 前且不包住 `p`；块参数所在块支配 `p` 所在块
    fn value_dominates(&mut self, v: ValueId, p: OpId) -> bool {
        let ssa = self.rw.ssa();
        match ssa.value(v).def() {
            Def::Result(d, _) => !ssa.op(p).ancestors().any(|x| x == d) && self.rw.op_properly_dominates(d, p),
            Def::Arg(b, _) => ssa.op(p).parent_block().is_some_and(|pb| self.rw.block_dominates(b, pb)),
            Def::Forward(_) => false,
        }
    }

    /// 要挪到 `at` 之前的 op（按程序先后）；挪不了（块参数、有副作用的 op、`at` 自己在其中等）为 `None`
    pub(super) fn plan(&mut self, values: &[ValueId], at: OpId) -> Option<Vec<OpId>> {
        let at_block = self.rw.ssa().op(at).parent_block()?;
        let mut work: Vec<OpId> = Vec::new();
        for &v in values {
            if self.value_dominates(v, at) {
                continue;
            }
            let Def::Result(d, _) = self.rw.ssa().value(v).def() else { return None };
            let home = self.rw.ssa().op(d).parent_block()?;
            if !self.rw.block_dominates(at_block, home) {
                return None;
            }
            work.push(d);
        }
        // 反向切片：不支配 `at` 的定义 op 都要一起挪，且必须是纯的
        let mut slice: Vec<OpId> = Vec::new();
        while let Some(o) = work.pop() {
            if slice.contains(&o) || self.rw.op_properly_dominates(o, at) {
                continue;
            }
            let ssa = self.rw.ssa();
            if !self.rw.behaviors().speculation().pure(self.rw.ctx(), self.rw.dialects(), ssa, o) {
                return None;
            }
            slice.push(o);
            // 操作数，包括 region 里用到的外面的值
            let mut used: Vec<ValueId> = ssa.op(o).operands().to_vec();
            for inner in ssa.op(o).preorder() {
                used.extend(ssa.op(inner).operands().iter().copied().filter(|&x| ssa.value(x).defining_op().is_none_or(|d| !ssa.op(d).ancestors().any(|p| p == o) && d != o)));
            }
            for x in used {
                if let Def::Result(d, _) = ssa.value(x).def()
                    && d != o
                {
                    work.push(d);
                }
            }
        }
        if slice.contains(&at) {
            return None;
        }
        // 切片里用到的块参数要支配 `at`
        for &o in &slice {
            for x in self.rw.ssa().op(o).operands().to_vec() {
                if let Def::Arg(..) = self.rw.ssa().value(x).def()
                    && !self.value_dominates(x, at)
                {
                    return None;
                }
            }
        }
        // 按程序先后排（上游 `topologicalSort`）
        let ssa = self.rw.ssa();
        let order: Vec<OpId> = ssa.op(at).ancestors().last().map(|top| ssa.op(top).preorder().collect()).unwrap_or_default();
        slice.sort_by_key(|o| order.iter().position(|x| x == o).unwrap_or(usize::MAX));
        Some(slice)
    }
}
