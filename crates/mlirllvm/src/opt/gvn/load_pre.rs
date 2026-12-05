//! LLVM's `processNonLocalLoad`: a load whose block does not have what it reads, the blocks it
//! depends on found back up the predecessors (MemoryDependence's `getNonLocalPointerDependency`,
//! the address not translated through phis); where each has its value, the values joined by
//! phis (`ConstructSSAForLoadSet`, LLVM's `SSAUpdater`); where some does not, the load
//! computed where it is missing (`performLoopLoadPRE`: in the loop's preheader and its one
//! other block lacking it; `PerformLoadPRE`: in the one predecessor lacking it, a critical edge
//! to it split, `<pred>.<block>_crit_edge`), as `<name>.pre`, and joined.
//!
//! Not (yet): translating the address through phis, values of selects, calls and memory
//! intrinsics, a load speculated past what may not return (`isSafeToSpeculativelyExecute`),
//! the PRE of a gep's indices first.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::super::effects::memory_effects;
use super::super::loops::Loops;
use super::{Avail, Dep, MAX_DEPS, State};
use crate::ir::{BinOp, BlockId, ConstKind, Constant, FastMath, Function, Inst, InstId, Module, Op, Type, Value};

/// What a block the load depends on has (MemDep's `NonLocalDepResult`).
enum BlockDep {
    Def(InstId),
    Store(InstId),
    Unavailable,
}

/// LLVM's `AvailabilityState` of `IsValueFullyAvailableInBlock`.
#[derive(Clone, Copy, PartialEq)]
enum Fully {
    Unavailable,
    Available,
    Speculative,
}

/// LLVM's `MaxBBSpeculations`.
const MAX_SPECULATIONS: usize = 600;
/// LLVM's `MaxNumInsnsPerBlock`.
const MAX_INSTS_PER_BLOCK: usize = 100;

