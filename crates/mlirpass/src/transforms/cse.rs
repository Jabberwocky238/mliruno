//! `cse`: common subexpression elimination (upstream `mlir/lib/Transforms/CSE.cpp`)
//!
//! An op is replaced by an equivalent one that dominates it: same op (its struct, so its
//! properties and inherent attributes), same discardable attributes, same operands (in any order
//! when it is commutative), same result types, equivalent regions. Ops free of memory effects are
//! replaced wherever the earlier one dominates; ops that only read, only by one in the same block
//! with no write in between.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use mlircontext::{BlockId, EffectKind, Error, OpId, RegionId, Registry, ValueId, SSA};
use moremath::Executor;

use crate::analysis::{effects, has_no_effect, has_only_effect, has_ssa_dominance, is_trivially_dead, may_conflict, Dominance};
use crate::pass::{Options, Pass};

/// The pass: CSE in the regions of `op`
/// `cse`
pub struct Cse;

impl<'a, O: mlirformat::Registry<'a>, X: Executor + Sync> Pass<'a, O, X> for Cse {
    const NAME: &'static str = "cse";
    const OPTIONS: &'static [&'static str] = &[];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        cse(ssa, op);
        Ok(())
    }
}

/// CSE in the regions of `op`; whether anything changed
pub fn cse<'a, O: mlirformat::Registry<'a>>(ssa: &mut SSA<'a, O>, op: OpId) -> bool {
    let dom = Dominance::new(ssa, op);
    let mut d = Driver { erase: Vec::new(), dom };
    let mut known = Known::default();
    for r in ssa.regions(op).to_vec() {
        d.region(ssa, &mut known, r);
    }
    let changed = !d.erase.is_empty();
    for o in d.erase {
        if ssa.contains(o) {
            ssa.erase(o);
        }
    }
    changed
}

