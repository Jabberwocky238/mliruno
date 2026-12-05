//! `lift-cf-to-scf` (upstream `LiftControlFlowToSCFPass`, `transformCFGToSCF` with
//! `ControlFlowToSCFTransformation`): the CFG of each region in a `func.func` lifted into
//! structured control flow: every cycle a single-entry, single-exiting `scf.while`, every
//! conditional branch region an `scf.if` / `scf.index_switch`, returns combined into one exit
//!
//! Only cf's branches are converted (`cf.cond_br`, `cf.switch` for several successors); the
//! successor operands are read through mlirformat's `BranchOpInterface` and edited in place.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApInt, At, Attribute, BlockId, Const, Contains, Def, Error, OpId, RegionId, Scalar, Str, Type, ValueId, SSA};
use mlirformat::{arith, cf, func, scf, ub};
use moremath::Executor;

use crate::analysis::{has_no_effect, Dominance};
use crate::pass::{Options, Pass};

/// The ops the lifting looks at or makes
pub(crate) trait LiftRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::BranchOpInterfaceOps<'a> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Switch<'a>> + Contains<scf::If<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::While<'a>> + Contains<scf::ConditionOp<'a>> + Contains<scf::YieldOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::TruncI<'a>> + Contains<ub::PoisonOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>>
{
}

impl<'a, O> LiftRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::BranchOpInterfaceOps<'a> + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Switch<'a>> + Contains<scf::If<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::While<'a>> + Contains<scf::ConditionOp<'a>> + Contains<scf::YieldOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::TruncI<'a>> + Contains<ub::PoisonOp<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>>
{
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Edge {
    term: OpId,
    index: usize,
}

struct Multiplexer {
    block: BlockId,
    mapping: Vec<(BlockId, usize)>,
    discriminator: Option<ValueId>,
}

fn begin<'a, O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> At {
    ssa.first_op(b).map_or(At::End(b), At::Before)
}

fn terminator_at<'a, O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> At {
    ssa.last_op(b).map_or(At::End(b), At::Before)
}

fn types<'a, O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

/// The strongly connected components of the blocks reachable from an entry (Tarjan, as LLVM's
/// `scc_iterator` visits them)
struct Scc {
    visit_num: u32,
    numbers: BTreeMap<BlockId, u32>,
    node_stack: Vec<BlockId>,
    visit_stack: Vec<(BlockId, usize, u32)>,
    current: Vec<BlockId>,
}

impl Scc {
    fn new<'a, O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, entry: BlockId) -> Self {
        let mut s = Self { visit_num: 0, numbers: BTreeMap::new(), node_stack: Vec::new(), visit_stack: Vec::new(), current: Vec::new() };
        s.visit_one(entry);
        s.next_scc(ssa);
        s
    }

    fn visit_one(&mut self, n: BlockId) {
        self.visit_num += 1;
        self.numbers.insert(n, self.visit_num);
        self.node_stack.push(n);
        self.visit_stack.push((n, 0, self.visit_num));
    }

    fn visit_children<'a, O: LiftRegistry<'a>>(&mut self, ssa: &SSA<'a, O>) {
        while let Some(&(n, next, _)) = self.visit_stack.last() {
            let succ = block_successors(ssa, n);
            if next >= succ.len() {
                return;
            }
            let child = succ[next];
            if let Some(top) = self.visit_stack.last_mut() {
                top.1 += 1;
            }
            match self.numbers.get(&child) {
                None => self.visit_one(child),
                Some(&num) => {
                    if let Some(top) = self.visit_stack.last_mut()
                        && top.2 > num
                    {
                        top.2 = num;
                    }
                }
            }
        }
    }

    fn next_scc<'a, O: LiftRegistry<'a>>(&mut self, ssa: &SSA<'a, O>) {
        self.current.clear();
        while !self.visit_stack.is_empty() {
            self.visit_children(ssa);
            let Some((n, _, min)) = self.visit_stack.pop() else { return };
            if let Some(top) = self.visit_stack.last_mut()
                && top.2 > min
            {
                top.2 = min;
            }
            if Some(&min) != self.numbers.get(&n) {
                continue;
            }
            while let Some(x) = self.node_stack.pop() {
                self.current.push(x);
                self.numbers.insert(x, u32::MAX);
                if x == n {
                    break;
                }
            }
            return;
        }
    }

    fn has_cycle<'a, O: LiftRegistry<'a>>(&self, ssa: &SSA<'a, O>) -> bool {
        self.current.len() > 1 || block_successors(ssa, self.current[0]).contains(&self.current[0])
    }
}

/// The successors of block `b`'s terminator
fn block_successors<'a, O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> Vec<BlockId> {
    ssa.last_op(b).map(|t| ssa.successors(t).to_vec()).unwrap_or_default()
}

fn int_constant(v: i64, width: u32) -> Scalar {
    Scalar::Int(ApInt::new(width, i128::from(v)))
}

struct Lift<'a> {
    region: RegionId,
    loc: Option<Str<'a>>,
    switch_values: Vec<Option<ValueId>>,
    undef: Vec<(Type<'a>, ValueId)>,
    preds: BTreeMap<BlockId, Vec<Edge>>,
    dom: Option<(OpId, Dominance)>,
    exits: Vec<(OpId, BlockId)>,
    /// Where blocks taken out of their region wait for the op that takes them
    hold: RegionId,
}