impl State<'_> {
    /// LLVM's `processNonLocalLoad` of load `i` in `b`: whether it went.
    pub(super) fn non_local_load(&mut self, f: &mut Function, b: BlockId, i: InstId, ptr: &Value, size: u64) -> bool {
        let Some(deps) = self.block_deps(f, b, i, ptr, size) else { return false };
        if deps.len() == 1 && matches!(deps[0].1, BlockDep::Unavailable) {
            return false;
        }
        // AnalyzeLoadAvailability
        let mut values: Vec<(BlockId, Avail)> = Vec::new();
        let mut unavailable: Vec<BlockId> = Vec::new();
        for (p, d) in deps {
            let a = match d {
                BlockDep::Def(x) => self.available(f, x, i),
                BlockDep::Store(x) => self.available_part(f, x, i),
                BlockDep::Unavailable => None,
            };
            match a {
                Some(a) => values.push((p, a)),
                None => unavailable.push(p),
            }
        }
        if values.is_empty() {
            return false;
        }
        if unavailable.is_empty() {
            let Some(v) = self.load_ssa(f, b, i, &values, &[]) else { return false };
            self.replace_load(f, i, v);
            return true;
        }
        self.loop_load_pre(f, b, i, ptr, &values, &unavailable) || self.load_pre(f, b, i, ptr, values, &unavailable)
    }

    /// The blocks up the predecessors of `b` with what load `i` depends on, the address made
    /// in none of them (or `None`).
    fn block_deps(&self, f: &Function, b: BlockId, i: InstId, ptr: &Value, size: u64) -> Option<Vec<(BlockId, BlockDep)>> {
        // the instructions the address is made of (through geps, casts and adds of a
        // constant): leaving a block, the address stays itself unless one made in that block is
        // something else
        let translatable = |op: &Op, args: &[Value]| match op {
            Op::Gep { .. } | Op::Cast(..) => true,
            Op::Bin(BinOp::Add, _) => args[1].as_const().is_some_and(|c| matches!(c.kind, ConstKind::Int(_))),
            _ => false,
        };
        let mut parts: Vec<InstId> = Vec::new();
        let mut work = vec![ptr.clone()];
        while let Some(Value::Inst(p)) = work.pop() {
            if parts.contains(&p) {
                continue;
            }
            parts.push(p);
            if translatable(&f.inst(p).op, &f.inst(p).args) {
                work.extend(f.inst(p).args.iter().cloned());
            }
        }
        let defined_in = |x: BlockId| parts.iter().any(|&p| self.uses.block(p) == Some(x) && !translatable(&f.inst(p).op, &f.inst(p).args));
        if defined_in(b) {
            return None;
        }
        let atomic = matches!(f.inst(i).op, Op::Load { atomic: Some(_), .. });
        let mut seen = vec![false; f.blocks.len()];
        let mut work: Vec<BlockId> = self.dt.preds(b).to_vec();
        let mut deps: Vec<(BlockId, BlockDep)> = Vec::new();
        while let Some(p) = work.pop() {
            if core::mem::replace(&mut seen[p.0 as usize], true) {
                continue;
            }
            if !self.dt.is_reachable(p) {
                return None;
            }
            match self.scan(f, p, None, ptr, size, atomic) {
                Dep::Def(d) => deps.push((p, BlockDep::Def(d))),
                Dep::Store(d) => deps.push((p, BlockDep::Store(d))),
                Dep::NonLocal if defined_in(p) => return None,
                // the entry: nothing in the function (MemDep's `NonFuncLocal`)
                Dep::NonLocal if self.dt.preds(p).is_empty() => deps.push((p, BlockDep::Unavailable)),
                Dep::NonLocal => work.extend(self.dt.preds(p).iter().copied()),
                Dep::Clobber | Dep::Other => deps.push((p, BlockDep::Unavailable)),
            }
            if deps.len() > MAX_DEPS {
                return None;
            }
        }
        Some(deps)
    }

    /// Load `i` replaced by `v` and gone; a phi made for it takes its name.
    fn replace_load(&mut self, f: &mut Function, i: InstId, v: Value) {
        self.uses.replace(f, i, &v);
        let name = f.inst_mut(i).name.take();
        if let Value::Inst(p) = v
            && f.is_phi(p)
            && name.is_some()
        {
            f.inst_mut(p).name = name;
        }
        self.uses.erase(f, i);
    }

    /// Each block's predecessors as LLVM lists them: the edges split first (their branches are
    /// the newest), then the others, the newest branch first.
    fn llvm_preds(preds: &[Vec<BlockId>], b: BlockId, newest: &[BlockId]) -> Vec<BlockId> {
        let mut ps: Vec<BlockId> = preds[b.0 as usize].iter().rev().copied().collect();
        ps.sort_by_key(|p| !newest.contains(p));
        ps
    }

    /// LLVM's `ConstructSSAForLoadSet` of load `i` in `b` (`SSAUpdater::GetValueInMiddleOfBlock`):
    /// the values of the blocks joined by phis where paths meet.
    fn load_ssa(&mut self, f: &mut Function, b: BlockId, i: InstId, values: &[(BlockId, Avail)], newest: &[BlockId]) -> Option<Value> {
        let ty = f.inst(i).ty.clone();
        // one value, of a block that dominates
        if let [(vb, a)] = values
            && *vb != b
            && self.dt.dominates(*vb, b)
        {
            let at = f.terminator(*vb)?;
            return self.materialize(f, a.clone(), &ty, *vb, at);
        }
        let mut avail: BTreeMap<BlockId, Value> = BTreeMap::new();
        for (vb, a) in values {
            if matches!(a, Avail::Value(Value::Const(Constant { kind: ConstKind::Undef, .. }))) || avail.contains_key(vb) {
                continue;
            }
            if *vb == b && *a == Avail::Value(Value::Inst(i)) {
                continue;
            }
            let at = f.terminator(*vb)?;
            let v = self.materialize(f, a.clone(), &ty, *vb, at)?;
            avail.insert(*vb, v);
        }
        let preds = f.predecessors();
        let mut ssa = Ssa { ty: ty.clone(), avail, end: BTreeMap::new(), new_phis: Vec::new(), preds, newest: newest.to_vec() };
        let load_name = f.inst(i).name.clone();
        // the blocks in the order LLVM makes their phis
        let mut order: Vec<BlockId> = Vec::new();
        let result = if ssa.avail.contains_key(&b) {
            // GetValueInMiddleOfBlock's hard case: the values at the ends of the predecessors
            let ps = ssa.phi_preds(f, b);
            for &p in &ps {
                for x in ssa.block_list(f, p) {
                    if !order.contains(&x) {
                        order.push(x);
                    }
                }
            }
            order.push(b);
            let mut incoming = Vec::new();
            for &p in &ps {
                let v = ssa.end_value(f, p);
                incoming.push(v);
            }
            if incoming.is_empty() {
                Value::Const(Constant::undef(ty.clone()))
            } else if incoming.iter().all(|v| *v == incoming[0]) {
                incoming[0].clone()
            } else if let Some(p) = existing_phi(f, b, &ps, &incoming) {
                Value::Inst(p)
            } else {
                let p = f.new_inst(Inst { op: Op::Phi { blocks: ps, fmf: FastMath::default() }, ty: ty.clone(), args: incoming, name: None });
                f.block_mut(b).insts.insert(0, p);
                ssa.new_phis.push((p, b));
                Value::Inst(p)
            }
        } else {
            order = ssa.block_list(f, b);
            ssa.end_value(f, b)
        };
        // the phis made, then those that join one value replaced by it
        let new_phis = ssa.new_phis;
        for &(p, pb) in &new_phis {
            self.uses.insert(f, p, pb);
        }
        let mut result = result;
        let mut gone: BTreeSet<InstId> = BTreeSet::new();
        loop {
            let mut again = false;
            for &(p, pb) in &new_phis {
                if gone.contains(&p) {
                    continue;
                }
                let me = Value::Inst(p);
                let mut same: Option<Value> = None;
                let mut trivial = true;
                for a in &f.inst(p).args {
                    if *a == me || same.as_ref() == Some(a) {
                        continue;
                    }
                    if same.is_some() {
                        trivial = false;
                        break;
                    }
                    same = Some(a.clone());
                }
                let replacement = if trivial {
                    Some(same.unwrap_or_else(|| Value::Const(Constant::undef(ty.clone()))))
                } else {
                    let Op::Phi { blocks, .. } = &f.inst(p).op else { continue };
                    let (blocks, args) = (blocks.clone(), f.inst(p).args.clone());
                    existing_phi(f, pb, &blocks, &args).filter(|&e| e != p).map(Value::Inst)
                };
                let Some(r) = replacement else { continue };
                self.uses.replace(f, p, &r);
                if result == me {
                    result = r;
                }
                self.uses.erase(f, p);
                gone.insert(p);
                again = true;
            }
            if !again {
                break;
            }
        }
        // the phis left: of the load's name (LLVM's `ProtoName`), made unique while the load
        // has it
        if let Some(n) = load_name {
            let mut names = f.names();
            let mut left: Vec<(InstId, BlockId)> = new_phis.iter().copied().filter(|(p, _)| !gone.contains(p)).collect();
            left.sort_by_key(|(_, pb)| order.iter().position(|x| x == pb).unwrap_or(usize::MAX));
            for &(p, _) in &left {
                {
                    let u = f.unique_name(&n, &mut names);
                    f.inst_mut(p).name = Some(u);
                }
            }
        }
        Some(result)
    }

    /// LLVM's `IsValueFullyAvailableInBlock`.
    fn fully_available(&self, f: &Function, preds: &[Vec<BlockId>], bb: BlockId, states: &mut BTreeMap<BlockId, Fully>) -> bool {
        let mut work = vec![bb];
        let mut unavailable = None;
        let mut new = 0;
        while let Some(cur) = work.pop() {
            match states.get(&cur) {
                Some(Fully::Unavailable) => {
                    unavailable = Some(cur);
                    break;
                }
                Some(_) => continue,
                None => {}
            }
            states.insert(cur, Fully::Speculative);
            new += 1;
            let ps = Self::llvm_preds(preds, cur, &[]);
            if new > MAX_SPECULATIONS || ps.is_empty() {
                states.insert(cur, Fully::Unavailable);
                unavailable = Some(cur);
                break;
            }
            work.extend(ps);
        }
        // the speculation fixed: unavailable down from where it failed, else available
        let fix = |state: Fully, start: Vec<BlockId>, states: &mut BTreeMap<BlockId, Fully>| {
            let mut work = start;
            while let Some(x) = work.pop() {
                if let Some(s) = states.get_mut(&x)
                    && *s == Fully::Speculative
                {
                    *s = state;
                    work.extend(f.successors(x));
                }
            }
        };
        if let Some(u) = unavailable {
            fix(Fully::Unavailable, f.successors(u), states);
        }
        fix(Fully::Available, vec![bb], states);
        states.get(&bb) == Some(&Fully::Available)
    }

    /// LLVM's `findLoadToHoistIntoPred`: a load the same as `i` at the top of the other
    /// successor of `pred`, depending on nothing there.
    fn load_to_hoist(&self, f: &Function, module: &Module, preds: &[Vec<BlockId>], pred: BlockId, load_bb: BlockId, i: InstId) -> Option<InstId> {
        let t = f.terminator(pred)?;
        let Op::CondBr(a, c) = f.inst(t).op else { return None };
        let succ = if a == load_bb { c } else { a };
        if preds[succ.0 as usize].len() != 1 {
            return None;
        }
        let me = f.inst(i);
        let mut left = MAX_INSTS_PER_BLOCK;
        for &x in &f.block(succ).insts {
            left -= 1;
            if left == 0 {
                return None;
            }
            let o = f.inst(x);
            if o.op != me.op || o.ty != me.ty || o.args != me.args {
                continue;
            }
            let size = self.layout.store_size(&o.ty).ok()?;
            let atomic = matches!(o.op, Op::Load { atomic: Some(_), .. });
            let local = !matches!(self.scan(f, succ, Some(x), &o.args[0], size, atomic), Dep::NonLocal);
            if !local && !self.after_implicit_control_flow(f, module, succ, x) {
                return Some(x);
            }
            return None;
        }
        None
    }

    /// LLVM's `SplitCriticalEdge` of `pred` -> `succ`: a new block after `pred` that jumps to
    /// `succ`, named `<pred>.<succ>_crit_edge`.
    fn split_edge(&mut self, f: &mut Function, pred: BlockId, succ: BlockId) -> Option<BlockId> {
        let t = f.terminator(pred)?;
        if f.inst(t).op.successors().iter().filter(|&&s| s == succ).count() != 1 {
            return None;
        }
        let base = format!("{}.{}_crit_edge", f.block(pred).name.clone().unwrap_or_default(), f.block(succ).name.clone().unwrap_or_default());
        let mut names = f.names();
        let name = f.unique_name(&base, &mut names);
        let nb = f.new_block(Some(name));
        let at = f.layout.iter().position(|&x| x == pred)?;
        f.layout.insert(at + 1, nb);
        let br = f.push(nb, Inst { op: Op::Br(succ), ty: Type::Void, args: Vec::new(), name: None });
        self.uses.insert(f, br, nb);
        let swap = |x: &mut BlockId| {
            if *x == succ {
                *x = nb;
            }
        };
        match &mut f.inst_mut(t).op {
            Op::Br(x) => swap(x),
            Op::CondBr(x, y) => {
                swap(x);
                swap(y);
            }
            Op::Switch { default, cases } => {
                swap(default);
                cases.iter_mut().for_each(|c| swap(&mut c.1));
            }
            Op::Invoke { normal, unwind, .. } => {
                swap(normal);
                swap(unwind);
            }
            _ => return None,
        }
        for &p in &f.block(succ).insts.clone() {
            let Op::Phi { blocks, .. } = &mut f.inst_mut(p).op else { break };
            for x in blocks.iter_mut() {
                if *x == pred {
                    *x = nb;
                }
            }
        }
        self.cfg_changed = true;
        Some(nb)
    }

    /// The address `ptr` of the load in `cur` at the end of `pred` (LLVM's
    /// `PHITransAddr::translateWithInsertion`, without inserting): a phi of `cur` its value
    /// from there; what is made elsewhere itself.
    fn translate_ptr(&self, f: &Function, ptr: &Value, cur: BlockId, pred: BlockId) -> Option<Value> {
        let Value::Inst(p) = ptr else { return Some(ptr.clone()) };
        if self.uses.block(*p) != Some(cur) {
            return Some(ptr.clone());
        }
        let Op::Phi { blocks, .. } = &f.inst(*p).op else { return None };
        let k = blocks.iter().position(|&x| x == pred)?;
        Some(f.inst(*p).args[k].clone())
    }

    /// LLVM's `PerformLoadPRE` of load `i` in `b`.
    fn load_pre(&mut self, f: &mut Function, b: BlockId, i: InstId, ptr: &Value, values: Vec<(BlockId, Avail)>, unavailable: &[BlockId]) -> bool {
        let module = self.captures.module;
        let preds = f.predecessors();
        let mut must_be_safe = self.after_implicit_control_flow(f, module, b, i);
        let mut load_bb = b;
        while let [p] = preds[load_bb.0 as usize][..] {
            if p == b || unavailable.contains(&p) || f.successors(p).len() != 1 {
                return false;
            }
            let t = f.terminator(p).expect("a terminator");
            must_be_safe |= self.after_implicit_control_flow(f, module, p, t);
            load_bb = p;
        }
        let mut states: BTreeMap<BlockId, Fully> = BTreeMap::new();
        for (vb, _) in &values {
            states.insert(*vb, Fully::Available);
        }
        for &u in unavailable {
            states.insert(u, Fully::Unavailable);
        }
        let mut pred_loads: Vec<(BlockId, Option<Value>)> = Vec::new();
        let mut split: Vec<BlockId> = Vec::new();
        let mut hoist: Vec<(BlockId, InstId)> = Vec::new();
        let lands = f.block(load_bb).insts.first().is_some_and(|&x| matches!(f.inst(x).op, Op::LandingPad { .. }));
        for pred in Self::llvm_preds(&preds, load_bb, &[]) {
            if self.fully_available(f, &preds, pred, &mut states) {
                continue;
            }
            if f.successors(pred).len() != 1 {
                // an edge of an indirectbr cannot be split
                if f.terminator(pred).is_some_and(|t| matches!(f.inst(t).op, Op::IndirectBr(_))) {
                    return false;
                }
                if lands {
                    return false;
                }
                // a back edge
                if self.dt.dominates(load_bb, pred) {
                    return false;
                }
                match self.load_to_hoist(f, module, &preds, pred, load_bb, i) {
                    Some(l) => hoist.push((pred, l)),
                    None => split.push(pred),
                }
            } else {
                pred_loads.push((pred, None));
            }
        }
        if pred_loads.len() + split.len() > 1 {
            return false;
        }
        // LLVM proves the load safe to speculate (`isSafeToSpeculativelyExecute`): not here
        if must_be_safe {
            return false;
        }
        let mut newest = Vec::new();
        for &p in &split {
            let Some(nb) = self.split_edge(f, p, load_bb) else { return false };
            newest.push(nb);
            pred_loads.push((nb, None));
        }
        for &(p, _) in &hoist {
            pred_loads.push((p, None));
        }
        let preds_now = f.predecessors();
        for (p, slot) in pred_loads.iter_mut() {
            let mut addr = Some(ptr.clone());
            let mut cur = b;
            while cur != load_bb {
                let up = preds_now[cur.0 as usize][0];
                addr = addr.and_then(|a| self.translate_ptr(f, &a, cur, up));
                cur = up;
            }
            addr = addr.and_then(|a| self.translate_ptr(f, &a, load_bb, *p));
            let Some(a) = addr else { return !split.is_empty() };
            *slot = a.into();
        }
        let loads: Vec<(BlockId, Value)> = pred_loads.into_iter().map(|(p, a)| (p, a.expect("translated"))).collect();
        self.partially_redundant(f, b, i, values, &loads, &hoist, &newest)
    }

    /// LLVM's `performLoopLoadPRE` of load `i` in `b`.
    fn loop_load_pre(&mut self, f: &mut Function, b: BlockId, i: InstId, ptr: &Value, values: &[(BlockId, Avail)], unavailable: &[BlockId]) -> bool {
        // only of a loop's header
        if !self.dt.preds(b).iter().any(|&p| self.dt.dominates(b, p)) {
            return false;
        }
        let loops = Loops::of(f, self.dt);
        let Some(k) = loops.loop_of(b) else { return false };
        let l = &loops.all[k];
        if l.header != b {
            return false;
        }
        let Some(preheader) = loops.preheader(f, self.dt, k) else { return false };
        let [latch] = l.latches[..] else { return false };
        if matches!(ptr, Value::Inst(p) if self.uses.block(*p).is_some_and(|pb| l.contains(pb))) {
            return false;
        }
        let module = self.captures.module;
        if self.after_implicit_control_flow(f, module, b, i) {
            return false;
        }
        let mut loop_block = None;
        for &u in unavailable {
            if !l.contains(u) {
                continue;
            }
            if loop_block.is_some() || loops.loop_of(u) != Some(k) || self.dt.dominates(u, latch) {
                return false;
            }
            let Some(t) = f.terminator(u) else { return false };
            if matches!(f.inst(t).op, Op::Invoke { .. }) {
                return false;
            }
            loop_block = Some(u);
        }
        let Some(lb) = loop_block else { return false };
        if can_be_freed(f, module, ptr) {
            return false;
        }
        let loads = vec![(lb, ptr.clone()), (preheader, ptr.clone())];
        self.partially_redundant(f, b, i, values.to_vec(), &loads, &[], &[])
    }

    /// LLVM's `eliminatePartiallyRedundantLoad`: a copy of load `i` (`<name>.pre`) at the end of
    /// each block of `loads`, from its address, in place of a load the same hoisted there; then
    /// the values joined.
    #[allow(clippy::too_many_arguments)]
    fn partially_redundant(&mut self, f: &mut Function, b: BlockId, i: InstId, mut values: Vec<(BlockId, Avail)>, loads: &[(BlockId, Value)], hoist: &[(BlockId, InstId)], newest: &[BlockId]) -> bool {
        let base = format!("{}.pre", f.inst(i).name.clone().unwrap_or_default());
        for (ub, ptr) in loads {
            let mut names = f.names();
            let name = f.unique_name(&base, &mut names);
            let inst = Inst { op: f.inst(i).op.clone(), ty: f.inst(i).ty.clone(), args: vec![ptr.clone()], name: Some(name) };
            let Some(t) = f.terminator(*ub) else { return false };
            let n = f.new_inst(inst);
            let insts = &mut f.block_mut(*ub).insts;
            let at = insts.iter().position(|&x| x == t).expect("in its block");
            insts.insert(at, n);
            self.uses.insert(f, n, *ub);
            values.push((*ub, Avail::Value(Value::Inst(n))));
            if let Some(&(_, old)) = hoist.iter().find(|(p, _)| p == ub) {
                let v = Value::Inst(n);
                self.uses.replace(f, old, &v);
                for (_, a) in values.iter_mut() {
                    if *a == Avail::Value(Value::Inst(old)) {
                        *a = Avail::Value(v.clone());
                    }
                }
                self.uses.erase(f, old);
            }
        }
        let Some(v) = self.load_ssa(f, b, i, &values, newest) else { return false };
        self.replace_load(f, i, v);
        true
    }
}

