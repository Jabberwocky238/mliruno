//! scf 方言的可提升区域（MLIR `SCF/IR/MemorySlot.cpp` 的 `PromotableRegionOpInterface` 实现）。
//!
//! 子 region 里写了槽时（`has_stores`）：带循环的 op 在入口加一个迭代参数（`scf.for` 的 `iter_args`、`scf.while`
//! 的两个 region 各加一个块参数），各 region 出口的 yield 补上出口处的值，op 多一个结果作为之后槽里的值。
//! `scf.forall` / `scf.parallel` / `scf.reduce` 里不能写，只能读。

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, Op, OpId, Part, RegionId, Ty, ValueId};
use mlirformat::dialects::scf;
use mlircontext::{At, StaticSingleAssignment};

use super::{PromotableRegion, RuleRewriter};

/// 块的终结符最后一组操作数末尾补上出口处的值（没记的块用 `default`；上游 `memoryslot::updateTerminator`）
fn update_terminator(rw: &mut RuleRewriter<'_, '_>, b: BlockId, default: ValueId, at_end: &BTreeMap<BlockId, ValueId>) {
    let Some(t) = rw.ssa().block(b).last_op() else { return };
    let v = at_end.get(&b).copied().unwrap_or(default);
    let groups = rw.ssa().op(t).data().group_sizes(Part::Operands).len();
    if groups == 0 {
        return;
    }
    let mut vs = rw.ssa().op(t).data().operand_group(groups - 1).to_vec();
    vs.push(v);
    rw.set_operand_group(t, groups - 1, &vs);
}

/// 换成多了结果的同名 op `x`，各 region 的内容挪过去，旧结果换成新结果的前几个；给出新 op 的最后一个结果
/// （上游 `memoryslot::replaceWithNewResults`）
fn replace_with_results<T: Op>(rw: &mut RuleRewriter<'_, '_>, old: OpId, x: &T) -> ValueId {
    let new = rw.create(x, old);
    let (from, to) = (rw.ssa().op(old).regions().to_vec(), rw.ssa().op(new).regions().to_vec());
    for (a, b) in from.into_iter().zip(to) {
        rw.splice_region(a, b, 0);
    }
    let olds = rw.ssa().op(old).results().to_vec();
    let news = rw.ssa().op(new).results().to_vec();
    for (&a, &b) in olds.iter().zip(&news) {
        rw.replace_all_uses(a, b);
    }
    rw.erase(old);
    *news.last().expect("新 op 多了一个结果")
}

fn last_block(ssa: &StaticSingleAssignment<'_>, r: RegionId) -> Option<BlockId> {
    ssa.region(r).blocks().last().copied()
}

impl<'a> PromotableRegion<'a> for scf::ExecuteRegion {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        vec![(self.region, reaching)]
    }

    fn finalize(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        for b in rw.ssa().region(self.region).blocks().to_vec() {
            if rw.ssa().block(b).last_op().is_some_and(|t| rw.ssa().op(t).is::<scf::YieldOp>()) {
                update_terminator(rw, b, reaching, at_end);
            }
        }
        let mut x = self.clone();
        x.result.push(elem);
        replace_with_results(rw, op, &x)
    }
}

impl<'a> PromotableRegion<'a> for scf::For {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)> {
        if !has_stores {
            return vec![(self.region, reaching)];
        }
        let mut x = self.clone();
        x.init_args.push(reaching);
        rw.update(op, &x);
        let Some(&body) = rw.ssa().region(self.region).blocks().first() else { return Vec::new() };
        let arg = rw.add_arg(body, elem);
        vec![(self.region, arg)]
    }

    fn finalize(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        let Some(x) = rw.ssa().op(op).get::<scf::For>() else { return reaching };
        if let Some(&body) = rw.ssa().region(x.region).blocks().first() {
            update_terminator(rw, body, reaching, at_end);
        }
        let mut x = x;
        x.results.push(elem);
        replace_with_results(rw, op, &x)
    }
}

impl<'a> PromotableRegion<'a> for scf::If {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        vec![(self.then_region, reaching), (self.else_region, reaching)]
    }

    fn finalize(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        if let Some(b) = last_block(rw.ssa(), self.then_region) {
            update_terminator(rw, b, reaching, at_end);
        }
        if rw.ssa().region(self.else_region).blocks().len() == 1 {
            let b = rw.ssa().region(self.else_region).blocks()[0];
            update_terminator(rw, b, reaching, at_end);
        } else {
            let b = rw.add_block(self.else_region);
            rw.create_at(&scf::YieldOp { results: vec![reaching], ..Default::default() }, At::End(b));
        }
        let mut x = self.clone();
        x.results.push(elem);
        replace_with_results(rw, op, &x)
    }
}

impl<'a> PromotableRegion<'a> for scf::IndexSwitch {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        let mut out = vec![(self.default_region, reaching)];
        out.extend(self.case_regions.iter().map(|&r| (r, reaching)));
        out
    }

    fn finalize(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        for r in core::iter::once(self.default_region).chain(self.case_regions.iter().copied()) {
            if let Some(b) = last_block(rw.ssa(), r) {
                update_terminator(rw, b, reaching, at_end);
            }
        }
        let mut x = self.clone();
        x.results.push(elem);
        replace_with_results(rw, op, &x)
    }
}

impl<'a> PromotableRegion<'a> for scf::While {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)> {
        if !has_stores {
            return vec![(self.before, reaching), (self.after, reaching)];
        }
        let mut x = self.clone();
        x.inits.push(reaching);
        rw.update(op, &x);
        let mut out = Vec::new();
        for r in [self.before, self.after] {
            let Some(&entry) = rw.ssa().region(r).blocks().first() else { continue };
            let arg = rw.add_arg(entry, elem);
            out.push((r, arg));
        }
        out
    }

    fn finalize(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        let Some(x) = rw.ssa().op(op).get::<scf::While>() else { return reaching };
        for r in [x.before, x.after] {
            let Some(&entry) = rw.ssa().region(r).blocks().first() else { continue };
            let Some(&arg) = rw.ssa().block(entry).args().last() else { continue };
            if let Some(b) = last_block(rw.ssa(), r) {
                update_terminator(rw, b, arg, at_end);
            }
        }
        let mut x = x;
        x.results.push(elem);
        replace_with_results(rw, op, &x)
    }
}

impl<'a> PromotableRegion<'a> for scf::ForallOp {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, has_stores: bool) -> bool {
        !has_stores
    }

    fn setup(&self, rw: &mut RuleRewriter<'_, '_>, op: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        rw.ssa().op(op).regions().iter().map(|&r| (r, reaching)).collect()
    }

    fn finalize(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, ValueId>) -> ValueId {
        reaching
    }
}

impl<'a> PromotableRegion<'a> for scf::ParallelOp {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, has_stores: bool) -> bool {
        !has_stores
    }

    fn setup(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        vec![(self.region, reaching)]
    }

    fn finalize(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, ValueId>) -> ValueId {
        reaching
    }
}

impl<'a> PromotableRegion<'a> for scf::ReduceOp {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, has_stores: bool) -> bool {
        !has_stores
    }

    fn setup(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        self.reductions.iter().map(|&r| (r, reaching)).collect()
    }

    fn finalize(&self, _: &mut RuleRewriter<'_, '_>, _: OpId, _: Ty, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, ValueId>) -> ValueId {
        reaching
    }
}
