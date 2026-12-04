//! `IntegerRangeAnalysis` (Analysis/DataFlow/IntegerRangeAnalysis.cpp), with the dead code
//! analysis it runs beside: the integer range each value of an op's regions is known to be in,
//! from what `InferIntRangeInterface` says of the ops making them

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use mlirformat::interfaces::control_flow_interfaces::{BranchOpInterface, RegionBranchOpInterface};
use mlirformat::interfaces::infer_int_range_interface::InferIntRangeInterface;
use mlirformat::interfaces::types::{ConstantIntRanges, IntegerValueRange, Point, Succ};
use mlirformat::{ApInt, Attribute, Trait, Type};

use crate::{BlockId, Body, BodyCx, OpId, ValueId};

/// What `ConstantIntRanges` (Interfaces/Utils/InferIntRangeCommon) does with ranges
pub struct Ranges;

impl Ranges {
    /// How wide the ranges of a value of `ty` are (`getStorageBitwidth`): its element's width,
    /// 64 of `index`, 0 of what is not an integer
    pub fn width(ty: &Type<'_>) -> u32 {
        match ty.element_type() {
            Type::Index => 64,
            Type::Integer { width, .. } => *width,
            _ => 0,
        }
    }

    /// Any value of `width` bits (`getMaxRange`)
    pub fn max(width: u32) -> ConstantIntRanges {
        ConstantIntRanges { umin: ApInt::zero(width), umax: ApInt::all_ones(width), smin: ApInt::signed_min(width), smax: ApInt::signed_max(width) }
    }

    /// Any value of a value of `ty`, nothing where it is not an integer
    pub fn max_of(ty: &Type<'_>) -> IntegerValueRange {
        match Self::width(ty) {
            0 => IntegerValueRange(None),
            w => IntegerValueRange(Some(Self::max(w))),
        }
    }

    /// The value `v` alone (`ConstantIntRanges::constant`)
    pub fn constant(v: ApInt) -> ConstantIntRanges {
        ConstantIntRanges { umin: v, umax: v, smin: v, smax: v }
    }

    /// Between `umin` and `umax` unsigned, as signed what that is (`fromUnsigned`)
    pub fn from_unsigned(umin: ApInt, umax: ApInt) -> ConstantIntRanges {
        let w = umin.width;
        let (smin, smax) = if umin.is_negative() == umax.is_negative() {
            (if umin.scmp(umax).is_lt() { umin } else { umax }, if umin.scmp(umax).is_gt() { umin } else { umax })
        } else {
            (ApInt::signed_min(w), ApInt::signed_max(w))
        };
        ConstantIntRanges { umin, umax, smin, smax }
    }

    /// Between `smin` and `smax` signed, as unsigned what that is (`fromSigned`)
    pub fn from_signed(smin: ApInt, smax: ApInt) -> ConstantIntRanges {
        let w = smin.width;
        let (umin, umax) = if smin.is_negative() == smax.is_negative() {
            (if smin.ucmp(smax).is_lt() { smin } else { smax }, if smin.ucmp(smax).is_gt() { smin } else { smax })
        } else {
            (ApInt::zero(w), ApInt::all_ones(w))
        };
        ConstantIntRanges { umin, umax, smin, smax }
    }

    /// `[umin, umax]` of `index` (`getIndexRange` of GPU's InferIntRangeInterfaceImpls)
    pub fn index(umin: u64, umax: u64) -> ConstantIntRanges {
        Self::from_unsigned(ApInt::from_bits(64, umin as u128), ApInt::from_bits(64, umax as u128))
    }

    /// What is in either (`rangeUnion`)
    pub fn union(a: &ConstantIntRanges, b: &ConstantIntRanges) -> ConstantIntRanges {
        let umin = if a.umin.ucmp(b.umin).is_lt() { a.umin } else { b.umin };
        let umax = if a.umax.ucmp(b.umax).is_gt() { a.umax } else { b.umax };
        let smin = if a.smin.scmp(b.smin).is_lt() { a.smin } else { b.smin };
        let smax = if a.smax.scmp(b.smax).is_gt() { a.smax } else { b.smax };
        ConstantIntRanges { umin, umax, smin, smax }
    }