/// The SSA a load's values make (LLVM's `SSAUpdater`), phis made where paths meet.
struct Ssa {
    ty: Type,
    avail: BTreeMap<BlockId, Value>,
    /// The value at the end of each block looked at.
    end: BTreeMap<BlockId, Value>,
    new_phis: Vec<(InstId, BlockId)>,
    preds: Vec<Vec<BlockId>>,
    newest: Vec<BlockId>,
}

impl Ssa {
    /// A block's predecessors in the order of its phis, if it has one, else LLVM's.
    fn phi_preds(&self, f: &Function, b: BlockId) -> Vec<BlockId> {
        if let Some(&p) = f.block(b).insts.first()
            && let Op::Phi { blocks, .. } = &f.inst(p).op
        {
            return blocks.clone();
        }
        State::llvm_preds(&self.preds, b, &self.newest)
    }

    /// The blocks a query of the value at the end of `b` looks at, in the order LLVM makes
    /// their phis (`SSAUpdaterImpl::BuildBlockList`): back from `b` to the blocks with values,
    /// then the post-order of a walk forward from those.
    fn block_list(&self, f: &Function, b: BlockId) -> Vec<BlockId> {
        // 0 unvisited, -1 on the stack, -2 its successors pushed, else numbered
        let mut num: BTreeMap<BlockId, i32> = BTreeMap::new();
        num.insert(b, 0);
        let mut work = vec![b];
        let mut roots = Vec::new();
        while let Some(x) = work.pop() {
            for p in self.phi_preds(f, x) {
                if num.contains_key(&p) {
                    continue;
                }
                num.insert(p, 0);
                if self.avail.contains_key(&p) {
                    roots.push(p);
                } else {
                    work.push(p);
                }
            }
        }
        let mut list = Vec::new();
        let mut next = 1;
        // the roots all on the stack first, the last found deepest
        let mut stack = Vec::new();
        while let Some(r) = roots.pop() {
            num.insert(r, -1);
            stack.push(r);
        }
        while let Some(&x) = stack.last() {
            if num[&x] == -2 {
                num.insert(x, next);
                next += 1;
                if !self.avail.contains_key(&x) {
                    list.push(x);
                }
                stack.pop();
                continue;
            }
            num.insert(x, -2);
            for s in f.successors(x) {
                if num.get(&s) == Some(&0) {
                    num.insert(s, -1);
                    stack.push(s);
                }
            }
        }
        list
    }