impl<'a> Lift<'a> {
    fn from<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, e: Edge) -> BlockId {
        match ssa.parent_block(e.term) {
            Some(b) => b,
            None => unreachable!("a terminator in a block"),
        }
    }

    fn successor<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, e: Edge) -> BlockId {
        ssa.successors(e.term)[e.index]
    }

    fn term<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> Option<OpId> {
        ssa.last_op(b)
    }

    fn successor_edges<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> Vec<Edge> {
        let Some(t) = ssa.last_op(b) else { return Vec::new() };
        (0..ssa.successors(t).len()).map(|index| Edge { term: t, index }).collect()
    }

    fn preds_of(&self, b: BlockId) -> Vec<Edge> {
        self.preds.get(&b).cloned().unwrap_or_default()
    }

    fn single_pred<O: LiftRegistry<'a>>(&self, ssa: &SSA<'a, O>, b: BlockId) -> Option<BlockId> {
        match self.preds_of(b)[..] {
            [e] => Some(Self::from(ssa, e)),
            _ => None,
        }
    }

    fn add_uses<O: LiftRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, term: OpId) {
        for (index, s) in ssa.successors(term).iter().enumerate() {
            self.preds.entry(*s).or_default().insert(0, Edge { term, index });
        }
    }

    fn drop_uses<O: LiftRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, term: OpId) {
        for s in ssa.successors(term) {
            if let Some(l) = self.preds.get_mut(s) {
                l.retain(|e| e.term != term);
            }
        }
    }

    fn set_successor<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, e: Edge, to: BlockId) {
        let old = Self::successor(ssa, e);
        if let Some(l) = self.preds.get_mut(&old) {
            l.retain(|x| *x != e);
        }
        ssa.set_successor(e.term, e.index, to);
        self.preds.entry(to).or_default().insert(0, e);
    }

    fn replace_block_uses<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, from: BlockId, to: BlockId) {
        let moved = self.preds.remove(&from).unwrap_or_default();
        for e in &moved {
            ssa.set_successor(e.term, e.index, to);
            self.preds.entry(to).or_default().insert(0, *e);
        }
    }

    fn succ_operands<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, e: Edge) -> Vec<ValueId> {
        let r = mlirformat::successor_operands(ssa, e.term, e.index as u32).map_or(0..0, |s| s.operands);
        ssa.operands(e.term).get(r).map(<[ValueId]>::to_vec).unwrap_or_default()
    }

    /// The operands edge `e` passes made `values` (its group, or for a switch case its slice of
    /// the case operands with the segment sizes)
    fn set_succ_operands<O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, e: Edge, values: &[ValueId]) {
        let Some(s) = mlirformat::successor_operands(ssa, e.term, e.index as u32) else { return };
        match s.split {
            None => ssa.set_operand_group(e.term, s.group, values),
            Some((_, k)) => {
                let start = ssa.group_range(e.term, mlircontext::Part::Operands, s.group).start;
                let mut group: Vec<ValueId> = ssa.operand_group(e.term, s.group).to_vec();
                let (lo, hi) = (s.operands.start - start, s.operands.end - start);
                group.splice(lo..hi, values.iter().copied());
                ssa.set_operand_group(e.term, s.group, &group);
                if let Some(sw) = ssa.get_mut::<cf::Switch<'a>>(e.term) {
                    let mut segs: Vec<i64> = sw.case_operand_segments.dense_values().unwrap_or_default();
                    if let Some(x) = segs.get_mut(k) {
                        *x = values.len() as i64;
                    }
                    let segs32: Vec<i32> = segs.iter().map(|x| *x as i32).collect();
                    sw.case_operand_segments = Attribute::dense_i32(&segs32);
                }
            }
        }
    }

    fn append_succ_operands<O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, e: Edge, values: &[ValueId]) {
        let mut now = Self::succ_operands(ssa, e);
        now.extend_from_slice(values);
        Self::set_succ_operands(ssa, e, &now);
    }

    fn entry<O: LiftRegistry<'a>>(&self, ssa: &SSA<'a, O>) -> BlockId {
        ssa.blocks(self.region)[0]
    }

    fn put<O: LiftRegistry<'a>, T>(ssa: &mut SSA<'a, O>, at: At, op: T, state: mlircontext::OperationState<'a>) -> OpId
    where
        O: Contains<T>,
    {
        let o = ssa.create(op, state);
        ssa.insert(o, at);
        o
    }

    fn constant_i32<O: LiftRegistry<'a>>(&self, ssa: &mut SSA<'a, O>, at: At, value: u32) -> ValueId {
        let o = Self::put(ssa, at, arith::Constant { value: Attribute::i32(i64::from(value)) }, arith::Constant::state(arith::ConstantParts { result: Type::int(32) }, Vec::new(), self.loc.clone()));
        ssa.result(o, 0)
    }

    fn switch_value<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, n: u32) -> ValueId {
        if let Some(Some(v)) = self.switch_values.get(n as usize) {
            return *v;
        }
        let at = begin(ssa, self.entry(ssa));
        let v = self.constant_i32(ssa, at, n);
        if self.switch_values.len() <= n as usize {
            self.switch_values.resize(n as usize + 1, None);
        }
        self.switch_values[n as usize] = Some(v);
        v
    }

    fn poison<O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, at: At, loc: Option<Str<'a>>, ty: &Type<'a>) -> ValueId {
        let o = Self::put(ssa, at, ub::PoisonOp::default(), ub::PoisonOp::state(ub::PoisonOpParts { result: ty.clone() }, Vec::new(), loc));
        ssa.result(o, 0)
    }

    fn undef<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, ty: &Type<'a>) -> ValueId {
        if let Some((_, v)) = self.undef.iter().find(|(t, _)| t == ty) {
            return *v;
        }
        let at = begin(ssa, self.entry(ssa));
        let v = Self::poison(ssa, at, self.loc.clone(), ty);
        self.undef.push((ty.clone(), v));
        v
    }

    #[allow(clippy::too_many_arguments)]
    fn cfg_switch<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, at: At, loc: Option<Str<'a>>, flag: ValueId, cases: &[u32], dests: &[BlockId], args: &[Vec<ValueId>], default: BlockId, default_args: &[ValueId]) -> OpId {
        let case_operands: Vec<ValueId> = args.iter().flatten().copied().collect();
        let flag_ty = ssa.value_type(flag).clone();
        let case_values = (!cases.is_empty()).then(|| {
            let width = flag_ty.bit_width().unwrap_or(32);
            let values = cases.iter().map(|v| int_constant(i64::from(*v), width)).collect();
            Attribute::from(Const { ty: Type::vector(&[cases.len() as i64], &[false], flag_ty.clone()), values, elements: true })
        });
        let segs: Vec<i32> = args.iter().map(|a| a.len() as i32).collect();
        let (default_types, case_types) = (types(ssa, default_args), types(ssa, &case_operands));
        let parts = cf::SwitchParts { flag, default_operands: default_args.to_vec(), case_operands, default_destination: default, case_destinations: dests.to_vec(), flag_ty, default_types, case_types };
        let op = Self::put(ssa, at, cf::Switch { case_values, case_operand_segments: Attribute::dense_i32(&segs) }, cf::Switch::state(parts, Vec::new(), loc));
        self.add_uses(ssa, op);
        op
    }

    fn branch_to<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, at: At, loc: Option<Str<'a>>, dest: BlockId, args: &[ValueId]) -> OpId {
        let flag = self.switch_value(ssa, 0);
        self.cfg_switch(ssa, at, loc, flag, &[], &[], &[], dest, args)
    }

    /// A new block of `args` in `region`, right after `after` (at the end where none)
    fn new_block_after<O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, region: RegionId, after: Option<BlockId>, args: &[(Type<'a>, Option<Str<'a>>)]) -> BlockId {
        let at = match after {
            Some(a) => ssa.blocks(region).iter().position(|x| *x == a).map_or(ssa.blocks(region).len(), |i| i + 1),
            None => ssa.blocks(region).len(),
        };
        let b = ssa.insert_block(region, at);
        for (t, l) in args {
            ssa.add_arg(b, t.clone(), l.clone());
        }
        b
    }

    fn args_of<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, b: BlockId) -> Vec<(Type<'a>, Option<Str<'a>>)> {
        ssa.args(b).iter().map(|a| (ssa.value_type(*a).clone(), ssa.value_loc(*a).cloned())).collect()
    }

    fn add_args_from<O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, b: BlockId, other: BlockId) {
        for (ty, loc) in Self::args_of(ssa, other) {
            ssa.add_arg(b, ty, loc);
        }
    }

    /// Block `b` out of its region, into the holding region
    fn detach_block<O: LiftRegistry<'a>>(&self, ssa: &mut SSA<'a, O>, b: BlockId) -> BlockId {
        let n = ssa.blocks(self.hold).len();
        ssa.move_block(b, self.hold, n);
        b
    }

    fn erase_block<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, b: BlockId) {
        self.preds.remove(&b);
        ssa.erase_block(b);
    }

    fn dominance<O: LiftRegistry<'a>>(&mut self, ssa: &SSA<'a, O>) -> &Dominance {
        let Some(owner) = ssa.region_parent(self.region) else { unreachable!("a lifted region is an op's") };
        if self.dom.as_ref().is_none_or(|(o, _)| *o != owner) {
            self.dom = Some((owner, Dominance::new(ssa, owner)));
        }
        match &self.dom {
            Some((_, d)) => d,
            None => unreachable!("computed just above"),
        }
    }

    fn invalidate(&mut self) {
        self.dom = None;
    }

    fn reachable<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId, b: BlockId) -> bool {
        let Some(&entry) = ssa.blocks(region).first() else { return false };
        let mut seen = BTreeSet::new();
        let mut stack = vec![entry];
        while let Some(x) = stack.pop() {
            if x == b {
                return true;
            }
            if seen.insert(x) {
                stack.extend(block_successors(ssa, x));
            }
        }
        false
    }

    fn dominates<O: LiftRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, region: RegionId, a: BlockId, b: BlockId) -> bool {
        if a == b || !Self::reachable(ssa, region, b) {
            return true;
        }
        if !Self::reachable(ssa, region, a) {
            return false;
        }
        self.dominance(ssa).dominates_block(ssa, a, b)
    }

    fn dominated<O: LiftRegistry<'a>>(&mut self, ssa: &SSA<'a, O>, region: RegionId, n: BlockId) -> Vec<BlockId> {
        let mut out = Vec::new();
        let mut stack = vec![n];
        while let Some(b) = stack.pop() {
            out.push(b);
            let children = self.dominance(ssa).children(region, b);
            stack.extend(children.iter().rev());
        }
        out
    }

    fn multiplexer<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, loc: Option<Str<'a>>, entries: &[BlockId], extra: &[Type<'a>]) -> Multiplexer {
        let region = ssa.block_parent(entries[0]).unwrap_or(self.region);
        let block = Self::new_block_after(ssa, region, Some(entries[0]), &[]);
        let mut mapping: Vec<(BlockId, usize)> = Vec::new();
        for e in entries {
            if !mapping.iter().any(|(b, _)| b == e) {
                mapping.push((*e, ssa.args(block).len()));
                Self::add_args_from(ssa, block, *e);
            }
        }
        let mut discriminator = None;
        if mapping.len() > 1 {
            let flag = self.switch_value(ssa, 0);
            let ty = ssa.value_type(flag).clone();
            discriminator = Some(ssa.add_arg(block, ty, loc.clone()));
        }
        for ty in extra {
            ssa.add_arg(block, ty.clone(), loc.clone());
        }
        Multiplexer { block, mapping, discriminator }
    }

    fn redirect<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, m: &Multiplexer, e: Edge, extra: &[ValueId]) {
        let succ = Self::successor(ssa, e);
        let Some((slot, offset)) = m.mapping.iter().enumerate().find(|(_, (b, _))| *b == succ).map(|(i, (_, o))| (i, *o)) else { return };
        let operands = Self::succ_operands(ssa, e);
        let n = ssa.args(m.block).len();
        let extra_begin = n - extra.len();
        let disc = m.discriminator.map(|_| extra_begin - 1);
        let nsucc = ssa.args(succ).len();
        let mut new = Vec::with_capacity(n);
        for index in 0..n {
            let v = if index >= offset && index < offset + nsucc {
                operands[index - offset]
            } else if Some(index) == disc {
                self.switch_value(ssa, slot as u32)
            } else if index >= extra_begin {
                extra[index - extra_begin]
            } else {
                let ty = ssa.value_type(ssa.args(m.block)[index]).clone();
                self.undef(ssa, &ty)
            };
            new.push(v);
        }
        self.set_successor(ssa, e, m.block);
        Self::set_succ_operands(ssa, e, &new);
    }

    fn create_switch<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, m: &Multiplexer, at: At, loc: Option<Str<'a>>, excluded: &[BlockId]) {
        let mut values = Vec::new();
        let mut dests = Vec::new();
        let mut args = Vec::new();
        for (index, (succ, offset)) in m.mapping.iter().enumerate() {
            if excluded.contains(succ) {
                continue;
            }
            values.push(index as u32);
            let n = ssa.args(*succ).len();
            args.push(ssa.args(m.block)[*offset..*offset + n].to_vec());
            dests.push(*succ);
        }
        let flag = match m.discriminator {
            Some(d) if args.len() != 1 => d,
            _ => self.switch_value(ssa, 0),
        };
        values.pop();
        let (Some(default), Some(default_args)) = (dests.pop(), args.pop()) else { return };
        self.cfg_switch(ssa, at, loc, flag, &values, &dests, &args, default, &default_args);
    }

    fn single_entry<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, loc: Option<Str<'a>>, edges: &[Edge]) -> Multiplexer {
        let entries: Vec<BlockId> = edges.iter().map(|e| Self::successor(ssa, *e)).collect();
        let m = self.multiplexer(ssa, loc.clone(), &entries, &[]);
        for e in edges {
            self.redirect(ssa, &m, *e, &[]);
        }
        let at = begin(ssa, m.block);
        self.create_switch(ssa, &m, at, loc, &[]);
        m
    }

    /// Whether two returns are the same op with the same attributes and operand types
    fn equivalent<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, a: OpId, b: OpId) -> bool {
        let props = |o: OpId| -> Vec<(&'static str, Option<Attribute<'a>>)> { mlirformat::Registry::props(ssa.op(o)).map(|ps| ps.into_iter().map(|(n, _)| (n, mlirformat::Registry::prop(ssa.op(o), n))).collect()).unwrap_or_default() };
        ssa.name(a) == ssa.name(b) && props(a) == props(b) && ssa.attrs(a) == ssa.attrs(b) && types(ssa, ssa.operands(a)) == types(ssa, ssa.operands(b))
    }

    fn combine_exit<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, ret: OpId) {
        let found = self.exits.iter().find(|(r, _)| Self::equivalent(ssa, *r, ret)).copied();
        if let Some((r, _)) = found
            && r == ret
        {
            return;
        }
        let exit = match found {
            Some((_, e)) => e,
            None => {
                let loc = ssa.loc(ret).cloned();
                let args: Vec<_> = types(ssa, ssa.operands(ret)).into_iter().map(|t| (t, loc.clone())).collect();
                let e = Self::new_block_after(ssa, self.region, None, &args);
                self.exits.push((ret, e));
                e
            }
        };
        let Some(block) = ssa.parent_block(ret) else { return };
        let operands: Vec<ValueId> = ssa.operands(ret).to_vec();
        let loc = ssa.loc(ret).cloned();
        let at = terminator_at(ssa, block);
        self.branch_to(ssa, at, loc, exit, &operands);
        if found.is_some() {
            ssa.erase(ret);
            return;
        }
        ssa.detach(ret);
        ssa.insert(ret, At::End(exit));
        let args: Vec<ValueId> = ssa.args(exit).to_vec();
        for (i, a) in args.into_iter().enumerate() {
            ssa.set_operand(ret, i, a);
        }
    }

    fn cycle_edges<O: LiftRegistry<'a>>(&self, ssa: &SSA<'a, O>, cycle: &[BlockId]) -> (Vec<Edge>, Vec<Edge>, Vec<Edge>) {
        let (mut entry, mut exit, mut back) = (Vec::new(), Vec::new(), Vec::new());
        let mut entry_blocks = BTreeSet::new();
        for &b in cycle {
            for e in self.preds_of(b) {
                if cycle.contains(&Self::from(ssa, e)) {
                    continue;
                }
                entry.push(e);
                entry_blocks.insert(b);
            }
            for e in Self::successor_edges(ssa, b) {
                if !cycle.contains(&Self::successor(ssa, e)) {
                    exit.push(e);
                }
            }
        }
        for &b in cycle {
            for e in Self::successor_edges(ssa, b) {
                if entry_blocks.contains(&Self::successor(ssa, e)) {
                    back.push(e);
                }
            }
        }
        (entry, exit, back)
    }

    /// The `func.return` of poisons of the function's result types, where a region has no exit
    fn unreachable_terminator<O: LiftRegistry<'a>>(&self, ssa: &mut SSA<'a, O>, at: At, loc: Option<Str<'a>>) -> Result<OpId, Error> {
        let Some(parent) = ssa.region_parent(self.region) else { return Err(Error(String::from("Cannot create unreachable terminator"))) };
        let Some(f) = ssa.get::<func::FuncOp<'a>>(parent) else { return Err(Error(format!("Cannot create unreachable terminator for '{}'", ssa.name(parent)))) };
        let results = match &f.function_type {
            Type::Function(ft) => ft.results.clone(),
            _ => Vec::new(),
        };
        let values: Vec<ValueId> = results.iter().map(|t| Self::poison(ssa, at, loc.clone(), t)).collect();
        let tys = types(ssa, &values);
        Ok(Self::put(ssa, at, func::Return::default(), func::Return::state(func::ReturnParts { operands: values, types: tys }, Vec::new(), loc)))
    }

    fn single_exiting_latch<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, loc: Option<Str<'a>>, back: &[Edge], exits: &[Edge]) -> Result<(BlockId, ValueId, BlockId), Error> {
        let mut succs: Vec<BlockId> = back.iter().map(|e| Self::successor(ssa, *e)).collect();
        succs.extend(exits.iter().map(|e| Self::successor(ssa, *e)));
        let flag_ty = {
            let f = self.switch_value(ssa, 0);
            ssa.value_type(f).clone()
        };
        let m = self.multiplexer(ssa, loc.clone(), &succs, &[flag_ty]);
        let latch = m.block;
        let region = ssa.block_parent(latch).unwrap_or(self.region);
        let exit = Self::new_block_after(ssa, region, Some(latch), &[]);
        let header = Self::successor(ssa, back[0]);
        let one = self.switch_value(ssa, 1);
        for e in back {
            self.redirect(ssa, &m, *e, &[one]);
        }
        let zero = self.switch_value(ssa, 0);
        for e in exits {
            self.redirect(ssa, &m, *e, &[zero]);
        }
        let Some(&repeat) = ssa.args(latch).last() else { return Err(Error(String::from("a latch without its flag"))) };
        let nh = ssa.args(header).len();
        let header_args: Vec<ValueId> = ssa.args(latch)[..nh].to_vec();
        let at = begin(ssa, latch);
        self.cfg_switch(ssa, at, loc.clone(), repeat, &[0], &[exit], &[Vec::new()], header, &header_args);
        let at = begin(ssa, exit);
        if exits.is_empty() {
            let t = self.unreachable_terminator(ssa, at, loc)?;
            self.combine_exit(ssa, t);
        } else {
            self.create_switch(ssa, &m, at, loc, &[header]);
        }
        Ok((latch, repeat, exit))
    }

    fn value_block<O: LiftRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<BlockId> {
        match ssa.def(v) {
            Def::Arg(b, _) => Some(b),
            Def::Result(o, _) => ssa.parent_block(o),
            Def::Forward => None,
        }
    }

    fn reduce_loop<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, header: BlockId, exit: BlockId, loop_blocks: &[BlockId]) -> Vec<ValueId> {
        let Some(latch) = self.single_pred(ssa, exit) else { return Vec::new() };
        let region = ssa.block_parent(header).unwrap_or(self.region);
        let Some(lt) = Self::term(ssa, latch) else { return Vec::new() };
        let (hi, ei) = if ssa.successors(lt)[0] == header { (0, 1) } else { (1, 0) };
        let header_edge = Edge { term: lt, index: hi };
        let exit_edge = Edge { term: lt, index: ei };
        let mut header_operands = Self::succ_operands(ssa, header_edge);
        let in_loop = |ssa: &SSA<'a, O>, o: OpId| ssa.parent_block(o).is_some_and(|b| loop_blocks.contains(&b));
        for arg in header_operands.clone() {
            let ty = ssa.value_type(arg).clone();
            let loc = ssa.value_loc(arg).cloned();
            let ea = ssa.add_arg(exit, ty, loc);
            Self::append_succ_operands(ssa, exit_edge, &[arg]);
            let uses: Vec<mlircontext::Use> = ssa.uses(arg).to_vec();
            for u in uses {
                if !in_loop(ssa, u.op) {
                    ssa.set_operand(u.op, u.index as usize, ea);
                }
            }
        }
        let latch_prior: Vec<ValueId> = ssa.args(latch).to_vec();
        let header_prior: Vec<ValueId> = ssa.args(header).to_vec();
        for &lb in loop_blocks {
            let mut cache: BTreeMap<BlockId, bool> = BTreeMap::new();
            let mut values: Vec<ValueId> = if lb == latch {
                latch_prior.clone()
            } else if lb == header {
                header_prior.clone()
            } else {
                ssa.args(lb).to_vec()
            };
            for o in ssa.block_ops(lb).collect::<Vec<_>>() {
                values.extend(ssa.results(o).iter().copied());
            }
            for value in values {
                let mut arg: Option<ValueId> = None;
                let uses: Vec<mlircontext::Use> = ssa.uses(value).to_vec();
                for u in uses {
                    let mut cur = ssa.parent_block(u.op);
                    while let Some(c) = cur
                        && ssa.block_parent(c) != Some(region)
                    {
                        cur = ssa.block_parent_op(c).and_then(|o| ssa.parent_block(o));
                    }
                    if cur.is_some_and(|c| loop_blocks.contains(&c)) {
                        continue;
                    }
                    if arg.is_none() {
                        let ty = ssa.value_type(value).clone();
                        let loc = ssa.value_loc(value).cloned();
                        let ea = ssa.add_arg(exit, ty.clone(), loc.clone());
                        ssa.add_arg(header, ty.clone(), loc.clone());
                        arg = Some(ea);
                        let mut argument = value;
                        let latch_preds = self.preds_of(latch);
                        let defined_in_latch = Self::value_block(ssa, value) == Some(latch);
                        let mut dominates = |s: &mut Self, ssa: &SSA<'a, O>, p: BlockId| *cache.entry(p).or_insert_with(|| s.dominates(ssa, region, lb, p));
                        let not_all = !defined_in_latch && latch_preds.iter().any(|e| !dominates(self, ssa, Self::from(ssa, *e)));
                        if not_all {
                            argument = ssa.add_arg(latch, ty.clone(), loc);
                            for e in latch_preds {
                                let p = Self::from(ssa, e);
                                let operand = if dominates(self, ssa, p) { value } else { self.undef(ssa, &ty) };
                                Self::append_succ_operands(ssa, e, &[operand]);
                            }
                        }
                        header_operands.push(argument);
                        for e in Self::successor_edges(ssa, latch) {
                            Self::append_succ_operands(ssa, e, &[argument]);
                        }
                    }
                    if let Some(a) = arg {
                        ssa.set_operand(u.op, u.index as usize, a);
                    }
                }
            }
        }
        for e in self.preds_of(header) {
            if Self::from(ssa, e) == latch {
                continue;
            }
            let have = Self::succ_operands(ssa, e).len();
            let extra: Vec<Type<'a>> = ssa.args(header)[have..].iter().map(|a| ssa.value_type(*a).clone()).collect();
            let undefs: Vec<ValueId> = extra.iter().map(|t| self.undef(ssa, t)).collect();
            Self::append_succ_operands(ssa, e, &undefs);
        }
        header_operands
    }

    /// The loop `op` replaces latch terminator `replaced` with: an `scf.while` of `loop_body` (the
    /// latch last) whose condition `condition` repeats it with `next`
    #[allow(clippy::too_many_arguments)]
    fn do_while_loop<O: LiftRegistry<'a>>(&self, ssa: &mut SSA<'a, O>, at: At, replaced: OpId, init: &[ValueId], condition: ValueId, next: &[ValueId], loop_body: Vec<BlockId>) -> OpId {
        let loc = ssa.loc(replaced).cloned();
        let tys = types(ssa, init);
        let (before, after) = (ssa.create_region(), ssa.create_region());
        let parts = scf::WhileParts { inits: init.to_vec(), before, after, inits_ty: tys.clone(), results: tys.clone() };
        let op = Self::put(ssa, at, scf::While::default(), scf::While::state(parts, Vec::new(), loc.clone()));
        let rs: Vec<RegionId> = ssa.regions(op).to_vec();
        for (k, b) in loop_body.iter().enumerate() {
            ssa.move_block(*b, rs[0], k);
        }
        let Some(&last) = loop_body.last() else { return op };
        let cty = ssa.value_type(condition).clone();
        let trunc = Self::put(ssa, At::End(last), arith::TruncI::default(), arith::TruncI::state(arith::TruncIParts { input: condition, in_ty: cty, out: Type::int(1) }, Vec::new(), loc.clone()));
        let tv = ssa.result(trunc, 0);
        let next_ty = types(ssa, next);
        Self::put(ssa, At::End(last), scf::ConditionOp::default(), scf::ConditionOp::state(scf::ConditionOpParts { condition: tv, args: next.to_vec(), condition_ty: Type::int(1), args_ty: next_ty }, Vec::new(), loc.clone()));
        let ab = ssa.add_block(rs[1]);
        for t in &tys {
            ssa.add_arg(ab, t.clone(), loc.clone());
        }
        let aargs: Vec<ValueId> = ssa.args(ab).to_vec();
        Self::put(ssa, At::End(ab), scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: aargs, results_ty: tys }, Vec::new(), loc));
        op
    }

    fn cycles<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, region_entry: BlockId) -> Result<Vec<BlockId>, Error> {
        let mut out = Vec::new();
        let mut scc = Scc::new(ssa, region_entry);
        while !scc.current.is_empty() {
            if !scc.has_cycle(ssa) {
                scc.next_scc(ssa);
                continue;
            }
            let mut cycle: Vec<BlockId> = scc.current.clone();
            scc.next_scc(ssa);
            let (entry, exits, back) = self.cycle_edges(ssa, &cycle);
            let mut header = Self::successor(ssa, entry[0]);
            if entry.len() > 1 {
                let mut edges = entry.clone();
                edges.extend(back.iter().copied());
                let loc = Self::term(ssa, header).and_then(|t| ssa.loc(t).cloned());
                let m = self.single_entry(ssa, loc, &edges);
                header = m.block;
            }
            if !cycle.contains(&header) {
                cycle.push(header);
            }
            let loc = ssa.loc(back[0].term).cloned();
            let (latch, condition, exit) = self.single_exiting_latch(ssa, loc, &back, &exits)?;
            if !cycle.contains(&latch) {
                cycle.push(latch);
            }
            let next = self.reduce_loop(ssa, header, exit, &cycle);
            let region = ssa.block_parent(region_entry).unwrap_or(self.region);
            let parent_args = Self::args_of(ssa, header);
            let at_header = ssa.blocks(region).iter().position(|b| *b == header).unwrap_or(0);
            let new_parent = ssa.insert_block(region, at_header);
            for (t, l) in parent_args {
                ssa.add_arg(new_parent, t, l);
            }
            let mut loop_body = vec![self.detach_block(ssa, header)];
            for &b in &cycle {
                if b != latch && b != header {
                    loop_body.push(self.detach_block(ssa, b));
                }
            }
            loop_body.push(self.detach_block(ssa, latch));
            let Some(old) = Self::term(ssa, latch) else { continue };
            self.drop_uses(ssa, old);
            ssa.detach(old);
            let init: Vec<ValueId> = ssa.args(new_parent).to_vec();
            let at = begin(ssa, new_parent);
            let op = self.do_while_loop(ssa, at, old, &init, condition, &next, loop_body);
            ssa.erase(old);
            out.push(header);
            let results: Vec<ValueId> = ssa.results(op).to_vec();
            for (o, n) in ssa.args(exit).to_vec().into_iter().zip(results) {
                ssa.replace_all_uses(o, n);
            }
            self.replace_block_uses(ssa, header, new_parent);
            ssa.splice(exit, At::End(new_parent));
            self.erase_block(ssa, exit);
        }
        Ok(out)
    }

    fn single_exit_branch_region<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, branch: &[BlockId], continuation: BlockId, empty: &mut Vec<(BlockId, Vec<ValueId>)>) -> Vec<BlockId> {
        let mut single: Option<BlockId> = None;
        let mut previous: Option<Edge> = None;
        let mut blocks = Vec::new();
        for &b in branch {
            for e in Self::successor_edges(ssa, b) {
                if Self::successor(ssa, e) != continuation {
                    continue;
                }
                let Some(p) = previous else {
                    previous = Some(e);
                    continue;
                };
                if single.is_none() {
                    let args = Self::args_of(ssa, continuation);
                    let s = Self::new_block_after(ssa, self.hold, None, &args);
                    self.set_successor(ssa, p, s);
                    empty.push((s, ssa.args(s).to_vec()));
                    single = Some(s);
                }
                if let Some(s) = single {
                    self.set_successor(ssa, e, s);
                }
            }
            blocks.push(self.detach_block(ssa, b));
        }
        if let Some(s) = single {
            blocks.push(s);
        }
        blocks
    }

    /// The structured op of conditional branch `cond`: `scf.if` for `cf.cond_br`, an
    /// `scf.index_switch` for `cf.switch`, its regions taking `regions`' blocks
    fn branch_region_op<O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, at: At, cond: OpId, result_types: &[Type<'a>], regions: Vec<Vec<BlockId>>) -> Result<OpId, Error> {
        let loc = ssa.loc(cond).cloned();
        let op = if ssa.get::<cf::CondBr<'a>>(cond).is_some() {
            let condition = ssa.operand(cond, 0);
            let (then_region, else_region) = (ssa.create_region(), ssa.create_region());
            let parts = scf::IfParts { condition, then_region, else_region, condition_ty: Type::int(1), results: result_types.to_vec() };
            Self::put(ssa, at, scf::If::default(), scf::If::state(parts, Vec::new(), loc))
        } else if let Some(sw) = ssa.get::<cf::Switch<'a>>(cond) {
            let cases: Vec<i64> = sw.case_values.as_ref().and_then(|a| Const::try_from(a).ok()).map(|c| c.values.iter().filter_map(|v| v.int()).map(|i| i.unsigned() as i64).collect()).unwrap_or_default();
            let flag = ssa.operand(cond, 0);
            let in_ty = ssa.value_type(flag).clone();
            let cast = Self::put(ssa, at, arith::IndexCastUI::default(), arith::IndexCastUI::state(arith::IndexCastUIParts { input: flag, in_ty, out: Type::Index }, Vec::new(), loc.clone()));
            let arg = ssa.result(cast, 0);
            let default_region = ssa.create_region();
            let case_regions = (1..regions.len()).map(|_| ssa.create_region()).collect();
            let parts = scf::IndexSwitchParts { arg, default_region, case_regions, arg_ty: Type::Index, results: result_types.to_vec() };
            Self::put(ssa, at, scf::IndexSwitch { cases: Attribute::dense_i64(&cases) }, scf::IndexSwitch::state(parts, Vec::new(), loc))
        } else {
            return Err(Error(format!("'{}' op Cannot convert unknown control flow op to structured control flow", ssa.name(cond))));
        };
        let rs: Vec<RegionId> = ssa.regions(op).to_vec();
        for (r, blocks) in rs.into_iter().zip(regions) {
            for (k, b) in blocks.into_iter().enumerate() {
                ssa.move_block(b, r, k);
            }
        }
        Ok(op)
    }

    fn scf_yield<O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, at: At, loc: Option<Str<'a>>, results: &[ValueId]) {
        let results_ty = types(ssa, results);
        Self::put(ssa, at, scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: results.to_vec(), results_ty }, Vec::new(), loc));
    }

    fn branches<O: LiftRegistry<'a>>(&mut self, ssa: &mut SSA<'a, O>, entry: BlockId) -> Result<Vec<BlockId>, Error> {
        let region = ssa.block_parent(entry).unwrap_or(self.region);
        let succs = block_successors(ssa, entry);
        if succs.is_empty() {
            return Ok(Vec::new());
        }
        let Some(et) = Self::term(ssa, entry) else { return Ok(Vec::new()) };
        if succs.len() == 1 {
            let s = succs[0];
            let operands = Self::succ_operands(ssa, Edge { term: et, index: 0 });
            for (o, n) in ssa.args(s).to_vec().into_iter().zip(operands) {
                ssa.replace_all_uses(o, n);
            }
            self.drop_uses(ssa, et);
            ssa.erase(et);
            ssa.splice(s, At::End(entry));
            self.erase_block(ssa, s);
            return Ok(vec![entry]);
        }
        let mut not_cont: BTreeSet<BlockId> = BTreeSet::from([entry]);
        let mut branch_regions: Vec<Vec<BlockId>> = vec![Vec::new(); succs.len()];
        for (i, s) in succs.iter().enumerate() {
            if self.single_pred(ssa, *s) != Some(entry) {
                continue;
            }
            for b in self.dominated(ssa, region, *s) {
                branch_regions[i].push(b);
                not_cont.insert(b);
            }
        }
        let entry_edges = Self::successor_edges(ssa, entry);
        let mut cont_edges: Vec<Edge> = Vec::new();
        let mut post_dominates_all = true;
        let mut no_cont_edge = true;
        for (e, br) in entry_edges.iter().zip(&branch_regions) {
            if br.is_empty() {
                cont_edges.push(*e);
                no_cont_edge = false;
                continue;
            }
            for &b in br {
                if block_successors(ssa, b).is_empty() {
                    post_dominates_all = false;
                    cont_edges.extend(self.preds_of(b));
                    continue;
                }
                for se in Self::successor_edges(ssa, b) {
                    if not_cont.contains(&Self::successor(ssa, se)) {
                        continue;
                    }
                    cont_edges.push(se);
                    no_cont_edge = false;
                }
            }
        }
        if no_cont_edge {
            return Ok(succs);
        }
        let first = Self::successor(ssa, cont_edges[0]);
        let mut continuation = cont_edges.iter().all(|e| Self::successor(ssa, *e) == first).then_some(first);
        if continuation.is_none() || !post_dominates_all {
            let loc = ssa.loc(cont_edges[0].term).cloned();
            let m = self.single_entry(ssa, loc, &cont_edges);
            continuation = Some(m.block);
        }
        if !post_dominates_all {
            self.invalidate();
            return Ok(vec![entry]);
        }
        let Some(continuation) = continuation else { return Ok(vec![entry]) };
        let mut new_regions = Vec::new();
        let mut empty: Vec<(BlockId, Vec<ValueId>)> = Vec::new();
        let mut regions: Vec<Vec<BlockId>> = Vec::new();
        for (br, e) in branch_regions.iter().zip(&entry_edges) {
            if br.is_empty() {
                let b = Self::new_block_after(ssa, self.hold, None, &[]);
                empty.push((b, Self::succ_operands(ssa, *e)));
                regions.push(vec![b]);
                continue;
            }
            let blocks = self.single_exit_branch_region(ssa, br, continuation, &mut empty);
            let sub_entry = blocks[0];
            let operands = Self::succ_operands(ssa, *e);
            for (o, n) in ssa.args(sub_entry).to_vec().into_iter().zip(operands) {
                ssa.replace_all_uses(o, n);
            }
            while !ssa.args(sub_entry).is_empty() {
                let i = ssa.args(sub_entry).len() - 1;
                ssa.erase_arg(sub_entry, i);
            }
            new_regions.push(sub_entry);
            regions.push(blocks);
        }
        let result_types: Vec<Type<'a>> = ssa.args(continuation).iter().map(|a| ssa.value_type(*a).clone()).collect();
        let at = terminator_at(ssa, entry);
        let op = Self::branch_region_op(ssa, at, et, &result_types, regions)?;
        self.drop_uses(ssa, et);
        ssa.erase(et);
        for (b, values) in empty {
            let loc = ssa.loc(op).cloned();
            Self::scf_yield(ssa, At::End(b), loc, &values);
        }
        for e in self.preds_of(continuation) {
            let user = e.term;
            let Some(block) = ssa.parent_block(user) else { continue };
            let operands = Self::succ_operands(ssa, Edge { term: user, index: 0 });
            let loc = ssa.loc(user).cloned();
            let at = terminator_at(ssa, block);
            Self::scf_yield(ssa, at, loc, &operands);
            self.drop_uses(ssa, user);
            ssa.erase(user);
        }
        let results: Vec<ValueId> = ssa.results(op).to_vec();
        for (o, n) in ssa.args(continuation).to_vec().into_iter().zip(results) {
            ssa.replace_all_uses(o, n);
        }
        ssa.splice(continuation, At::End(entry));
        self.erase_block(ssa, continuation);
        new_regions.push(entry);
        Ok(new_regions)
    }

    fn preconditions<O: LiftRegistry<'a>>(&self, ssa: &SSA<'a, O>) -> Result<(), Error> {
        let blocks: Vec<BlockId> = ssa.blocks(self.region).to_vec();
        for &b in &blocks {
            if !Self::reachable(ssa, self.region, b) {
                let name = ssa.first_op(b).map(|f| String::from(ssa.name(f))).unwrap_or_default();
                return Err(Error(format!("'{name}' op transformation does not support unreachable blocks")));
            }
        }
        for &b in &blocks {
            for top in ssa.block_ops(b) {
                for o in ssa.preorder(top) {
                    if ssa.successors(o).is_empty() {
                        continue;
                    }
                    if !mlirformat::is_branch_op(ssa, o) {
                        return Err(Error(format!("'{}' op transformation does not support terminators with successors not implementing BranchOpInterface", ssa.name(o))));
                    }
                    if !has_no_effect(ssa, o) {
                        return Err(Error(format!("'{}' op transformation does not support terminators with side effects", ssa.name(o))));
                    }
                    for i in 0..ssa.successors(o).len() {
                        if mlirformat::successor_operands(ssa, o, i as u32).is_some_and(|s| s.produced > 0) {
                            return Err(Error(format!("'{}' op transformation does not support operations with operation-produced successor operands", ssa.name(o))));
                        }
                    }
                }
            }
        }
        for &b in &blocks {
            if block_successors(ssa, b).len() <= 1 {
                continue;
            }
            let Some(t) = Self::term(ssa, b) else { continue };
            if ssa.get::<cf::CondBr<'a>>(t).is_none() && ssa.get::<cf::Switch<'a>>(t).is_none() {
                return Err(Error(format!("'{}' op cannot convert unknown control flow op to structured control flow", ssa.name(t))));
            }
        }
        Ok(())
    }
}