    /// What is in both (`intersection`)
    pub fn intersection(a: &ConstantIntRanges, b: &ConstantIntRanges) -> ConstantIntRanges {
        let umin = if a.umin.ucmp(b.umin).is_gt() { a.umin } else { b.umin };
        let umax = if a.umax.ucmp(b.umax).is_lt() { a.umax } else { b.umax };
        let smin = if a.smin.scmp(b.smin).is_gt() { a.smin } else { b.smin };
        let smax = if a.smax.scmp(b.smax).is_lt() { a.smax } else { b.smax };
        ConstantIntRanges { umin, umax, smin, smax }
    }

    /// The one value the range holds, if it holds one (`getConstantValue`)
    pub fn single(r: &ConstantIntRanges) -> Option<ApInt> {
        if r.umin == r.umax {
            Some(r.umin)
        } else if r.smin == r.smax {
            Some(r.smin)
        } else {
            None
        }
    }

    /// The ranges of `args`, if each is known (`unpackOptionalValues`, what the default
    /// `inferResultRangesFromOptional` waits for)
    pub fn known(args: &[IntegerValueRange]) -> Option<Vec<ConstantIntRanges>> {
        args.iter().map(|a| a.0.clone()).collect()
    }
}

/// `inferResultRangesFromOptional` of an op that infers from known ranges alone: nothing until
/// every argument's range is known, then `inferResultRanges`
#[macro_export]
macro_rules! int_range_from_known {
    () => {
        fn infer_result_ranges_from_optional(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, args: &[mlirformat::interfaces::types::IntegerValueRange], set: &mut dyn FnMut(mlirformat::ValueId, mlirformat::interfaces::types::IntegerValueRange)) {
            if let Some(args) = $crate::Ranges::known(args) {
                self.infer_result_ranges(b, op, &args, &mut |v, r| set(v, mlirformat::interfaces::types::IntegerValueRange(Some(r))));
            }
        }
    };
}

/// The ranges `IntegerRangeAnalysis` gives the values under an op, and the operand ranges each op
/// it inferred from was last given
pub struct IntRanges {
    lattice: BTreeMap<ValueId, ConstantIntRanges>,
    inferred: BTreeMap<OpId, Vec<IntegerValueRange>>,
}

impl IntRanges {
    /// What the analysis finds under `top`
    pub fn solve(body: &Body<'_>, top: OpId) -> Self {
        let mut s = Solver { body, lattice: BTreeMap::new(), inferred: BTreeMap::new(), live: BTreeSet::new(), changed: true };
        for r in body[top].regions() {
            if let Some(b) = body[r].blocks.first() {
                s.live.insert(*b);
            }
        }
        while s.changed {
            s.changed = false;
            s.nested(top);
        }
        Self { lattice: s.lattice, inferred: s.inferred }
    }

    pub fn get(&self, v: ValueId) -> IntegerValueRange {
        IntegerValueRange(self.lattice.get(&v).cloned())
    }

    /// The one value `v` is known to be
    pub fn single(&self, v: ValueId) -> Option<ApInt> {
        self.lattice.get(&v).and_then(Ranges::single)
    }

    /// The range of `v` is now that of `from` (`copyIntegerRange`)
    pub fn copy(&mut self, from: ValueId, v: ValueId) {
        match self.lattice.get(&from).cloned() {
            Some(r) => self.lattice.insert(v, r),
            None => self.lattice.remove(&v),
        };
    }

    /// Each op inferred from, with the ranges of its operands it was last given
    pub fn inferred(&self) -> impl Iterator<Item = (OpId, &[IntegerValueRange])> {
        self.inferred.iter().map(|(o, a)| (*o, a.as_slice()))
    }
}

struct Solver<'s, 'a> {
    body: &'s Body<'a>,
    lattice: BTreeMap<ValueId, ConstantIntRanges>,
    inferred: BTreeMap<OpId, Vec<IntegerValueRange>>,
    live: BTreeSet<BlockId>,
    changed: bool,
}

