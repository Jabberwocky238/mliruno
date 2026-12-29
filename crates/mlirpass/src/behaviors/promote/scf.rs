//! scf 方言的可提升区域（MLIR `SCF/IR/MemorySlot.cpp` 的 `PromotableRegionOpInterface` 实现）。
//!
//! 子 region 里写了槽时（`has_stores`）：带循环的 op 在入口加一个迭代参数（`scf.for` 的 `iter_args`、`scf.while`
//! 的两个 region 各加一个块参数），各 region 出口的 yield 补上出口处的值，op 多一个结果作为之后槽里的值。
//! `scf.forall` / `scf.parallel` / `scf.reduce` 里不能写，只能读。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, Op, OpId, Operation, Part, RegionId, Ty, TypeData, ValueId};
use mlirformat::dialects::scf;
use mlircontext::{At, StaticSingleAssignment};

use super::PromotableRegion;

/// 块的终结符最后一组操作数末尾补上出口处的值（没记的块用 `default`；上游 `memoryslot::updateTerminator`）
fn update_terminator(ssa: &mut StaticSingleAssignment<'_>, b: BlockId, default: ValueId, at_end: &BTreeMap<BlockId, ValueId>) {
    let Some(t) = ssa.block(b).last_op() else { return };
    let v = at_end.get(&b).copied().unwrap_or(default);
    let groups = ssa.op(t).group_sizes(Part::Operands).len();
    if groups == 0 {
        return;
    }
    let mut vs = ssa.op(t).operand_group(groups - 1).to_vec();
    vs.push(v);
    ssa.op_mut(t).set_operand_group(groups - 1, &vs);
}

/// 换成多了结果的同名 op（`name` / `st` 是新 op 的），各 region 的内容挪过去，旧结果换成新结果的前几个；给出新 op 的最后一个结果
/// （上游 `memoryslot::replaceWithNewResults`）
fn replace_with_results<'a>(ssa: &mut StaticSingleAssignment<'_>, old: OpId, name: String, mut st: Operation) -> ValueId {
    st.kind = ssa.op(old).data().kind();
    let new = ssa.create(name, st);
    ssa.op_mut(new).insert(At::Before(old));
    let (from, to) = (ssa.op(old).regions().to_vec(), ssa.op(new).regions().to_vec());
    for (a, b) in from.into_iter().zip(to) {
        ssa.region_mut(a).splice(b, 0);
    }
    let olds = ssa.op(old).results().to_vec();
    let news = ssa.op(new).results().to_vec();
    for (&a, &b) in olds.iter().zip(&news) {
        ssa.value_mut(a).replace_all_uses(b);
    }
    ssa.op_mut(old).erase();
    *news.last().expect("新 op 多了一个结果")
}

fn last_block(ssa: &StaticSingleAssignment<'_>, r: RegionId) -> Option<BlockId> {
    ssa.region(r).blocks().last().copied()
}

impl<'a> PromotableRegion<'a> for scf::ExecuteRegion {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        vec![(self.region, reaching)]
    }

    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        for b in ssa.region(self.region).blocks().to_vec() {
            if ssa.block(b).last_op().is_some_and(|t| ssa.op(t).is::<scf::YieldOp>()) {
                update_terminator(ssa, b, reaching, at_end);
            }
        }
        let mut x = self.clone();
        x.result.push(ssa.cfg().interners().legacy_ty(elem));
        replace_with_results(ssa, op, String::from("scf.execute_region"), x.state(ssa.cfg().interners()))
    }
}

impl<'a> PromotableRegion<'a> for scf::For {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)> {
        if !has_stores {
            return vec![(self.region, reaching)];
        }
        let mut x = self.clone();
        x.init_args.push(reaching);
        let _ = ssa.op_mut(op).update(&x);
        let Some(&body) = ssa.region(self.region).blocks().first() else { return Vec::new() };
        let h_ty = ssa.cfg().interners().legacy_ty(&elem);
        let arg = ssa.block_mut(body).add_arg(h_ty, None);
        vec![(self.region, arg)]
    }

    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        let Some(x) = ssa.op(op).get::<scf::For>() else { return reaching };
        if let Some(&body) = ssa.region(x.region).blocks().first() {
            update_terminator(ssa, body, reaching, at_end);
        }
        let mut x = x;
        x.results.push(ssa.cfg().interners().legacy_ty(elem));
        replace_with_results(ssa, op, String::from("scf.for"), x.state(ssa.cfg().interners()))
    }
}

