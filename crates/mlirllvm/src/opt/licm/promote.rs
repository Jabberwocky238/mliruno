//! LLVM's `promoteLoopAccessesToScalars` (the end of `LoopInvariantCodeMotion::runOnLoop`): a
//! location the loop loads and stores through loop-invariant pointers, and nothing else in it
//! touches, is kept in a register while it runs: loaded once in the preheader
//! (`<ptr>.promoted`) if a load needs it, stored once in each exit if storing there is safe.
//!
//! The candidates are LLVM's `collectPromotionCandidates`: the loop's loads and stores of
//! invariant pointers gathered into alias sets as its `AliasSetTracker` does (with
//! [`super::super::basicaa`]), the must-alias ones that store, with no other access in the loop
//! that may write them (one that may read them leaves only the loads to promote). The values
//! are joined by LLVM's `SSAUpdater` (`phi`s named after the first access's value) and taken
//! out of the loop through LCSSA `phi`s.
//!
//! Not (yet): `isNotCapturedBeforeOrInLoop` for objects other than `alloca`s, dereferenceable
//! arguments, `SSAUpdater`'s reuse of existing `phi`s, AA metadata.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::super::basicaa::{self, Alias};
use super::super::dom::DomTree;
use super::super::fold;
use super::super::loops::Loops;
use super::super::simplifycfg::value_name;
use crate::codegen::Layout;
use crate::ir::{
    Atomic, BlockId, Constant, Function, Inst, InstId, Module, Op, Ordering, Type, Value,
};

/// A size for an access of unknown size.
const UNKNOWN_SIZE: u64 = 1 << 40;

/// Whether storing in the exits is safe (LLVM's `StoreSafety`).
#[derive(Clone, Copy, PartialEq)]
enum StoreSafety {
    Safe,
    Unsafe,
    Unknown,
}

/// An alias set of LLVM's `AliasSetTracker`: its locations (pointer, size), whether they all
/// must alias, whether it writes and reads.
struct AliasSet {
    locs: Vec<(Value, u64)>,
    must: bool,
    writes: bool,
    reads: bool,
}

/// What an instruction may do to a location: (writes, reads).
type ModRef = (bool, bool);

pub(super) struct Promoter<'a> {
    pub(super) module: &'a Module,
    pub(super) layout: &'a Layout,
}

/// LLVM's `SSAUpdater` of one value: what each block has at its end; new `phi`s are named
/// `name`.
pub(super) struct Ssa {
    ty: Type,
    name: String,
    avail: BTreeMap<BlockId, Value>,
}

/// A block of `SSAUpdaterImpl`'s search (its `BBInfo`).
struct Info {
    bb: Option<BlockId>,
    avail: Option<Value>,
    def: Option<usize>,
    idom: Option<usize>,
    num: i64,
    preds: Vec<usize>,
}

impl Info {
    fn new(bb: Option<BlockId>, avail: Option<Value>, me: usize) -> Info {
        let def = avail.is_some().then_some(me);
        Info { bb, avail, def, idom: None, num: 0, preds: Vec::new() }
    }
}

/// What changes the function as values are promoted: each instruction's block, the names.
pub(super) struct Edit<'f> {
    pub(super) f: &'f mut Function,
    at: Vec<Option<BlockId>>,
    names: alloc::collections::BTreeSet<String>,
}

impl<'f> Edit<'f> {
    /// The edit of `f`: each instruction's block, the names it has.
    pub(super) fn new(f: &'f mut Function) -> Edit<'f> {
        let names = f.names();
        let mut at = vec![None; f.insts.len()];
        for (b, i) in f.walk() {
            at[i.0 as usize] = Some(b);
        }
        Edit { f, at, names }
    }

    pub(super) fn block_of(&self, i: InstId) -> Option<BlockId> {
        self.at.get(i.0 as usize).copied().flatten()
    }

    /// `inst` inserted in `b` at `pos`.
    pub(super) fn insert(&mut self, b: BlockId, pos: usize, inst: Inst) -> InstId {
        let i = self.f.new_inst(inst);
        self.f.block_mut(b).insts.insert(pos, i);
        self.at.resize(self.f.insts.len(), None);
        self.at[i.0 as usize] = Some(b);
        i
    }

    pub(super) fn name(&mut self, base: &str) -> Option<String> {
        if base.is_empty() {
            return None;
        }
        Some(self.f.unique_name(base, &mut self.names))
    }

    pub(super) fn erase(&mut self, i: InstId) {
        if let Some(b) = self.block_of(i) {
            self.f.remove(b, i);
            self.at[i.0 as usize] = None;
            if let Some(n) = self.f.inst_mut(i).name.take() {
                self.names.remove(&n);
            }
        }
    }

    /// A block's predecessors as LLVM lists them: its first `phi`'s, or the use list's.
    pub(super) fn preds(&self, dt: &DomTree, b: BlockId) -> Vec<BlockId> {
        if let Some(&first) = self.f.block(b).insts.first()
            && let Op::Phi { blocks, .. } = &self.f.inst(first).op
        {
            return blocks.clone();
        }
        dt.preds(b).iter().rev().copied().collect()
    }

    /// A `phi` of no incoming values at the front of `b`.
    fn empty_phi(&mut self, b: BlockId, ty: &Type, name: &str) -> InstId {
        let name = self.name(name);
        self.insert(b, 0, Inst { op: Op::Phi { blocks: Vec::new(), fmf: Default::default() }, ty: ty.clone(), args: Vec::new(), name })
    }
}

impl Ssa {
    /// `Initialize`: of values of `ty`, new `phi`s named `name`.
    pub(super) fn new(ty: Type, name: String) -> Ssa {
        Ssa { ty, name, avail: BTreeMap::new() }
    }