/// What a candidate is filed under: its name and operands (sorted when commutative). Two ops
/// under the same key are then compared in full.
type Key = (&'static str, Vec<ValueId>);

/// The ops seen so far on the path of dominating blocks, scope by scope
#[derive(Default)]
struct Known {
    by_key: BTreeMap<Key, Vec<OpId>>,
    /// The keys added, in order
    added: Vec<Key>,
    /// Where each open scope starts in `added`
    scopes: Vec<usize>,
}

impl Known {
    fn open(&mut self) {
        self.scopes.push(self.added.len());
    }

    fn close(&mut self) {
        let n = self.scopes.pop().expect("a scope open");
        for key in self.added.drain(n..).rev() {
            if let Some(v) = self.by_key.get_mut(&key) {
                v.pop();
                if v.is_empty() {
                    self.by_key.remove(&key);
                }
            }
        }
    }

    fn push(&mut self, key: Key, op: OpId) {
        self.by_key.entry(key.clone()).or_default().push(op);
        self.added.push(key);
    }

    /// The latest op known equivalent to `op`
    fn find<O: Registry>(&self, ssa: &SSA<'_, O>, key: &Key, op: OpId) -> Option<OpId> {
        self.by_key.get(key)?.iter().rev().copied().find(|o| equivalent(ssa, *o, op))
    }
}

fn key<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> Key {
    let mut operands = ssa.operands(op).to_vec();
    if operands.len() > 1 && ssa.spec(op).traits.set.is_commutative {
        operands.sort_unstable();
    }
    (ssa.name(op), operands)
}

struct Driver {
    erase: Vec<OpId>,
    dom: Dominance,
}

impl Driver {
    /// Whether an op between `from` and `to` (same block) may write what `from` reads
    fn write_between<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, from: OpId, to: OpId) -> bool {
        let reads: Vec<_> = effects(ssa, from).unwrap_or_default().into_iter().filter(|e| e.kind == EffectKind::Read).collect();
        let mut at = ssa.next_op(from);
        while let Some(o) = at.filter(|o| *o != to) {
            match effects(ssa, o) {
                None => return true,
                Some(e) if e.iter().any(|w| w.kind == EffectKind::Write && reads.iter().any(|r| may_conflict(w, r))) => return true,
                Some(_) => {}
            }
            at = ssa.next_op(o);
        }
        false
    }

    /// `op`'s results replaced by `existing`'s. In a region without SSA dominance only the uses
    /// in ops not themselves about to be replaced are moved, and `op` goes only when unused.
    fn replace<'a, O: mlirformat::Registry<'a>>(&mut self, ssa: &mut SSA<'a, O>, known: &Known, op: OpId, existing: OpId, dominance: bool) {
        let pairs: Vec<(ValueId, ValueId)> = ssa.results(op).iter().copied().zip(ssa.results(existing).iter().copied()).collect();
        if dominance {
            for (from, to) in pairs {
                ssa.replace_all_uses(from, to);
            }
            self.erase.push(op);
        } else {
            for (from, to) in pairs {
                let uses: Vec<_> = ssa.uses(from).to_vec();
                for u in uses {
                    if known.find(ssa, &key(ssa, u.op), u.op).is_none() {
                        ssa.set_operand(u.op, u.index as usize, to);
                    }
                }
            }
            if ssa.results(op).iter().all(|r| !ssa.has_uses(*r)) {
                self.erase.push(op);
            }
        }
        // a known location wins over an unknown one
        if ssa.loc(existing).is_none_or(|l| l.as_ref() == "unknown")
            && let Some(l) = ssa.loc(op).filter(|l| l.as_ref() != "unknown").cloned()
        {
            ssa.set_loc(existing, Some(l));
        }
    }

    fn operation<'a, O: mlirformat::Registry<'a>>(&mut self, ssa: &mut SSA<'a, O>, known: &mut Known, op: OpId, dominance: bool) {
        if ssa.spec(op).traits.set.is_terminator {
            return;
        }
        if is_trivially_dead(ssa, op) {
            self.erase.push(op);
            return;
        }
        // upstream leaves ops with multi-block regions alone
        if !ssa.regions(op).iter().all(|r| ssa.blocks(*r).len() <= 1) {
            return;
        }
        let k = key(ssa, op);
        if !has_no_effect(ssa, op) {
            if !has_only_effect(ssa, op, EffectKind::Read) {
                return;
            }
            if let Some(existing) = known.find(ssa, &k, op)
                && ssa.parent_block(existing) == ssa.parent_block(op)
                && !Self::write_between(ssa, existing, op)
            {
                self.replace(ssa, known, op, existing, dominance);
                return;
            }
            known.push(k, op);
            return;
        }
        if let Some(existing) = known.find(ssa, &k, op) {
            self.replace(ssa, known, op, existing, dominance);
            return;
        }
        known.push(k, op);
    }

    fn block<'a, O: mlirformat::Registry<'a>>(&mut self, ssa: &mut SSA<'a, O>, known: &mut Known, block: BlockId, dominance: bool) {
        let ops: Vec<OpId> = ssa.block_ops(block).collect();
        for op in ops {
            if !ssa.contains(op) {
                continue;
            }
            let regions = ssa.regions(op).to_vec();
            if ssa.spec(op).traits.set.is_isolated_from_above {
                // nothing from outside can be used inside: start afresh
                let mut nested = Known::default();
                for r in regions {
                    self.region(ssa, &mut nested, r);
                }
            } else {
                for r in regions {
                    self.region(ssa, known, r);
                }
            }
            self.operation(ssa, known, op, dominance);
        }
    }

    fn region<'a, O: mlirformat::Registry<'a>>(&mut self, ssa: &mut SSA<'a, O>, known: &mut Known, region: RegionId) {
        let Some(&entry) = ssa.blocks(region).first() else { return };
        let dominance = has_ssa_dominance(ssa, region);
        if ssa.blocks(region).len() == 1 {
            known.open();
            self.block(ssa, known, entry, dominance);
            known.close();
            return;
        }
        if !dominance {
            return;
        }
        self.node(ssa, known, region, entry);
    }

    /// A block and, under it, the blocks it dominates
    fn node<'a, O: mlirformat::Registry<'a>>(&mut self, ssa: &mut SSA<'a, O>, known: &mut Known, region: RegionId, b: BlockId) {
        known.open();
        self.block(ssa, known, b, true);
        for c in self.dom.children(region, b) {
            self.node(ssa, known, region, c);
        }
        known.close();
    }
}