    /// The value at the end of `b` (`SSAUpdater::GetValueAtEndOfBlock`).
    fn end_value(&mut self, f: &mut Function, b: BlockId) -> Value {
        if let Some(v) = self.avail.get(&b) {
            return v.clone();
        }
        if let Some(v) = self.end.get(&b) {
            return v.clone();
        }
        let ps = self.phi_preds(f, b);
        if ps.is_empty() {
            return Value::Const(Constant::undef(self.ty.clone()));
        }
        if let [p] = ps[..] {
            self.end.insert(b, Value::Const(Constant::undef(self.ty.clone())));
            let v = self.end_value(f, p);
            self.end.insert(b, v.clone());
            return v;
        }
        let p = f.new_inst(Inst { op: Op::Phi { blocks: ps.clone(), fmf: FastMath::default() }, ty: self.ty.clone(), args: Vec::new(), name: None });
        f.block_mut(b).insts.insert(0, p);
        self.new_phis.push((p, b));
        self.end.insert(b, Value::Inst(p));
        let mut args = Vec::new();
        for &q in &ps {
            args.push(self.end_value(f, q));
        }
        f.inst_mut(p).args = args;
        Value::Inst(p)
    }
}

/// A phi of `b` there already, of these incoming values (LLVM's `IsEquivalentPHI`).
fn existing_phi(f: &Function, b: BlockId, blocks: &[BlockId], args: &[Value]) -> Option<InstId> {
    f.block(b).insts.iter().copied().take_while(|&x| f.is_phi(x)).find(|&x| {
        let Op::Phi { blocks: bs, .. } = &f.inst(x).op else { return false };
        bs.len() == blocks.len() && blocks.iter().zip(args).all(|(pb, a)| bs.iter().position(|y| y == pb).is_some_and(|k| f.inst(x).args[k] == *a))
    })
}

/// LLVM's `Value::canBeFreed` of a pointer (no garbage collection).
fn can_be_freed(f: &Function, module: &Module, ptr: &Value) -> bool {
    match ptr {
        Value::Const(_) => false,
        Value::Inst(p) => !matches!(f.inst(*p).op, Op::Alloca { .. }),
        Value::Arg(k) => {
            let a = &f.params[*k as usize].attrs;
            if ["byval", "byref", "inalloca", "preallocated", "sret"].iter().any(|x| a.get(x).is_some()) {
                return false;
            }
            let mut attrs: Vec<String> = f.suffix.clone();
            for g in &f.groups {
                if let Some(x) = module.attr_groups.get(g) {
                    attrs.extend(x.iter().cloned());
                }
            }
            if module.fn_has(f, "nofree") || !memory_effects(&attrs).0 {
                return false;
            }
            let reads_only = a.get("readonly").is_some() || a.get("readnone").is_some();
            !((a.get("nofree").is_some() || reads_only) && a.get("noalias").is_some())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn load_pre() {
        check("gvn", include_str!("../../../tests/opt/gvn/loadpre.ll"), include_str!("../../../tests/opt/gvn/loadpre.expected.ll"));
    }
}