/// `region` lifted into structured control flow: whether it changed (upstream
/// `transformCFGToSCF`)
fn transform_cfg_to_scf<'a, O: LiftRegistry<'a>>(ssa: &mut SSA<'a, O>, region: RegionId) -> Result<bool, Error> {
    if ssa.blocks(region).len() <= 1 {
        return Ok(false);
    }
    let loc = ssa.region_parent(region).and_then(|o| ssa.loc(o).cloned());
    let hold = ssa.create_region();
    let mut s = Lift { region, loc, switch_values: Vec::new(), undef: Vec::new(), preds: BTreeMap::new(), dom: None, exits: Vec::new(), hold };
    for b in ssa.blocks(region).to_vec() {
        for top in ssa.block_ops(b).collect::<Vec<_>>() {
            for x in ssa.preorder(top).collect::<Vec<_>>() {
                if !ssa.successors(x).is_empty() {
                    s.add_uses(ssa, x);
                }
            }
        }
    }
    s.preconditions(ssa)?;
    for b in ssa.blocks(region).to_vec() {
        if !block_successors(ssa, b).is_empty() {
            continue;
        }
        if let Some(t) = Lift::term(ssa, b) {
            s.combine_exit(ssa, t);
        }
    }
    s.invalidate();
    let mut work = vec![ssa.blocks(region)[0]];
    while let Some(current) = work.pop() {
        let made = s.cycles(ssa, current)?;
        work.extend(made.iter().copied());
        if !made.is_empty() {
            s.invalidate();
        }
        let more = s.branches(ssa, current)?;
        work.extend(more);
    }
    ssa.drop_region(hold);
    Ok(true)
}

/// `lift-cf-to-scf`, on any op: the regions of each `func.func` with a body
pub struct LiftCfToScf;

impl<'a, O: LiftRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for LiftCfToScf {
    const NAME: &'static str = "lift-cf-to-scf";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let funcs: Vec<OpId> = ssa.postorder(op).into_iter().filter(|o| ssa.get::<func::FuncOp<'a>>(*o).is_some() && ssa.regions(*o).first().is_some_and(|r| !ssa.blocks(*r).is_empty())).collect();
        for f in funcs {
            let ops: Vec<OpId> = ssa.postorder(f).into_iter().collect();
            for o in ops {
                if !ssa.contains(o) || (ssa.parent_block(o).is_none() && o != f) {
                    continue;
                }
                for r in ssa.regions(o).to_vec() {
                    transform_cfg_to_scf(ssa, r)?;
                }
            }
        }
        Ok(())
    }
}