/// Values of the left op's regions taken for those of the right one's
#[derive(Default)]
struct Equivalence {
    values: BTreeMap<ValueId, ValueId>,
}

impl Equivalence {
    fn check(&self, l: ValueId, r: ValueId) -> bool {
        l == r || self.values.get(&l) == Some(&r)
    }

    fn check_commutative(&self, l: &[ValueId], r: &[ValueId]) -> bool {
        if l.len() != r.len() {
            return false;
        }
        if l.iter().zip(r).all(|(a, b)| self.check(*a, *b)) {
            return true;
        }
        let (mut ls, mut rs) = (l.to_vec(), r.to_vec());
        ls.sort_unstable();
        rs.sort_unstable();
        ls.iter().zip(&rs).all(|(a, b)| self.check(*a, *b))
    }
}

/// Whether `l` and `r` compute the same (upstream `OperationEquivalence::isEquivalentTo`)
pub fn equivalent<O: Registry>(ssa: &SSA<'_, O>, l: OpId, r: OpId) -> bool {
    equivalent_in(ssa, l, r, &mut Equivalence::default())
}

fn equivalent_in<O: Registry>(ssa: &SSA<'_, O>, l: OpId, r: OpId, eq: &mut Equivalence) -> bool {
    if l == r {
        return true;
    }
    if ssa.op(l) != ssa.op(r)
        || ssa.attrs(l) != ssa.attrs(r)
        || ssa.regions(l).len() != ssa.regions(r).len()
        || ssa.successors(l).len() != ssa.successors(r).len()
        || ssa.operands(l).len() != ssa.operands(r).len()
        || ssa.results(l).len() != ssa.results(r).len()
    {
        return false;
    }
    let (a, b) = (ssa.operands(l), ssa.operands(r));
    if ssa.spec(l).traits.set.is_commutative {
        if !eq.check_commutative(a, b) {
            return false;
        }
    } else if !a.iter().zip(b).all(|(x, y)| x == y || (ssa.value_type(*x) == ssa.value_type(*y) && eq.check(*x, *y))) {
        return false;
    }
    for (x, y) in ssa.results(l).iter().zip(ssa.results(r)) {
        if ssa.value_type(*x) != ssa.value_type(*y) {
            return false;
        }
        eq.values.insert(*x, *y);
    }
    let (lr, rr) = (ssa.regions(l).to_vec(), ssa.regions(r).to_vec());
    lr.iter().zip(&rr).all(|(x, y)| regions_equivalent(ssa, *x, *y, eq))
}

fn regions_equivalent<O: Registry>(ssa: &SSA<'_, O>, l: RegionId, r: RegionId, eq: &mut Equivalence) -> bool {
    let mut blocks: BTreeMap<BlockId, BlockId> = BTreeMap::new();
    let (lb, rb) = (ssa.blocks(l), ssa.blocks(r));
    if lb.len() != rb.len() {
        return false;
    }
    for (x, y) in lb.iter().zip(rb) {
        let (ax, ay) = (ssa.args(*x), ssa.args(*y));
        if ax.len() != ay.len() || *blocks.entry(*x).or_insert(*y) != *y {
            return false;
        }
        for (p, q) in ax.iter().zip(ay) {
            if ssa.value_type(*p) != ssa.value_type(*q) {
                return false;
            }
            eq.values.insert(*p, *q);
        }
        if ssa.block_len(*x) != ssa.block_len(*y) {
            return false;
        }
        for (o, p) in ssa.block_ops(*x).zip(ssa.block_ops(*y)) {
            if !equivalent_in(ssa, o, p, eq) {
                return false;
            }
            for (s, t) in ssa.successors(o).iter().zip(ssa.successors(p)) {
                if *blocks.entry(*s).or_insert(*t) != *t {
                    return false;
                }
            }
        }
    }
    true
}