impl<'a> PromotableRegion<'a> for scf::If {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        vec![(self.then_region, reaching), (self.else_region, reaching)]
    }

    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        if let Some(b) = last_block(ssa, self.then_region) {
            update_terminator(ssa, b, reaching, at_end);
        }
        if ssa.region(self.else_region).blocks().len() == 1 {
            let b = ssa.region(self.else_region).blocks()[0];
            update_terminator(ssa, b, reaching, at_end);
        } else {
            let b = ssa.region_mut(self.else_region).add_block();
            let y = scf::YieldOp { results: vec![reaching], ..Default::default() };
            let o = ssa.create(String::from("scf.yield"), y.state(ssa.cfg().interners()));
            ssa.op_mut(o).insert(At::End(b));
        }
        let mut x = self.clone();
        x.results.push(ssa.cfg().interners().legacy_ty(elem));
        replace_with_results(ssa, op, String::from("scf.if"), x.state(ssa.cfg().interners()))
    }
}

impl<'a> PromotableRegion<'a> for scf::IndexSwitch {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        let mut out = vec![(self.default_region, reaching)];
        out.extend(self.case_regions.iter().map(|&r| (r, reaching)));
        out
    }

    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        for r in core::iter::once(self.default_region).chain(self.case_regions.iter().copied()) {
            if let Some(b) = last_block(ssa, r) {
                update_terminator(ssa, b, reaching, at_end);
            }
        }
        let mut x = self.clone();
        x.results.push(ssa.cfg().interners().legacy_ty(elem));
        replace_with_results(ssa, op, String::from("scf.index_switch"), x.state(ssa.cfg().interners()))
    }
}

impl<'a> PromotableRegion<'a> for scf::While {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn setup(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool) -> Vec<(RegionId, ValueId)> {
        if !has_stores {
            return vec![(self.before, reaching), (self.after, reaching)];
        }
        let mut x = self.clone();
        x.inits.push(reaching);
        let _ = ssa.op_mut(op).update(&x);
        let mut out = Vec::new();
        for r in [self.before, self.after] {
            let Some(&entry) = ssa.region(r).blocks().first() else { continue };
            let h_ty = ssa.cfg().interners().legacy_ty(&elem);
            let arg = ssa.block_mut(entry).add_arg(h_ty, None);
            out.push((r, arg));
        }
        out
    }

    fn finalize(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, elem: Ty, reaching: ValueId, has_stores: bool, at_end: &BTreeMap<BlockId, ValueId>) -> ValueId {
        if !has_stores {
            return reaching;
        }
        let Some(x) = ssa.op(op).get::<scf::While>() else { return reaching };
        for r in [x.before, x.after] {
            let Some(&entry) = ssa.region(r).blocks().first() else { continue };
            let Some(&arg) = ssa.block(entry).args().last() else { continue };
            if let Some(b) = last_block(ssa, r) {
                update_terminator(ssa, b, arg, at_end);
            }
        }
        let mut x = x;
        x.results.push(ssa.cfg().interners().legacy_ty(elem));
        replace_with_results(ssa, op, String::from("scf.while"), x.state(ssa.cfg().interners()))
    }
}

impl<'a> PromotableRegion<'a> for scf::ForallOp {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, has_stores: bool) -> bool {
        !has_stores
    }

    fn setup(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        ssa.op(op).regions().iter().map(|&r| (r, reaching)).collect()
    }

    fn finalize(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, ValueId>) -> ValueId {
        reaching
    }
}

impl<'a> PromotableRegion<'a> for scf::ParallelOp {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, has_stores: bool) -> bool {
        !has_stores
    }

    fn setup(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        vec![(self.region, reaching)]
    }

    fn finalize(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, ValueId>) -> ValueId {
        reaching
    }
}

impl<'a> PromotableRegion<'a> for scf::ReduceOp {
    fn promotable(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: RegionId, has_stores: bool) -> bool {
        !has_stores
    }

    fn setup(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool) -> Vec<(RegionId, ValueId)> {
        self.reductions.iter().map(|&r| (r, reaching)).collect()
    }

    fn finalize(&self, _: &mut StaticSingleAssignment<'_>, _: OpId, _: Ty, reaching: ValueId, _: bool, _: &BTreeMap<BlockId, ValueId>) -> ValueId {
        reaching
    }
}