impl<'a> Solver<'_, 'a> {
    fn nested(&mut self, op: OpId) {
        let b = self.body;
        for r in b[op].regions() {
            for blk in b[r].blocks.clone() {
                if !self.live.contains(&blk) {
                    continue;
                }
                for o in b.block_ops(blk) {
                    self.visit(o);
                    self.nested(o);
                }
            }
        }
    }

    fn range(&self, v: ValueId) -> IntegerValueRange {
        IntegerValueRange(self.lattice.get(&v).cloned())
    }

    fn ranges(&self, vs: &[ValueId]) -> Vec<IntegerValueRange> {
        vs.iter().map(|v| self.range(*v)).collect()
    }

    fn mark_live(&mut self, b: BlockId) {
        if self.live.insert(b) {
            self.changed = true;
        }
    }

    /// `v` joins `r` (`Lattice::join`); with `widen`, a value a terminator uses whose range
    /// changes again is any value: a loop's variant, whose trip count is not worked out
    fn join(&mut self, v: ValueId, r: IntegerValueRange, widen: bool) {
        let Some(r) = r.0 else { return };
        let old = self.lattice.get(&v).cloned();
        let mut new = match &old {
            Some(o) => Ranges::union(o, &r),
            None => r,
        };
        if widen && old.is_some() && old.as_ref() != Some(&new) && self.yielded(v) {
            new = Ranges::max(new.umin.width);
        }
        if old.as_ref() != Some(&new) {
            self.lattice.insert(v, new);
            self.changed = true;
        }
    }

    fn yielded(&self, v: ValueId) -> bool {
        self.body[v].uses.iter().any(|u| self.body.has(u.op, Trait::IsTerminator))
    }

    /// `setToEntryState`: any value of its type
    fn entry(&mut self, vs: &[ValueId]) {
        for v in vs {
            let r = Ranges::max_of(&self.body[*v].ty);
            self.join(*v, r, false);
        }
    }

    /// The constants `vs` are, as the dead code analysis sees them; `None` while one an integer
    /// range is to say is not yet known
    fn constants(&self, vs: &[ValueId]) -> Option<Vec<Option<Attribute<'a>>>> {
        vs.iter()
            .map(|v| {
                let ty = &self.body[*v].ty;
                if Ranges::width(ty) == 0 || !matches!(ty, Type::Index | Type::Integer { .. }) {
                    return Some(None);
                }
                let r = self.lattice.get(v)?;
                Some(Ranges::single(r).map(|c| Attribute::integer(c.signed(), ty.clone())))
            })
            .collect()
    }

    fn visit(&mut self, op: OpId) {
        let b = self.body;
        let operands = b[op].operands().to_vec();
        let results = b[op].results.to_vec();
        if b.is_region_branch(op) {
            self.region_branch(op, &operands, &results);
        } else if !results.is_empty() {
            match b.iface::<dyn InferIntRangeInterface<'static, BodyCx>>(op) {
                Some(i) => {
                    let args = self.ranges(&operands);
                    let mut set = Vec::new();
                    i.infer_result_ranges_from_optional(b, op, &args, &mut |v, r| set.push((v, r)));
                    self.inferred.insert(op, args);
                    for (v, r) in set {
                        if results.contains(&v) {
                            self.join(v, r, true);
                        }
                    }
                }
                None => self.entry(&results),
            }
        }
        if !b[op].regions().is_empty() && !b.is_region_branch(op) {
            self.free_regions(op, &operands);
        }
        if let Some(parent) = b.parent_op(op).filter(|p| b.is_region_terminator(op) && b.is_region_branch(*p)) {
            self.terminator(parent, op, &operands);
        } else if !b[op].successors().is_empty() {
            self.branch(op, &operands);
        }
    }

    /// Into `op`'s regions and its results, from the op itself
    fn region_branch(&mut self, op: OpId, operands: &[ValueId], results: &[ValueId]) {
        let b = self.body;
        let Some(c) = self.constants(operands) else { return };
        for (succ, inputs) in b.entry_successors(op, &c) {
            self.edge(op, Point::Parent, succ, &inputs);
        }
        let outputs = b.iface::<dyn RegionBranchOpInterface<'static, BodyCx>>(op).map(|i| i.get_successor_inputs(b, op, Succ::Parent)).unwrap_or_default();
        let made: Vec<ValueId> = results.iter().copied().filter(|r| !outputs.contains(r)).collect();
        self.entry(&made);
    }

    /// What control passing from `point` of `op` to `succ` gives the successor's inputs
    fn edge(&mut self, op: OpId, point: Point, succ: Succ, inputs: &[ValueId]) {
        let b = self.body;
        let passed: Vec<ValueId> = b.forwarded(op, point, succ).iter().map(|(o, i)| b[*o].operands()[*i]).collect();
        for (v, input) in passed.iter().zip(inputs) {
            let r = self.range(*v);
            self.join(*input, r, false);
        }
        if let Succ::Region(k) = succ {
            let region = b[op].regions()[k];
            let Some(&entry) = b[region].blocks.first() else { return };
            self.mark_live(entry);
            let others: Vec<ValueId> = b[entry].args.iter().copied().filter(|a| !inputs.contains(a)).collect();
            self.non_control_flow(op, &others);
        }
    }

    /// The arguments of `op`'s region entries control flow does not pass (`visitNonControlFlowArguments`)
    fn non_control_flow(&mut self, op: OpId, args: &[ValueId]) {
        if args.is_empty() {
            return;
        }
        let b = self.body;
        match b.iface::<dyn InferIntRangeInterface<'static, BodyCx>>(op) {
            Some(i) => {
                let operands = self.ranges(&b[op].operands());
                let mut set = Vec::new();
                i.infer_result_ranges_from_optional(b, op, &operands, &mut |v, r| set.push((v, r)));
                for (v, r) in set {
                    if args.contains(&v) {
                        self.join(v, r, true);
                    }
                }
            }
            None => self.entry(args),
        }
    }

    /// The regions of an op that is no region branch op: entered, their arguments what the op
    /// infers of them or any value
    fn free_regions(&mut self, op: OpId, _: &[ValueId]) {
        let b = self.body;
        let mut args = Vec::new();
        for r in b[op].regions() {
            if let Some(&entry) = b[r].blocks.first() {
                self.mark_live(entry);
                args.extend(b[entry].args.iter().copied());
            }
        }
        self.non_control_flow(op, &args);
    }

    /// From terminator `t` of region branch op `op` to where it passes control
    fn terminator(&mut self, op: OpId, t: OpId, operands: &[ValueId]) {
        let Some(c) = self.constants(operands) else { return };
        for (succ, inputs) in self.body.terminator_successors(op, t, &c) {
            self.edge(op, Point::Terminator(t), succ, &inputs);
        }
    }

    /// From branch `op` to the blocks it may pass control to
    fn branch(&mut self, op: OpId, operands: &[ValueId]) {
        let b = self.body;
        let Some(c) = self.constants(operands) else { return };
        let only = b.iface::<dyn BranchOpInterface<'static, BodyCx>>(op).and_then(|i| i.get_successor_for_operands(b, op, &c));
        for (i, succ) in b[op].successors().iter().copied().enumerate() {
            if only.is_some_and(|o| o != succ) {
                continue;
            }
            self.mark_live(succ);
            let args = b[succ].args.to_vec();
            match b.successor_layout(op, i) {
                Some((produced, range)) => {
                    let passed = &b[op].operands()[range];
                    self.entry(&args[..produced.min(args.len())]);
                    for (k, a) in args.iter().enumerate().skip(produced) {
                        match passed.get(k - produced) {
                            Some(v) => {
                                let r = self.range(*v);
                                self.join(*a, r, false);
                            }
                            None => self.entry(&[*a]),
                        }
                    }
                }
                None => self.entry(&args),
            }
        }
    }
}
