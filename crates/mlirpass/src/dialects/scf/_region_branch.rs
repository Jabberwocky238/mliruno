//! What scf's region branch ops are to the region branch patterns (upstream `SCF.cpp`'s
//! `populateRegionBranchOpInterface{Canonicalization,Inlining}Pattern` calls): each made again
//! without some results, `scf.for`'s induction variable its lower bound when inlined,
//! `scf.execute_region` inlined unless `no_inline`.

use alloc::vec::Vec;
use mlircontext::{OpId, Type, ValueId, SSA};
use mlirformat::scf;

use super::_canonicalize::ScfRegistry;
use crate::region_branch::RegionBranchCanonicalize;
use crate::rewrite::Rewriter;

/// The types of the results of `op` but those `dead`
fn kept_types<'a, O: ScfRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, dead: &[usize]) -> Vec<Type<'a>> {
    ssa.results(op).iter().enumerate().filter(|(i, _)| !dead.contains(i)).map(|(_, v)| ssa.value_type(*v).clone()).collect()
}

/// The regions of `op` moved into `new`, the uses of its results kept taken by `new`'s, `op`
/// erased
fn take_over<'a, O: ScfRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: OpId, dead: &[usize]) -> OpId {
    for i in 0..rw.ssa().regions(op).len() {
        let (from, into) = (rw.ssa().region(op, i), rw.ssa().region(new, i));
        rw.inline_region(from, into, 0);
    }
    let old: Vec<ValueId> = rw.ssa().results(op).iter().enumerate().filter(|(i, _)| !dead.contains(i)).map(|(_, v)| *v).collect();
    let made = rw.ssa().results(new).to_vec();
    for (o, n) in old.into_iter().zip(made) {
        rw.replace_all_uses(o, n);
    }
    rw.erase_op(op);
    new
}

impl<'a, O: ScfRegistry<'a>> RegionBranchCanonicalize<'a, O> for scf::For<'a> {
    fn without_results(rw: &mut Rewriter<'_, 'a, O>, op: OpId, dead: &[usize]) -> OpId {
        let ssa = rw.ssa();
        let x = ssa.get::<scf::For<'a>>(op).cloned().unwrap_or_default();
        let (attrs, loc) = (ssa.attrs(op).to_vec(), ssa.loc(op).cloned());
        let lower_bound = scf::For::lower_bound(ssa, op);
        let parts = scf::ForParts {
            lower_bound,
            upper_bound: scf::For::upper_bound(ssa, op),
            step: scf::For::step(ssa, op),
            init_args: scf::For::init_args(ssa, op).to_vec(),
            region: ssa.region(op, 0),
            lower_bound_ty: ssa.value_type(lower_bound).clone(),
            results: kept_types(ssa, op, dead),
        };
        rw.set_before(op);
        let new = rw.create(x, scf::For::state(parts, attrs, loc));
        take_over(rw, op, new, dead)
    }

    /// Its induction variable, the one value the region dataflow does not model: its lower bound
    fn non_successor_input(ssa: &SSA<'a, O>, op: OpId, value: ValueId) -> Option<ValueId> {
        let block = ssa.blocks(ssa.region(op, 0)).first()?;
        (ssa.args(*block).first() == Some(&value)).then(|| scf::For::lower_bound(ssa, op))
    }
}

impl<'a, O: ScfRegistry<'a>> RegionBranchCanonicalize<'a, O> for scf::While<'a> {
    fn without_results(rw: &mut Rewriter<'_, 'a, O>, op: OpId, dead: &[usize]) -> OpId {
        let ssa = rw.ssa();
        let x = ssa.get::<scf::While<'a>>(op).cloned().unwrap_or_default();
        let (attrs, loc) = (ssa.attrs(op).to_vec(), ssa.loc(op).cloned());
        let inits = scf::While::inits(ssa, op).to_vec();
        let parts = scf::WhileParts { inits_ty: inits.iter().map(|v| ssa.value_type(*v).clone()).collect(), inits, before: ssa.region(op, 0), after: ssa.region(op, 1), results: kept_types(ssa, op, dead) };
        rw.set_before(op);
        let new = rw.create(x, scf::While::state(parts, attrs, loc));
        take_over(rw, op, new, dead)
    }
}

impl<'a, O: ScfRegistry<'a>> RegionBranchCanonicalize<'a, O> for scf::If<'a> {
    fn without_results(rw: &mut Rewriter<'_, 'a, O>, op: OpId, dead: &[usize]) -> OpId {
        let ssa = rw.ssa();
        let x = ssa.get::<scf::If<'a>>(op).cloned().unwrap_or_default();
        let (attrs, loc) = (ssa.attrs(op).to_vec(), ssa.loc(op).cloned());
        let condition = scf::If::condition(ssa, op);
        let parts = scf::IfParts { condition, then_region: ssa.region(op, 0), else_region: ssa.region(op, 1), condition_ty: ssa.value_type(condition).clone(), results: kept_types(ssa, op, dead) };
        rw.set_before(op);
        let new = rw.create(x, scf::If::state(parts, attrs, loc));
        take_over(rw, op, new, dead)
    }
}

impl<'a, O: ScfRegistry<'a>> RegionBranchCanonicalize<'a, O> for scf::IndexSwitch<'a> {
    fn without_results(rw: &mut Rewriter<'_, 'a, O>, op: OpId, dead: &[usize]) -> OpId {
        let ssa = rw.ssa();
        let x = ssa.get::<scf::IndexSwitch<'a>>(op).cloned().unwrap_or_default();
        let (attrs, loc) = (ssa.attrs(op).to_vec(), ssa.loc(op).cloned());
        let arg = scf::IndexSwitch::arg(ssa, op);
        let parts = scf::IndexSwitchParts { arg, default_region: ssa.region(op, 0), case_regions: ssa.regions(op)[1..].to_vec(), arg_ty: ssa.value_type(arg).clone(), results: kept_types(ssa, op, dead) };
        rw.set_before(op);
        let new = rw.create(x, scf::IndexSwitch::state(parts, attrs, loc));
        take_over(rw, op, new, dead)
    }
}

impl<'a, O: ScfRegistry<'a>> RegionBranchCanonicalize<'a, O> for scf::ExecuteRegion<'a> {
    fn without_results(rw: &mut Rewriter<'_, 'a, O>, op: OpId, dead: &[usize]) -> OpId {
        let ssa = rw.ssa();
        let x = ssa.get::<scf::ExecuteRegion<'a>>(op).cloned().unwrap_or_default();
        let (attrs, loc) = (ssa.attrs(op).to_vec(), ssa.loc(op).cloned());
        let parts = scf::ExecuteRegionParts { region: ssa.region(op, 0), result: kept_types(ssa, op, dead) };
        rw.set_before(op);
        let new = rw.create(x, scf::ExecuteRegion::state(parts, attrs, loc));
        take_over(rw, op, new, dead)
    }

    /// Not where it is `no_inline`
    fn inlinable(ssa: &SSA<'a, O>, op: OpId) -> bool {
        ssa.get::<scf::ExecuteRegion<'a>>(op).is_some_and(|x| !x.no_inline)
    }
}