    /// `AddAvailableValue`.
    pub(super) fn add(&mut self, b: BlockId, v: Value) {
        self.avail.insert(b, v);
    }

    /// `HasValueForBlock`.
    pub(super) fn has(&self, b: BlockId) -> bool {
        self.avail.contains_key(&b)
    }

    /// `RewriteUse`: operand `n` of `u` the value there (of a `phi`, at the end of the block
    /// it comes from).
    pub(super) fn rewrite_use(&mut self, e: &mut Edit<'_>, dt: &DomTree, u: InstId, n: usize) {
        let v = match &e.f.inst(u).op {
            Op::Phi { blocks, .. } => {
                let b = blocks[n];
                self.at_end(e, dt, b)
            }
            _ => {
                let Some(b) = e.block_of(u) else { return };
                self.in_middle(e, dt, b)
            }
        };
        e.f.inst_mut(u).args[n] = v;
    }

    fn poison(&self) -> Value {
        Value::Const(Constant::poison(self.ty.clone()))
    }

    /// `GetValueAtEndOfBlock`.
    fn at_end(&mut self, e: &mut Edit<'_>, dt: &DomTree, b: BlockId) -> Value {
        if let Some(v) = self.avail.get(&b) {
            return v.clone();
        }
        self.get_value(e, dt, b)
    }

    /// `GetValueInMiddleOfBlock`.
    fn in_middle(&mut self, e: &mut Edit<'_>, dt: &DomTree, b: BlockId) -> Value {
        if !self.avail.contains_key(&b) {
            return self.at_end(e, dt, b);
        }
        let preds = e.preds(dt, b);
        let mut values: Vec<(BlockId, Value)> = Vec::new();
        for p in preds {
            let v = self.at_end(e, dt, p);
            values.push((p, v));
        }
        if values.is_empty() {
            return self.poison();
        }
        if values.iter().all(|(_, v)| *v == values[0].1) {
            return values[0].1.clone();
        }
        // an existing phi of the same incoming values
        for &x in &e.f.block(b).insts {
            let Op::Phi { blocks, .. } = &e.f.inst(x).op else { break };
            let args = &e.f.inst(x).args;
            if blocks.len() == values.len() && blocks.iter().zip(args).all(|(pb, a)| values.iter().any(|(vb, v)| vb == pb && v == a)) {
                return Value::Inst(x);
            }
        }
        let name = self.name.clone();
        let phi = e.empty_phi(b, &self.ty, &name);
        let (blocks, args): (Vec<BlockId>, Vec<Value>) = values.into_iter().unzip();
        e.f.inst_mut(phi).args = args;
        if let Op::Phi { blocks: bs, .. } = &mut e.f.inst_mut(phi).op {
            *bs = blocks;
        }
        // simplifyInstruction of the phi: of one value (and itself)
        if let Some(v) = simple_phi(e, dt, phi) {
            e.erase(phi);
            return v;
        }
        Value::Inst(phi)
    }

    /// `SSAUpdaterImpl::GetValue`.
    fn get_value(&mut self, e: &mut Edit<'_>, dt: &DomTree, bb: BlockId) -> Value {
        let mut infos: Vec<Info> = vec![Info::new(Some(bb), None, 0)];
        let mut map: BTreeMap<BlockId, usize> = BTreeMap::new();
        map.insert(bb, 0);
        let mut work = vec![0usize];
        let mut roots: Vec<usize> = Vec::new();
        // BuildBlockList: backward from bb to the blocks with values
        while let Some(x) = work.pop() {
            let preds = e.preds(dt, infos[x].bb.expect("a block"));
            let mut ps = Vec::with_capacity(preds.len());
            for p in preds {
                if let Some(&y) = map.get(&p) {
                    ps.push(y);
                    continue;
                }
                let y = infos.len();
                infos.push(Info::new(Some(p), self.avail.get(&p).cloned(), y));
                map.insert(p, y);
                ps.push(y);
                if infos[y].avail.is_some() {
                    roots.push(y);
                } else {
                    work.push(y);
                }
            }
            infos[x].preds = ps;
        }
        let pe = infos.len();
        infos.push(Info::new(None, None, pe));
        let mut num = 1i64;
        while let Some(r) = roots.pop() {
            infos[r].idom = Some(pe);
            infos[r].num = -1;
            work.push(r);
        }
        let mut list: Vec<usize> = Vec::new();
        while let Some(&x) = work.last() {
            if infos[x].num == -2 {
                infos[x].num = num;
                num += 1;
                if infos[x].avail.is_none() {
                    list.push(x);
                }
                work.pop();
                continue;
            }
            infos[x].num = -2;
            for s in e.f.successors(infos[x].bb.expect("a block")) {
                let Some(&y) = map.get(&s) else { continue };
                if infos[y].num != 0 {
                    continue;
                }
                infos[y].num = -1;
                work.push(y);
            }
        }
        infos[pe].num = num;
        if list.is_empty() {
            let v = self.poison();
            self.avail.insert(bb, v.clone());
            return v;
        }
        // FindDominators
        loop {
            let mut changed = false;
            for &x in list.iter().rev() {
                let mut new: Option<usize> = None;
                for k in 0..infos[x].preds.len() {
                    let p = infos[x].preds[k];
                    if infos[p].num == 0 {
                        let v = self.poison();
                        infos[p].avail = Some(v.clone());
                        self.avail.insert(infos[p].bb.expect("a block"), v);
                        infos[p].def = Some(p);
                        infos[p].num = infos[pe].num;
                        infos[pe].num += 1;
                    }
                    new = Some(match new {
                        None => p,
                        Some(n) => intersect(&infos, n, p),
                    });
                }
                if let Some(n) = new
                    && infos[x].idom != Some(n)
                {
                    infos[x].idom = Some(n);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // FindPHIPlacement
        loop {
            let mut changed = false;
            for &x in list.iter().rev() {
                if infos[x].def == Some(x) {
                    continue;
                }
                let Some(idom) = infos[x].idom else { continue };
                let mut new_def = infos[idom].def;
                if infos[x].preds.iter().any(|&p| in_frontier(&infos, p, idom)) {
                    new_def = Some(x);
                }
                if new_def != infos[x].def {
                    infos[x].def = new_def;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        // FindAvailableVals
        let mut new_phis: Vec<InstId> = Vec::new();
        for &x in &list {
            if infos[x].def != Some(x) {
                continue;
            }
            // FindSingularVal
            let pv = |infos: &Vec<Info>, p: usize| infos[p].def.and_then(|d| infos[d].avail.clone());
            if let Some(&p0) = infos[x].preds.first()
                && let Some(s) = pv(&infos, p0)
                && infos[x].preds.iter().all(|&p| pv(&infos, p).as_ref() == Some(&s))
            {
                self.avail.insert(infos[x].bb.expect("a block"), s.clone());
                infos[x].avail = Some(s);
                infos[x].def = infos[p0].def;
                continue;
            }
            let b = infos[x].bb.expect("a block");
            let name = self.name.clone();
            let phi = e.empty_phi(b, &self.ty, &name);
            new_phis.push(phi);
            infos[x].avail = Some(Value::Inst(phi));
            self.avail.insert(b, Value::Inst(phi));
        }
        for &x in list.iter().rev() {
            let b = infos[x].bb.expect("a block");
            if infos[x].def != Some(x) {
                if let Some(v) = infos[x].def.and_then(|d| infos[d].avail.clone()) {
                    self.avail.insert(b, v);
                }
                continue;
            }
            let Some(Value::Inst(phi)) = infos[x].avail.clone() else { continue };
            if !new_phis.contains(&phi) || !e.f.inst(phi).args.is_empty() {
                continue;
            }
            for k in 0..infos[x].preds.len() {
                let p = infos[x].preds[k];
                let pb = infos[p].bb.expect("a block");
                let d = if infos[p].def != Some(p) { infos[p].def.unwrap_or(p) } else { p };
                let v = infos[d].avail.clone().unwrap_or_else(|| self.poison());
                e.f.inst_mut(phi).args.push(v);
                if let Op::Phi { blocks, .. } = &mut e.f.inst_mut(phi).op {
                    blocks.push(pb);
                }
            }
        }
        let x = map[&bb];
        infos[x].def.and_then(|d| infos[d].avail.clone()).unwrap_or_else(|| self.poison())
    }
}

/// `IntersectDominators`.
fn intersect(infos: &[Info], a: usize, b: usize) -> usize {
    let (mut a, mut b) = (a, b);
    while a != b {
        while infos[a].num < infos[b].num {
            match infos[a].idom {
                Some(i) => a = i,
                None => return b,
            }
        }
        while infos[b].num < infos[a].num {
            match infos[b].idom {
                Some(i) => b = i,
                None => return a,
            }
        }
    }
    a
}

/// `IsDefInDomFrontier`.
fn in_frontier(infos: &[Info], pred: usize, idom: usize) -> bool {
    let mut p = Some(pred);
    while let Some(x) = p {
        if x == idom {
            return false;
        }
        if infos[x].def == Some(x) {
            return true;
        }
        p = infos[x].idom;
    }
    false
}

/// `simplifyPHINode`: a `phi` of one value (and itself, and `undef`s if the value dominates it).
fn simple_phi(e: &Edit<'_>, dt: &DomTree, phi: InstId) -> Option<Value> {
    let me = Value::Inst(phi);
    let mut common: Option<Value> = None;
    let mut undef = false;
    for a in &e.f.inst(phi).args {
        if *a == me {
            continue;
        }
        if a.as_const().is_some_and(|c| fold::is_undef(c) || fold::is_poison(c)) {
            undef = true;
            continue;
        }
        match &common {
            None => common = Some(a.clone()),
            Some(c) if c == a => {}
            Some(_) => return None,
        }
    }
    let common = common?;
    if undef
        && let Value::Inst(d) = common
    {
        let (db, pb) = (e.block_of(d)?, e.block_of(phi)?);
        if db == pb || !dt.dominates(db, pb) {
            return None;
        }
    }
    Some(common)
}

/// The object a pointer is into (`getUnderlyingObject`, through `getelementptr`s and casts).
fn underlying(f: &Function, p: &Value) -> Value {
    let mut p = p.clone();
    for _ in 0..6 {
        let Value::Inst(i) = p else { break };
        match &f.inst(i).op {
            Op::Gep { .. } | Op::Cast(crate::ir::CastOp::BitCast | crate::ir::CastOp::AddrSpaceCast, _) => p = f.inst(i).args[0].clone(),
            _ => break,
        }
    }
    p
}

/// Whether an `alloca`'s address is only ever loaded from and stored to (through
/// `getelementptr`s and casts): nothing else can see it.
fn uncaptured_alloca(f: &Function, object: &Value) -> bool {
    let Value::Inst(a) = object else { return false };
    if !matches!(f.inst(*a).op, Op::Alloca { .. }) {
        return false;
    }
    let mut work = vec![object.clone()];
    let mut seen = vec![object.clone()];
    while let Some(v) = work.pop() {
        for u in f.users(&v) {
            let inst = f.inst(u);
            match &inst.op {
                Op::Load { .. } => {}
                Op::Store { .. } if inst.args[0] != v => {}
                Op::Gep { .. } | Op::Cast(crate::ir::CastOp::BitCast, _) => {
                    let x = Value::Inst(u);
                    if !seen.contains(&x) {
                        seen.push(x.clone());
                        work.push(x);
                    }
                }
                _ => return false,
            }
        }
    }
    true
}

impl Promoter<'_> {
    fn call_attrs(&self, f: &Function, i: InstId) -> Vec<String> {
        super::call_attrs(self.module, f, i)
    }

    /// `isGuaranteedToTransferExecutionToSuccessor`.
    fn transfers(&self, f: &Function, i: InstId) -> bool {
        let inst = f.inst(i);
        match &inst.op {
            Op::Ret | Op::Unreachable | Op::Resume => false,
            Op::Load { volatile, .. } | Op::Store { volatile, .. } => !volatile,
            Op::Call(_) | Op::Invoke { .. } => {
                let attrs = self.call_attrs(f, i);
                let has = |k: &str| attrs.iter().any(|a| a == k);
                has("nounwind") && has("willreturn")
            }
            _ => true,
        }
    }

    /// What call `i` may do to the locations of `set` (LLVM's `getModRefInfo` of a call, by
    /// its `memory` attribute, an `alloca` nothing else sees untouched).
    fn call_mod_ref(&self, f: &Function, i: InstId, set: &AliasSet) -> ModRef {
        if set.locs.iter().all(|(p, _)| uncaptured_alloca(f, &underlying(f, p))) {
            return (false, false);
        }
        let (writes, reads, arg_only) = super::memory_effects(&self.call_attrs(f, i));
        if !arg_only {
            return (writes, reads);
        }
        let args = f.inst(i).args.get(1..).unwrap_or_default();
        let touches = args.iter().any(|a| f.value_type(a).is_ptr() && set.locs.iter().any(|(p, s)| basicaa::alias(f, self.layout, a, UNKNOWN_SIZE, p, *s) != Alias::No));
        if touches { (writes, reads) } else { (false, false) }
    }

    /// What instruction `i` may do to the locations of `set` (`AliasSet::aliasesUnknownInst`).
    fn mod_ref(&self, f: &Function, i: InstId, set: &AliasSet) -> ModRef {
        let inst = f.inst(i);
        let aliases = |p: &Value, ty: &Type| {
            let size = self.layout.store_size(ty).unwrap_or(UNKNOWN_SIZE);
            set.locs.iter().any(|(q, s)| basicaa::alias(f, self.layout, p, size, q, *s) != Alias::No)
        };
        match &inst.op {
            Op::Load { atomic, .. } => {
                if atomic.as_ref().is_some_and(|a| a.ordering != Ordering::Unordered) {
                    return (true, true);
                }
                (false, aliases(&inst.args[0], &inst.ty))
            }
            Op::Store { atomic, .. } => {
                if atomic.as_ref().is_some_and(|a| a.ordering != Ordering::Unordered) {
                    return (true, true);
                }
                (aliases(&inst.args[1], &f.value_type(&inst.args[0])), false)
            }
            Op::Call(_) | Op::Invoke { .. } => self.call_mod_ref(f, i, set),
            Op::Fence(_) | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::VaArg => (true, true),
            _ => (false, false),
        }
    }

    /// LLVM's `pointerInvalidatedByLoop` of load `i`: whether something in the loop's
    /// `blocks` may write what it reads.
    pub(super) fn load_invalidated(&self, f: &Function, blocks: &[BlockId], i: InstId) -> bool {
        let inst = f.inst(i);
        let size = self.layout.store_size(&inst.ty).unwrap_or(UNKNOWN_SIZE);
        let set = AliasSet { locs: vec![(inst.args[0].clone(), size)], must: true, writes: false, reads: true };
        blocks.iter().any(|&b| f.block(b).insts.iter().any(|&x| x != i && self.mod_ref(f, x, &set).0))
    }

    /// Whether load `i` may run where it would not (`isSafeToSpeculativelyExecute` of a load):
    /// what it reads is there and aligned.
    pub(super) fn speculatable_load(&self, f: &Function, i: InstId) -> bool {
        let inst = f.inst(i);
        let Op::Load { align, volatile: false, atomic: None } = &inst.op else { return false };
        let Ok(size) = self.layout.store_size(&inst.ty) else { return false };
        self.dereferenceable(f, &inst.args[0], size, align.unwrap_or(1))
    }

    /// The pointer and type of a load or store.
    fn access(f: &Function, i: InstId) -> Option<(Value, Type)> {
        let inst = f.inst(i);
        match &inst.op {
            Op::Load { .. } => Some((inst.args[0].clone(), inst.ty.clone())),
            Op::Store { .. } => Some((inst.args[1].clone(), f.value_type(&inst.args[0]))),
            _ => None,
        }
    }

    /// LLVM's `collectPromotionCandidates`: each set's pointers, and whether something else in
    /// the loop may read them.
    fn candidates(&self, f: &Function, loops: &Loops, k: usize, at: &[Option<BlockId>]) -> Vec<(Vec<Value>, bool)> {
        let l = &loops.all[k];
        let invariant = |v: &Value| match v {
            Value::Inst(d) => at.get(d.0 as usize).copied().flatten().is_none_or(|b| !l.contains(b)),
            Value::Arg(_) => true,
            Value::Const(_) => true,
        };
        let mut attempting: Vec<InstId> = Vec::new();
        let mut sets: Vec<AliasSet> = Vec::new();
        let mut alive: Vec<bool> = Vec::new();
        for &b in &l.blocks {
            for &i in &f.block(b).insts {
                let Some((p, ty)) = Self::access(f, i) else { continue };
                if !invariant(&p) {
                    continue;
                }
                attempting.push(i);
                let size = self.layout.store_size(&ty).unwrap_or(UNKNOWN_SIZE);
                let store = matches!(f.inst(i).op, Op::Store { .. });
                // mergeAliasSetsForMemoryLocation
                let mut found: Option<usize> = None;
                let mut must_all = true;
                for s in 0..sets.len() {
                    if !alive[s] {
                        continue;
                    }
                    let same = sets[s].locs.iter().any(|(q, _)| *q == p);
                    if !same {
                        let ar = sets[s].locs.iter().map(|(q, qs)| basicaa::alias(f, self.layout, &p, size, q, *qs)).find(|a| *a != Alias::No);
                        let Some(ar) = ar else { continue };
                        if ar != Alias::Must {
                            must_all = false;
                        }
                    }
                    match found {
                        None => found = Some(s),
                        Some(t) => {
                            // mergeSetIn
                            let other = core::mem::replace(&mut sets[s], AliasSet { locs: Vec::new(), must: true, writes: false, reads: false });
                            alive[s] = false;
                            let mut must = sets[t].must && other.must;
                            if must {
                                must = sets[t].locs.iter().any(|(a, asz)| other.locs.iter().any(|(b2, bsz)| basicaa::alias(f, self.layout, a, *asz, b2, *bsz) == Alias::Must));
                            }
                            let t_set = &mut sets[t];
                            t_set.must = must;
                            t_set.writes |= other.writes;
                            t_set.reads |= other.reads;
                            for loc in other.locs {
                                if !t_set.locs.contains(&loc) {
                                    t_set.locs.push(loc);
                                }
                            }
                        }
                    }
                }
                let loc = (p.clone(), size);
                match found {
                    Some(t) => {
                        let s = &mut sets[t];
                        if !s.locs.contains(&loc) {
                            if s.must && !must_all && !s.locs.iter().any(|(q, qs)| basicaa::alias(f, self.layout, &p, size, q, *qs) == Alias::Must) {
                                s.must = false;
                            }
                            s.locs.push(loc);
                        }
                        s.writes |= store;
                        s.reads |= !store;
                    }
                    None => {
                        sets.push(AliasSet { locs: vec![loc], must: true, writes: store, reads: !store });
                        alive.push(true);
                    }
                }
            }
        }
        let mut out: Vec<(usize, bool)> = (0..sets.len()).filter(|&s| alive[s] && sets[s].writes && sets[s].must).map(|s| (s, false)).collect();
        if out.is_empty() {
            return Vec::new();
        }
        for &b in &l.blocks {
            for &i in &f.block(b).insts {
                if attempting.contains(&i) {
                    continue;
                }
                out.retain_mut(|(s, reads)| {
                    let (w, r) = self.mod_ref(f, i, &sets[*s]);
                    if w {
                        return false;
                    }
                    if r {
                        *reads = true;
                        return sets[*s].reads;
                    }
                    true
                });
            }
        }
        out.into_iter()
            .map(|(s, reads)| {
                let mut ptrs: Vec<Value> = Vec::new();
                for (p, _) in &sets[s].locs {
                    if !ptrs.contains(p) {
                        ptrs.push(p.clone());
                    }
                }
                (ptrs, reads)
            })
            .collect()
    }

    /// LLVM's promotion loop of `runOnLoop`: the candidates promoted until there are none.
    pub(super) fn run(&self, f: &mut Function, dt: &DomTree, loops: &Loops, k: usize) -> bool {
        let Some(pre) = loops.preheader(f, dt, k) else { return false };
        let exits = loops.exits(f, k);
        // no store can go into a catchswitch's block
        if exits.iter().any(|&x| f.terminator(x).is_some_and(|t| matches!(f.inst(t).op, Op::CatchSwitch { .. }))) {
            return false;
        }
        // each exit's first instruction after its phis: the stores go before it
        // each exit's first insertion point: after its phis and a landingpad
        let points: Vec<Option<InstId>> = exits.iter().map(|&x| f.block(x).insts.iter().copied().find(|&i| !f.is_phi(i) && !f.inst(i).op.is_eh_pad())).collect();
        let names = f.names();
        let mut at = vec![None; f.insts.len()];
        for (b, i) in f.walk() {
            at[i.0 as usize] = Some(b);
        }
        let mut e = Edit { f, at, names };
        let mut promoted = false;
        loop {
            let mut local = false;
            for (ptrs, reads) in self.candidates(e.f, loops, k, &e.at) {
                local |= self.promote(&mut e, dt, loops, k, pre, &exits, &points, &ptrs, reads);
            }
            promoted |= local;
            if !local {
                break;
            }
        }
        promoted
    }

    /// The blocks of the loop where something may not go on to what follows it
    /// (`ImplicitControlFlowTracking`).
    fn icf_blocks(&self, f: &Function, loops: &Loops, k: usize) -> Vec<BlockId> {
        loops.all[k].blocks.iter().copied().filter(|&b| f.block(b).insts.iter().any(|&i| !self.transfers(f, i))).collect()
    }

    /// `ICFLoopSafetyInfo::isGuaranteedToExecute`.
    fn guaranteed(&self, e: &Edit<'_>, dt: &DomTree, loops: &Loops, k: usize, icf: &[BlockId], i: InstId) -> bool {
        let Some(b) = e.block_of(i) else { return false };
        if icf.contains(&b) {
            for &x in &e.f.block(b).insts {
                if x == i {
                    break;
                }
                if !self.transfers(e.f, x) {
                    return false;
                }
            }
        }
        self.all_paths_lead_to(e, dt, loops, k, icf, b)
    }

    /// `LoopSafetyInfo::allLoopPathsLeadToBlock`.
    fn all_paths_lead_to(&self, e: &Edit<'_>, dt: &DomTree, loops: &Loops, k: usize, icf: &[BlockId], bb: BlockId) -> bool {
        let l = &loops.all[k];
        if bb == l.header {
            return true;
        }
        // collectTransitivePredecessors
        let mut preds: Vec<BlockId> = Vec::new();
        let mut work: Vec<BlockId> = Vec::new();
        for &p in dt.preds(bb) {
            if l.contains(p) && !preds.contains(&p) {
                preds.push(p);
                work.push(p);
            }
        }
        while let Some(p) = work.pop() {
            if p == l.header {
                continue;
            }
            for &q in dt.preds(p) {
                if l.contains(q) && !preds.contains(&q) {
                    preds.push(q);
                    work.push(q);
                }
            }
        }
        if dt.preds(l.header).iter().any(|p| preds.contains(p)) {
            return false;
        }
        let mut checked: Vec<BlockId> = Vec::new();
        for &p in &preds {
            if icf.contains(&p) {
                return false;
            }
            if dt.dominates(bb, p) {
                continue;
            }
            for s in e.f.successors(p) {
                if checked.contains(&s) {
                    continue;
                }
                checked.push(s);
                if s != bb && !preds.contains(&s) && (l.contains(s) || !self.not_taken_first(e, loops, k, s)) {
                    return false;
                }
            }
        }
        true
    }

    /// `CanProveNotTakenFirstIteration`: the exit's branch on a constant, or on a compare of a
    /// header `phi`'s value from the preheader with a constant.
    fn not_taken_first(&self, e: &Edit<'_>, loops: &Loops, k: usize, exit: BlockId) -> bool {
        let l = &loops.all[k];
        let f = &*e.f;
        let preds: Vec<BlockId> = f.layout.iter().copied().filter(|&b| f.successors(b).contains(&exit)).collect();
        let [from] = preds[..] else { return false };
        if f.successors(from).iter().filter(|&&s| s == exit).count() != 1 {
            return false;
        }
        let Some(t) = f.terminator(from) else { return false };
        let Op::CondBr(yes, _) = f.inst(t).op else { return false };
        let cond = &f.inst(t).args[0];
        if let Some(c) = cond.as_int() {
            return (if c != 0 { f.successors(from)[1] } else { yes }) == exit;
        }
        let Value::Inst(c) = cond else { return false };
        let Op::ICmp(mut pred, _) = f.inst(*c).op else { return false };
        let (mut lhs, mut rhs) = (f.inst(*c).args[0].clone(), f.inst(*c).args[1].clone());
        let is_header_phi = |v: &Value| matches!(v, Value::Inst(i) if f.is_phi(*i) && e.block_of(*i) == Some(l.header));
        if !is_header_phi(&lhs) {
            pred = pred.swapped();
            core::mem::swap(&mut lhs, &mut rhs);
            if !is_header_phi(&lhs) {
                return false;
            }
        }
        let Value::Inst(phi) = lhs else { return false };
        let Op::Phi { blocks, .. } = &f.inst(phi).op else { return false };
        let Some(pos) = blocks.iter().position(|b| !l.contains(*b)) else { return false };
        let start = &f.inst(phi).args[pos];
        let (Some(a), Some(b)) = (start.as_const(), rhs.as_const()) else { return false };
        let Some(r) = fold::icmp(pred, a, b).and_then(|c| Value::Const(c).as_int()) else { return false };
        if exit == yes { r == 0 } else { r != 0 }
    }

    fn dereferenceable(&self, f: &Function, p: &Value, size: u64, align: u64) -> bool {
        basicaa::dereferenceable(f, self.module, self.layout, p, size, align)
    }

    /// LLVM's `promoteLoopAccessesToScalars` of one set's pointers.
    #[allow(clippy::too_many_arguments)]
    fn promote(&self, e: &mut Edit<'_>, dt: &DomTree, loops: &Loops, k: usize, pre: BlockId, exits: &[BlockId], points: &[Option<InstId>], ptrs: &[Value], reads_outside: bool) -> bool {
        let l = &loops.all[k];
        let some_ptr = ptrs[0].clone();
        let icf = self.icf_blocks(e.f, loops, k);
        let mut safety = if reads_outside { StoreSafety::Unsafe } else { StoreSafety::Unknown };
        if safety == StoreSafety::Unknown && !icf.is_empty() {
            // isNotVisibleOnUnwindInLoop: only an alloca's
            let object = underlying(e.f, &some_ptr);
            if !matches!(&object, Value::Inst(i) if matches!(e.f.inst(*i).op, Op::Alloca { .. })) {
                safety = StoreSafety::Unsafe;
            }
        }
        let (mut deref, mut store_guaranteed, mut load_guaranteed, mut found_load) = (false, false, false, false);
        let mut align: u64 = 1;
        let (mut saw_atomic, mut saw_plain) = (false, false);
        let mut access_ty: Option<Type> = None;
        let mut uses: Vec<InstId> = Vec::new();
        let in_loop = |e: &Edit<'_>, i: InstId| e.block_of(i).is_some_and(|b| l.contains(b));
        for p in ptrs {
            // the uses, newest first (LLVM's use list)
            let mut users: Vec<InstId> = e.f.users(p).into_iter().filter(|&u| in_loop(e, u)).collect();
            users.reverse();
            for u in users {
                let inst = e.f.inst(u);
                let (ty, a, atomic) = match &inst.op {
                    Op::Load { align: a, volatile, atomic } if inst.args[0] == *p => {
                        if *volatile || atomic.as_ref().is_some_and(|x| x.ordering != Ordering::Unordered) {
                            return false;
                        }
                        (inst.ty.clone(), a.unwrap_or(1), atomic.is_some())
                    }
                    Op::Store { align: a, volatile, atomic } if inst.args[1] == *p => {
                        if *volatile || atomic.as_ref().is_some_and(|x| x.ordering != Ordering::Unordered) {
                            return false;
                        }
                        (e.f.value_type(&inst.args[0]), a.unwrap_or(1), atomic.is_some())
                    }
                    _ => continue,
                };
                saw_atomic |= atomic;
                saw_plain |= !atomic;
                let is_load = matches!(inst.op, Op::Load { .. });
                let size = self.layout.store_size(&ty).unwrap_or(UNKNOWN_SIZE);
                if is_load {
                    found_load = true;
                    if !load_guaranteed {
                        load_guaranteed = self.guaranteed(e, dt, loops, k, &icf, u);
                    }
                    if (!deref || a > align) && (self.dereferenceable(e.f, p, size, a) || self.guaranteed(e, dt, loops, k, &icf, u)) {
                        deref = true;
                        align = align.max(a);
                    }
                } else {
                    let g = self.guaranteed(e, dt, loops, k, &icf, u);
                    store_guaranteed |= g;
                    if g {
                        deref = true;
                        if safety == StoreSafety::Unknown {
                            safety = StoreSafety::Safe;
                        }
                        align = align.max(a);
                    }
                    let sb = e.block_of(u).expect("in the loop");
                    if safety == StoreSafety::Unknown && exits.iter().all(|&x| dt.dominates(sb, x)) {
                        safety = StoreSafety::Safe;
                    }
                    if !deref {
                        deref = self.dereferenceable(e.f, p, size, a);
                    }
                }
                match &access_ty {
                    None => access_ty = Some(ty),
                    Some(t) if *t != ty => return false,
                    Some(_) => {}
                }
                uses.push(u);
            }
        }
        let Some(ty) = access_ty else { return false };
        if saw_atomic && saw_plain {
            return false;
        }
        if saw_atomic && align < self.layout.store_size(&ty).unwrap_or(UNKNOWN_SIZE) {
            return false;
        }
        if !deref {
            return false;
        }
        if safety == StoreSafety::Unknown {
            // a writable, thread-local object: an alloca nothing else sees
            if uncaptured_alloca(e.f, &underlying(e.f, &some_ptr)) {
                safety = StoreSafety::Safe;
            }
        }
        if safety != StoreSafety::Safe && !found_load {
            return false;
        }
        let store_safe = safety == StoreSafety::Safe;
        let atomic = saw_atomic.then_some(Atomic { ordering: Ordering::Unordered, scope: None });
        // the SSAUpdater, named after the first access's value
        let first = uses[0];
        let proto = match &e.f.inst(first).op {
            Op::Load { .. } => value_name(e.f, &Value::Inst(first)),
            _ => value_name(e.f, &e.f.inst(first).args[0].clone()),
        };
        let mut ssa = Ssa { ty: ty.clone(), name: proto, avail: BTreeMap::new() };
        let mut pre_load: Option<InstId> = None;
        if found_load || !store_guaranteed {
            let name = e.name(&format!("{}.promoted", value_name(e.f, &some_ptr)));
            let pos = e.f.block(pre).insts.len() - 1;
            let load = e.insert(pre, pos, Inst { op: Op::Load { align: Some(align), volatile: false, atomic: atomic.clone() }, ty: ty.clone(), args: vec![some_ptr.clone()], name });
            pre_load = Some(load);
            ssa.avail.insert(pre, Value::Inst(load));
        } else {
            ssa.avail.insert(pre, Value::Const(Constant::poison(ty.clone())));
        }
        // LoadAndStorePromoter::run
        let mut by_block: BTreeMap<BlockId, Vec<InstId>> = BTreeMap::new();
        for &u in &uses {
            by_block.entry(e.block_of(u).expect("in the loop")).or_default().push(u);
        }
        let mut live_in: Vec<InstId> = Vec::new();
        let mut replaced: BTreeMap<InstId, Value> = BTreeMap::new();
        for &u in &uses {
            let b = e.block_of(u).expect("in the loop");
            let list = by_block.get_mut(&b).map(core::mem::take).unwrap_or_default();
            if list.is_empty() {
                continue;
            }
            let is_store = |e: &Edit<'_>, x: InstId| matches!(e.f.inst(x).op, Op::Store { .. });
            if list.len() == 1 {
                if is_store(e, u) {
                    ssa.avail.insert(b, e.f.inst(u).args[0].clone());
                } else {
                    live_in.push(u);
                }
                continue;
            }
            if !list.iter().any(|&x| is_store(e, x)) {
                live_in.extend(list);
                continue;
            }
            let mut stored: Option<Value> = None;
            for x in e.f.block(b).insts.clone() {
                if !list.contains(&x) {
                    continue;
                }
                if is_store(e, x) {
                    stored = Some(e.f.inst(x).args[0].clone());
                } else if let Some(v) = &stored {
                    e.f.replace_all_uses(&Value::Inst(x), v);
                    replaced.insert(x, v.clone());
                } else {
                    live_in.push(x);
                }
            }
            ssa.avail.insert(b, stored.expect("a store in the block"));
        }
        for &x in &live_in {
            let b = e.block_of(x).expect("in the loop");
            let mut v = ssa.in_middle(e, dt, b);
            if v == Value::Inst(x) {
                v = Value::Const(Constant::poison(ty.clone()));
            }
            e.f.replace_all_uses(&Value::Inst(x), &v);
            replaced.insert(x, v);
        }
        // insertStoresInLoopExitBlocks
        if store_safe {
            for (n, &x) in exits.iter().enumerate() {
                let v = ssa.in_middle(e, dt, x);
                let v = self.lcssa_phi(e, dt, loops, v, x);
                let p = self.lcssa_phi(e, dt, loops, some_ptr.clone(), x);
                let pos = match points[n] {
                    Some(pt) => e.f.block(x).insts.iter().position(|&y| y == pt).unwrap_or(0),
                    None => e.f.block(x).insts.len(),
                };
                e.insert(x, pos, Inst { op: Op::Store { align: Some(align), volatile: false, atomic: atomic.clone() }, ty: Type::Void, args: vec![v, p], name: None });
            }
        }
        // the old accesses go
        for &u in &uses {
            if matches!(e.f.inst(u).op, Op::Store { .. }) && !store_safe {
                continue;
            }
            if e.f.walk().any(|(_, y)| e.f.inst(y).args.contains(&Value::Inst(u))) {
                let mut v = replaced.get(&u).cloned().unwrap_or_else(|| Value::Const(Constant::poison(ty.clone())));
                while let Value::Inst(n) = v
                    && let Some(w) = replaced.get(&n)
                {
                    v = w.clone();
                }
                e.f.replace_all_uses(&Value::Inst(u), &v);
            }
            e.erase(u);
        }
        if let Some(load) = pre_load
            && !e.f.walk().any(|(_, y)| e.f.inst(y).args.contains(&Value::Inst(load)))
        {
            e.erase(load);
        }
        true
    }

    /// `maybeInsertLCSSAPHI`: a value of a loop the exit `x` is not in through a new `phi`
    /// (`<name>.lcssa`) at its front.
    fn lcssa_phi(&self, e: &mut Edit<'_>, dt: &DomTree, loops: &Loops, v: Value, x: BlockId) -> Value {
        let Value::Inst(i) = v else { return v };
        let Some(b) = e.block_of(i) else { return v };
        let Some(lk) = loops.loop_of(b) else { return v };
        if loops.all[lk].contains(x) {
            return v;
        }
        let preds: Vec<BlockId> = dt.preds(x).iter().rev().copied().collect();
        let name = e.name(&format!("{}.lcssa", value_name(e.f, &v)));
        let ty = e.f.inst(i).ty.clone();
        let n = preds.len();
        let phi = e.insert(x, 0, Inst { op: Op::Phi { blocks: preds, fmf: Default::default() }, ty, args: vec![v; n], name });
        Value::Inst(phi)
    }
}
