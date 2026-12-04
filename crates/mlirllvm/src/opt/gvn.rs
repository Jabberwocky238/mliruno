//! `gvn` (LLVM's `GVNPass` with MemoryDependence, not MemorySSA): blocks with one predecessor
//! that only they follow merged into it; then, until nothing changes, the blocks in reverse
//! post-order, each instruction simplified ([`super::simplify`]), or numbered (equal operations
//! on equal numbers sharing one) and replaced by a dominating leader of its number; a branch's
//! condition (and what it implies: the operands of an `and` / `or`, an `icmp eq`'s operands
//! equal, the inverse comparison's value) known down the edges only it leads to; a load
//! replaced by what a store or load of the same address left, or `undef` from a fresh alloca,
//! when no write that may alias is between (also from other blocks, when every path leads to
//! the same value), or the bits of a wider store's value that covers it ([`coerce`]); identical
//! phis merged.
//!
//! Then scalar PRE ([`pre`]).
//!
//! Not (yet): PRE of loads (a partially available value stays), branches on a
//! constant (their dead blocks), a load out of a wider load or a `memset` / `memcpy`, calls
//! (each its own value; any call but a pure intrinsic may write, but an `alloca` it cannot see:
//! [`capture`]), `llvm.assume`, MemorySSA,
//! translating an address through phis (one made of the block's own geps, casts and adds of a
//! constant stays itself).

mod capture;
mod coerce;
mod pre;

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use core::hash::{Hash, Hasher};

use super::basicaa::Alias;
use super::dom::DomTree;
use super::earlycse::{Fnv, and_flags, finverse, fswapped, unflagged};
use super::simplify::{Query, pure_call, removable, simplify};
use super::simplifycfg::{Preds, merge_into_predecessor, phis};
use super::uses::Uses;
use super::{Context, FunctionPass};
use crate::codegen::Layout;
use crate::ir::{BinOp, BlockId, CastOp, ConstKind, Constant, FastMath, Function, IPred, InstId, Module, Op, Ordering, Type, Value};

pub struct Gvn;

impl FunctionPass for Gvn {
    fn name(&self) -> &str {
        "gvn"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, cx.module, cx.layout)
    }
}

/// How many instructions a scan for a load's dependency looks at (MemDep's `BlockScanLimit`).
const SCAN_LIMIT: usize = 100;
/// How many blocks a load may depend on (GVN's `MaxNumDeps`).
const MAX_DEPS: usize = 100;

fn run(f: &mut Function, module: &Module, layout: &Layout) -> bool {
    let mut changed = false;
    // LLVM's `MergeBlockIntoPredecessor` of each block, in order
    let mut preds = Preds::default();
    let mut live = vec![false; f.blocks.len()];
    for &b in &f.layout {
        live[b.0 as usize] = true;
    }
    for b in f.layout.clone() {
        if live[b.0 as usize] && merge_into_predecessor(f, b, &mut preds) {
            live[b.0 as usize] = false;
            preds.clear();
            changed = true;
        }
    }
    let mut pre = false;
    while iterate(f, module, layout, &mut pre) {
        changed = true;
    }
    changed | pre
}

/// One walk over the function (LLVM's `iterateOnFunction`): whether it changed anything; when
/// it did not, scalar PRE with its numbers until that changes nothing ([`pre`]), whether it
/// changed anything in `pre`.
fn iterate(f: &mut Function, module: &Module, layout: &Layout, pre: &mut bool) -> bool {
    let Some(entry) = f.entry() else { return false };
    let dt = DomTree::of(f);
    let mut g = State { layout, captures: capture::Captures { module, dt: &dt }, dt: &dt, entry, uses: Uses::of(f), vn: Numbers { next: 1, values: BTreeMap::new(), exprs: BTreeMap::new(), list: Vec::new(), by_number: Vec::new(), phis: BTreeMap::new() }, leaders: BTreeMap::new(), translated: BTreeMap::new(), pre_numbers: Default::default() };
    let mut changed = false;
    for &b in dt.rpo() {
        changed |= g.block(f, b);
    }
    if !changed {
        while g.pre(f, module) {
            *pre = true;
        }
    }
    changed
}

/// An operation on value numbers (LLVM's `GVNPass::Expression`).
#[derive(Clone, Debug, PartialEq)]
struct Expr {
    op: Op,
    ty: Option<Type>,
    args: Vec<u32>,
}

/// The value table (LLVM's `ValueTable`).
struct Numbers {
    next: u32,
    /// Each value's number, by its hash.
    values: BTreeMap<u64, Vec<(Value, u32)>>,
    /// Each expression's number, by a hash of its operation's kind and operands.
    exprs: BTreeMap<u64, Vec<usize>>,
    list: Vec<(Expr, u32)>,
    /// Each number's expression in `list`, by the number, if it is one (LLVM's `ExprIdx`).
    by_number: Vec<Option<u32>>,
    /// The numbers of `phi`s (LLVM's `NumberingPhi`).
    phis: BTreeMap<u32, InstId>,
}

fn hash_of(v: &impl Hash) -> u64 {
    let mut h = Fnv::default();
    v.hash(&mut h);
    h.finish()
}

impl Numbers {
    fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }

    fn get(&self, v: &Value) -> Option<u32> {
        self.values.get(&hash_of(v))?.iter().find(|(x, _)| x == v).map(|x| x.1)
    }

    fn set(&mut self, v: &Value, n: u32) {
        self.values.entry(hash_of(v)).or_default().push((v.clone(), n));
    }

    /// LLVM's `assignExpNewValueNum`: the expression's number, a new one if it has none.
    fn expr(&mut self, e: Expr) -> u32 {
        if let Some(n) = self.find(&e) {
            return n;
        }
        let key = hash_of(&(core::mem::discriminant(&e.op), &e.ty, &e.args));
        let n = self.fresh();
        self.exprs.entry(key).or_default().push(self.list.len());
        if self.by_number.len() <= n as usize {
            self.by_number.resize(n as usize + 1, None);
        }
        self.by_number[n as usize] = Some(self.list.len() as u32);
        self.list.push((e, n));
        n
    }

    /// The expression's number, if it has one.
    fn find(&self, e: &Expr) -> Option<u32> {
        let key = hash_of(&(core::mem::discriminant(&e.op), &e.ty, &e.args));
        let k = self.exprs.get(&key)?.iter().find(|&&k| self.list[k].0 == *e)?;
        Some(self.list[*k].1)
    }

    /// The expression numbered `n`, if it is one.
    fn expr_of_number(&self, n: u32) -> Option<Expr> {
        let k = self.by_number.get(n as usize).copied().flatten()?;
        Some(self.list[k as usize].0.clone())
    }
}

struct State<'a> {
    layout: &'a Layout,
    captures: capture::Captures<'a>,
    dt: &'a DomTree,
    entry: BlockId,
    uses: Uses,
    vn: Numbers,
    /// Each number's leaders and their blocks, in LLVM's order (the first one, then the others
    /// latest first).
    leaders: BTreeMap<u32, Vec<(Value, BlockId)>>,
    /// What each number is at the end of a predecessor ([`pre`]; LLVM's `PhiTranslateTable`).
    translated: BTreeMap<(u32, BlockId), u32>,
    /// The numbers PRE has made leaders of.
    pre_numbers: alloc::collections::BTreeSet<u32>,
}

/// What is available for a load (LLVM's `AvailableValue`): a value, or the bits of a stored
/// value from a byte on.
#[derive(Clone, Debug, PartialEq)]
enum Avail {
    Value(Value),
    Part(Value, u64),
}

/// What a load depends on (LLVM's `MemDepResult`).
enum Dep {
    Def(InstId),
    /// A store that may write what is loaded (MemDep's clobber).
    Store(InstId),
    Clobber,
    NonLocal,
    /// Not found in the function (or not looked for).
    Other,
}


fn is_unordered(volatile: bool, atomic: &Option<crate::ir::Atomic>) -> bool {
    !volatile && atomic.as_ref().is_none_or(|a| a.ordering == Ordering::Unordered)
}

fn all_ones(v: &Value) -> bool {
    match v.as_const() {
        Some(c) => match (&c.ty, &c.kind) {
            (Type::Int(w), ConstKind::Int(x)) => *x == if *w >= 128 { u128::MAX } else { (1u128 << w) - 1 },
            _ => false,
        },
        None => false,
    }
}

impl State<'_> {
    /// LLVM's `lookupOrAdd`.
    fn number(&mut self, f: &Function, v: &Value) -> u32 {
        if let Some(n) = self.vn.get(v) {
            return n;
        }
        let Value::Inst(i) = v else {
            let n = self.vn.fresh();
            self.vn.set(v, n);
            return n;
        };
        let inst = f.inst(*i);
        let e = match &inst.op {
            Op::Bin(..) | Op::FNeg(_) | Op::ICmp(..) | Op::FCmp(..) | Op::Cast(..) | Op::Select(_) | Op::Freeze | Op::ExtractElement | Op::InsertElement | Op::ShuffleVector(_) | Op::InsertValue(_) | Op::ExtractValue(_) => self.expr_of(f, *i),
            Op::Gep { .. } => self.gep_expr(f, *i),
            Op::Phi { .. } => {
                let n = self.vn.fresh();
                self.vn.set(v, n);
                self.vn.phis.insert(n, *i);
                return n;
            }
            _ => {
                let n = self.vn.fresh();
                self.vn.set(v, n);
                return n;
            }
        };
        let n = self.vn.expr(e);
        self.vn.set(v, n);
        n
    }

    /// LLVM's `createExpr`.
    fn expr_of(&mut self, f: &Function, i: InstId) -> Expr {
        let inst = f.inst(i);
        let mut args: Vec<u32> = inst.args.iter().map(|a| self.number(f, a)).collect();
        let mut op = unflagged(&inst.op);
        match &mut op {
            Op::Bin(b, _) if b.is_commutative() && args[0] > args[1] => args.swap(0, 1),
            Op::ICmp(p, _) if args[0] > args[1] => {
                args.swap(0, 1);
                *p = p.swapped();
            }
            Op::FCmp(p, _) if args[0] > args[1] => {
                args.swap(0, 1);
                *p = fswapped(*p);
            }
            _ => {}
        }
        Expr { op, ty: Some(inst.ty.clone()), args }
    }

    /// LLVM's `createCmpExpr`.
    fn cmp_expr(&mut self, f: &Function, op: Op, ty: Type, l: &Value, r: &Value) -> u32 {
        let mut args = vec![self.number(f, l), self.number(f, r)];
        let mut op = op;
        if args[0] > args[1] {
            args.swap(0, 1);
            match &mut op {
                Op::ICmp(p, _) => *p = p.swapped(),
                Op::FCmp(p, _) => *p = fswapped(*p),
                _ => {}
            }
        }
        self.vn.expr(Expr { op, ty: Some(ty), args })
    }

    /// LLVM's `createGEPExpr`: the base and the offset, its variable parts each with its scale.
    fn gep_expr(&mut self, f: &Function, i: InstId) -> Expr {
        let inst = f.inst(i);
        let Op::Gep { elem, .. } = &inst.op else { unreachable!() };
        let vector = matches!(inst.ty, Type::Vector { .. }) || inst.args.iter().any(|a| matches!(f.value_type(a), Type::Vector { .. }));
        if let Some((vars, off)) = (!vector).then(|| self.gep_offsets(elem, &inst.args[1..])).flatten() {
            let mut args = vec![self.number(f, &inst.args[0])];
            for (v, scale) in vars {
                args.push(self.number(f, &v));
                args.push(self.number(f, &Value::Const(Constant::int(64, scale as u64 as u128))));
            }
            if off != 0 {
                args.push(self.number(f, &Value::Const(Constant::int(64, off as u64 as u128))));
            }
            return Expr { op: Op::Gep { elem: Type::Void, flags: Default::default() }, ty: None, args };
        }
        let args = inst.args.iter().map(|a| self.number(f, a)).collect();
        Expr { op: Op::Gep { elem: elem.clone(), flags: Default::default() }, ty: Some(elem.clone()), args }
    }

    /// LLVM's `collectOffset`: the variable indices with their scales (one entry a value), and
    /// the constant offset.
    fn gep_offsets(&self, elem: &Type, idx: &[Value]) -> Option<(Vec<(Value, i64)>, i64)> {
        let consts: Vec<i64> = idx.iter().map(|a| a.as_const().and_then(super::fold::int).map(|(w, v)| crate::ir::sign_extend(v, w) as i64).unwrap_or(0)).collect();
        let off = self.layout.offset(elem, &consts).ok()?.0;
        let mut vars: Vec<(Value, i64)> = Vec::new();
        for (k, a) in idx.iter().enumerate() {
            if a.as_const().is_some() {
                continue;
            }
            let mut one = consts.clone();
            one[k] = 1;
            let scale = self.layout.offset(elem, &one).ok()?.0 - off;
            match vars.iter_mut().find(|(v, _)| v == a) {
                Some(e) => e.1 = e.1.wrapping_add(scale),
                None => vars.push((a.clone(), scale)),
            }
        }
        Some((vars, off))
    }

    fn insert_leader(&mut self, n: u32, v: Value, b: BlockId) {
        let list = self.leaders.entry(n).or_default();
        if list.is_empty() {
            list.push((v, b));
        } else {
            list.insert(1, (v, b));
        }
    }

    /// LLVM's `findLeader`.
    fn find_leader(&self, b: BlockId, n: u32) -> Option<Value> {
        let mut found = None;
        for (v, at) in self.leaders.get(&n)? {
            if self.dt.dominates(*at, b) {
                if v.as_const().is_some() {
                    return Some(v.clone());
                }
                found = Some(v.clone());
            }
        }
        found
    }

    /// LLVM's `processBlock`.
    fn block(&mut self, f: &mut Function, b: BlockId) -> bool {
        let mut changed = self.duplicate_phis(f, b);
        for i in f.block(b).insts.clone() {
            if self.uses.is_dead(i) {
                continue;
            }
            changed |= self.instruction(f, b, i);
        }
        changed
    }

    /// LLVM's `EliminateDuplicatePHINodes`: a phi the same as an earlier one of the block is
    /// replaced by it.
    fn duplicate_phis(&mut self, f: &mut Function, b: BlockId) -> bool {
        let ps = phis(f, b);
        let mut removed = vec![false; ps.len()];
        let mut changed = false;
        let mut k = 0;
        while k < ps.len() {
            let pk = ps[k];
            k += 1;
            if removed[k - 1] {
                continue;
            }
            for j in k..ps.len() {
                if removed[j] {
                    continue;
                }
                let (x, y) = (f.inst(pk), f.inst(ps[j]));
                let same = x.ty == y.ty && x.args == y.args && matches!((&x.op, &y.op), (Op::Phi { blocks: a, .. }, Op::Phi { blocks: c, .. }) if a == c);
                if !same {
                    continue;
                }
                self.uses.replace(f, ps[j], &Value::Inst(pk));
                removed[j] = true;
                changed = true;
                k = 0;
                break;
            }
        }
        for (j, &p) in ps.iter().enumerate() {
            if removed[j] {
                self.uses.erase(f, p);
            }
        }
        changed
    }

    /// LLVM's `processInstruction`.
    fn instruction(&mut self, f: &mut Function, b: BlockId, i: InstId) -> bool {
        let q = Query { f: &*f, dt: self.dt, at: i };
        if let Some(v) = simplify(&q, i) {
            let mut changed = false;
            if !self.uses.unused(i) {
                self.uses.replace(f, i, &v);
                changed = true;
            }
            if removable(f.inst(i)) {
                self.uses.erase(f, i);
                changed = true;
            }
            if changed {
                return true;
            }
        }
        let inst = f.inst(i);
        match &inst.op {
            Op::Load { .. } => {
                if self.load(f, b, i) {
                    return true;
                }
                let n = self.number(f, &Value::Inst(i));
                self.insert_leader(n, Value::Inst(i), b);
                return false;
            }
            Op::CondBr(t, e) => {
                let (t, e) = (*t, *e);
                let c = inst.args[0].clone();
                if c.as_const().is_some() || t == e {
                    return false;
                }
                let a = self.propagate(f, c.clone(), Value::Const(Constant::bool(true)), b, t);
                let z = self.propagate(f, c, Value::Const(Constant::bool(false)), b, e);
                return a | z;
            }
            Op::Switch { cases, .. } => {
                let cond = inst.args[0].clone();
                let succs = f.successors(b);
                let cases = cases.clone();
                let mut changed = false;
                for (c, d) in cases {
                    if succs.iter().filter(|&&s| s == d).count() == 1 {
                        changed |= self.propagate(f, cond.clone(), Value::Const(c), b, d);
                    }
                }
                return changed;
            }
            _ => {}
        }
        if inst.ty == Type::Void {
            return false;
        }
        let next = self.vn.next;
        let n = self.number(f, &Value::Inst(i));
        let inst = f.inst(i);
        if matches!(inst.op, Op::Alloca { .. } | Op::Phi { .. }) || inst.op.is_terminator() || n >= next {
            self.insert_leader(n, Value::Inst(i), b);
            return false;
        }
        let Some(repl) = self.find_leader(b, n) else {
            self.insert_leader(n, Value::Inst(i), b);
            return false;
        };
        if repl == Value::Inst(i) {
            return false;
        }
        // LLVM's `patchReplacementInstruction`
        if let Value::Inst(k) = repl {
            let from = f.inst(i).op.clone();
            and_flags(&mut f.inst_mut(k).op, &from);
        }
        self.uses.replace(f, i, &repl);
        self.uses.erase(f, i);
        true
    }

    /// The object a pointer is into.
    fn object(&self, f: &Function, p: &Value) -> Value {
        let mut p = p.clone();
        while let Value::Inst(i) = p {
            let inst = f.inst(i);
            let Op::Gep { .. } = &inst.op else { break };
            p = inst.args[0].clone();
        }
        p
    }

    fn alias(&self, f: &Function, p: &Value, ps: u64, q: &Value, qs: u64) -> Alias {
        super::basicaa::alias(f, self.layout, p, ps, q, qs)
    }

    /// MemDep's `getPointerDependencyFrom` for a load of `size` bytes at `ptr`, from the
    /// instructions of `b` before `before` (all of them when `None`), the last first.
    fn scan(&self, f: &Function, b: BlockId, before: Option<InstId>, ptr: &Value, size: u64, atomic_query: bool) -> Dep {
        let insts = &f.block(b).insts;
        let end = match before {
            Some(i) => insts.iter().position(|&x| x == i).unwrap_or(0),
            None => insts.len(),
        };
        let mut limit = SCAN_LIMIT;
        for &j in insts[..end].iter().rev() {
            limit -= 1;
            if limit == 0 {
                return Dep::Other;
            }
            let inst = f.inst(j);
            match &inst.op {
                Op::Load { atomic, .. } => {
                    // a volatile load orders nothing for a load that is not; an atomic one
                    // stronger than unordered only a monotonic one for a non-atomic load
                    if let Some(a) = atomic
                        && a.ordering != Ordering::Unordered
                        && (atomic_query || a.ordering != Ordering::Monotonic)
                    {
                        return Dep::Clobber;
                    }
                    let Ok(s) = self.layout.store_size(&inst.ty) else { return Dep::Clobber };
                    match self.alias(f, &inst.args[0], s, ptr, size) {
                        Alias::Must => return Dep::Def(j),
                        Alias::Partial => return Dep::Clobber,
                        _ => continue,
                    }
                }
                Op::Store { atomic, .. } => {
                    if let Some(a) = atomic
                        && a.ordering != Ordering::Unordered
                        && atomic_query
                    {
                        return Dep::Clobber;
                    }
                    let Ok(s) = self.layout.store_size(&f.value_type(&inst.args[0])) else { return Dep::Clobber };
                    match self.alias(f, &inst.args[1], s, ptr, size) {
                        Alias::No => continue,
                        Alias::Must => return Dep::Def(j),
                        _ => return Dep::Store(j),
                    }
                }
                Op::Alloca { .. } => {
                    if self.object(f, ptr) == Value::Inst(j) {
                        return Dep::Def(j);
                    }
                }
                Op::Select(_) if *ptr == Value::Inst(j) => return Dep::Def(j),
                Op::Fence(a) if a.ordering == Ordering::Release => {}
                // touches no memory
                Op::Call(_) if pure_call(inst) => {}
                // cannot write the alloca read
                Op::Call(_) if matches!(self.object(f, ptr), Value::Inst(o) if matches!(f.inst(o).op, Op::Alloca { .. }) && !self.captures.may_write(f, &self.uses, j, o)) => {}
                Op::Call(_) | Op::Invoke { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg => return Dep::Clobber,
                _ => {}
            }
        }
        if b == self.entry { Dep::Other } else { Dep::NonLocal }
    }

    /// What `load` reads if `dep` is what it depends on (LLVM's `AnalyzeLoadAvailability`
    /// without coercion).
    fn available(&self, f: &Function, dep: InstId, load: InstId) -> Option<Avail> {
        self.available_value(f, dep, load).map(Avail::Value)
    }

    /// What `load` reads out of `store`, which may write it (`AnalyzeLoadAvailability` of a
    /// clobber): part of the stored value.
    fn available_part(&self, f: &Function, store: InstId, load: InstId) -> Option<Avail> {
        let l = f.inst(load);
        let atomic = |op: &Op| matches!(op, Op::Load { atomic: Some(_), .. } | Op::Store { atomic: Some(_), .. });
        if atomic(&l.op) && !atomic(&f.inst(store).op) {
            return None;
        }
        let off = self.covered(f, store, &l.ty, &l.args[0])?;
        Some(Avail::Part(f.inst(store).args[0].clone(), off))
    }

    /// The value of an available load, built before `at` in `b` if part of a stored value.
    fn materialize(&mut self, f: &mut Function, a: Avail, ty: &Type, b: BlockId, at: InstId) -> Option<Value> {
        match a {
            Avail::Value(v) => Some(v),
            Avail::Part(v, off) => self.bits_of(f, v, off, ty, b, at),
        }
    }

    fn available_value(&self, f: &Function, dep: InstId, load: InstId) -> Option<Value> {
        let l = f.inst(load);
        let atomic = |op: &Op| matches!(op, Op::Load { atomic: Some(_), .. } | Op::Store { atomic: Some(_), .. });
        let d = f.inst(dep);
        match &d.op {
            Op::Store { .. } if f.value_type(&d.args[0]) == l.ty && atomic(&d.op) <= atomic(&l.op) => Some(d.args[0].clone()),
            Op::Load { .. } if d.ty == l.ty && atomic(&l.op) <= atomic(&d.op) => Some(Value::Inst(dep)),
            Op::Alloca { .. } => Some(Value::Const(Constant::undef(l.ty.clone()))),
            _ => None,
        }
    }

    /// LLVM's `processLoad`.
    fn load(&mut self, f: &mut Function, b: BlockId, i: InstId) -> bool {
        let inst = f.inst(i);
        let Op::Load { volatile, atomic, .. } = &inst.op else { return false };
        if !is_unordered(*volatile, atomic) || inst.ty == Type::Token {
            return false;
        }
        if self.uses.unused(i) {
            self.uses.erase(f, i);
            return true;
        }
        let ptr = inst.args[0].clone();
        let Ok(size) = self.layout.store_size(&inst.ty) else { return false };
        let atomic_query = atomic.is_some();
        let ty = inst.ty.clone();
        // what is available, and where a part of a stored value is taken out: before the load,
        // or at the end of the block the store is in
        let found = match self.scan(f, b, Some(i), &ptr, size, atomic_query) {
            Dep::Def(d) => self.available(f, d, i).map(|a| (a, b, i)),
            Dep::Store(d) => self.available_part(f, d, i).map(|a| (a, b, i)),
            Dep::NonLocal => self.non_local(f, b, i, &ptr, size).and_then(|(a, at)| match a {
                Avail::Part(..) => Some((a, at, f.terminator(at)?)),
                Avail::Value(_) => Some((a, b, i)),
            }),
            Dep::Clobber | Dep::Other => None,
        };
        let Some((a, bb, at)) = found else { return false };
        let Some(v) = self.materialize(f, a, &ty, bb, at) else { return false };
        self.uses.replace(f, i, &v);
        self.uses.erase(f, i);
        true
    }

    /// LLVM's `processNonLocalLoad` when every path to the load leads to the same value.
    fn non_local(&self, f: &Function, b: BlockId, i: InstId, ptr: &Value, size: u64) -> Option<(Avail, BlockId)> {
        // the instructions the address is made of (LLVM's `PHITransAddr`, through geps, casts
        // and adds of a constant): leaving a block, the address stays itself unless one made in
        // that block is a phi (it would need translating) or something else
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
        let mut seen = vec![false; f.blocks.len()];
        let mut work: Vec<BlockId> = self.dt.preds(b).to_vec();
        let mut deps: Vec<(BlockId, InstId, bool)> = Vec::new();
        while let Some(p) = work.pop() {
            if core::mem::replace(&mut seen[p.0 as usize], true) {
                continue;
            }
            if !self.dt.is_reachable(p) {
                return None;
            }
            match self.scan(f, p, None, ptr, size, matches!(f.inst(i).op, Op::Load { atomic: Some(_), .. })) {
                Dep::Def(d) => deps.push((p, d, false)),
                Dep::Store(d) => deps.push((p, d, true)),
                // past a block the address is made in it would need translating (LLVM's
                // `PHITransAddr`)
                Dep::NonLocal if defined_in(p) => return None,
                Dep::NonLocal => work.extend(self.dt.preds(p).iter().copied()),
                Dep::Clobber | Dep::Other => return None,
            }
            if deps.len() > MAX_DEPS {
                return None;
            }
        }
        let avail = |s: &Self, d: InstId, clobber: bool| if clobber { s.available_part(f, d, i) } else { s.available(f, d, i) };
        let (&(first_block, first, clobber), rest) = deps.split_first()?;
        let v = avail(self, first, clobber)?;
        // a part of a stored value only from one block (its own value, made there)
        if matches!(v, Avail::Part(..)) && !rest.is_empty() {
            return None;
        }
        for &(_, d, c) in rest {
            if avail(self, d, c)? != v {
                return None;
            }
        }
        if rest.is_empty() && (first_block == b || !self.dt.dominates(first_block, b)) {
            return None;
        }
        Some((v, first_block))
    }

    /// Whether the edge `src` -> `dst` dominates `ub` (LLVM's `dominates(BasicBlockEdge, BB)`).
    fn edge_dominates(&self, src: BlockId, dst: BlockId, ub: BlockId) -> bool {
        if !self.dt.dominates(dst, ub) {
            return false;
        }
        let preds = self.dt.preds(dst);
        if preds.len() == 1 {
            return true;
        }
        let mut seen = false;
        for &p in preds {
            if p == src {
                if seen {
                    return false;
                }
                seen = true;
                continue;
            }
            if !self.dt.dominates(dst, p) {
                return false;
            }
        }
        true
    }

    /// Replaces the uses of `from` the edge dominates by `to` (LLVM's
    /// `replaceDominatedUsesWith`): how many.
    fn replace_dominated(&mut self, f: &mut Function, from: &Value, to: &Value, src: BlockId, dst: BlockId) -> usize {
        let dominated = |f: &Function, u: InstId, ub: BlockId, k: usize| match &f.inst(u).op {
            Op::Phi { blocks, .. } => (ub == dst && blocks[k] == src) || self.edge_dominates(src, dst, blocks[k]),
            _ => self.edge_dominates(src, dst, ub),
        };
        match from {
            Value::Inst(i) => {
                let users: Vec<(InstId, Vec<usize>)> = self
                    .uses
                    .users(*i)
                    .into_iter()
                    .filter_map(|u| {
                        let ub = self.uses.block(u)?;
                        let ks: Vec<usize> = f.inst(u).args.iter().enumerate().filter(|(k, a)| **a == *from && dominated(f, u, ub, *k)).map(|(k, _)| k).collect();
                        Some((u, ks))
                    })
                    .collect();
                self.uses.replace_if(f, *i, to, |u, k| users.iter().any(|(x, ks)| *x == u && ks.contains(&k)))
            }
            _ => {
                let mut n = 0;
                for bi in 0..f.layout.len() {
                    let ub = f.layout[bi];
                    for ii in 0..f.block(ub).insts.len() {
                        let u = f.block(ub).insts[ii];
                        for k in 0..f.inst(u).args.len() {
                            if f.inst(u).args[k] == *from && dominated(f, u, ub, k) {
                                f.inst_mut(u).args[k] = to.clone();
                                n += 1;
                            }
                        }
                    }
                }
                n
            }
        }
    }

    /// How many operands are `v` (more than one: at least two).
    fn many_uses(&self, f: &Function, v: &Value) -> bool {
        match v {
            Value::Inst(i) => self.uses.count(*i) != 1,
            _ => f.walk().flat_map(|(_, u)| f.inst(u).args.iter()).filter(|a| *a == v).take(2).count() != 1,
        }
    }

    /// LLVM's `propagateEquality` of `lhs` and `rhs` down the edge `src` -> `dst`.
    fn propagate(&mut self, f: &mut Function, lhs: Value, rhs: Value, src: BlockId, dst: BlockId) -> bool {
        let mut work = vec![(lhs, rhs)];
        let mut changed = false;
        let scope: Vec<BlockId> = if self.dt.preds(dst).len() == 1 { vec![dst] } else { Vec::new() };
        while let Some((mut lhs, mut rhs)) = work.pop() {
            if lhs == rhs {
                continue;
            }
            let is_const = |v: &Value| v.as_const().is_some();
            if is_const(&lhs) && is_const(&rhs) {
                continue;
            }
            if is_const(&lhs) || (matches!(lhs, Value::Arg(_)) && !is_const(&rhs)) {
                core::mem::swap(&mut lhs, &mut rhs);
            }
            let mut lvn = self.number(f, &lhs);
            if matches!((&lhs, &rhs), (Value::Arg(_), Value::Arg(_)) | (Value::Inst(_), Value::Inst(_))) {
                let rvn = self.number(f, &rhs);
                if lvn < rvn {
                    core::mem::swap(&mut lhs, &mut rhs);
                    lvn = rvn;
                }
            }
            // pointers: only to `null` (LLVM's `canReplacePointersIfEqual`, without looking at
            // what they point to)
            let replaceable = !matches!(f.value_type(&lhs), Type::Ptr(_)) || matches!(rhs.as_const(), Some(c) if c.kind == ConstKind::Null);
            if !matches!(rhs, Value::Inst(_)) && replaceable {
                for &bb in &scope {
                    self.insert_leader(lvn, rhs.clone(), bb);
                }
            }
            if replaceable && self.many_uses(f, &lhs) && self.replace_dominated(f, &lhs, &rhs, src, dst) > 0 {
                changed = true;
            }
            let Some(known) = rhs.as_const().filter(|c| c.ty == Type::Int(1)).and_then(super::fold::int).map(|(_, v)| v == 1) else { continue };
            let Value::Inst(l) = lhs else { continue };
            let inst = f.inst(l);
            let logical = match (&inst.op, known) {
                (Op::Bin(BinOp::And, _), true) | (Op::Bin(BinOp::Or, _), false) => Some((inst.args[0].clone(), inst.args[1].clone())),
                (Op::Select(_), true) if inst.args[2] == Value::Const(Constant::bool(false)) && f.value_type(&inst.args[0]) == inst.ty => Some((inst.args[0].clone(), inst.args[1].clone())),
                (Op::Select(_), false) if inst.args[1] == Value::Const(Constant::bool(true)) && f.value_type(&inst.args[0]) == inst.ty => Some((inst.args[0].clone(), inst.args[2].clone())),
                _ => None,
            };
            if let Some((a, b)) = logical {
                work.push((a, rhs.clone()));
                work.push((b, rhs.clone()));
                continue;
            }
            match inst.op.clone() {
                op @ (Op::ICmp(..) | Op::FCmp(..)) => {
                    let (a, b) = (inst.args[0].clone(), inst.args[1].clone());
                    let ty = inst.ty.clone();
                    let not = match op {
                        Op::ICmp(p, _) => {
                            if (p == IPred::Eq && known) || (p == IPred::Ne && !known) {
                                work.push((a.clone(), b.clone()));
                            }
                            Op::ICmp(p.inverse(), false)
                        }
                        Op::FCmp(q, _) => Op::FCmp(finverse(q), FastMath::default()),
                        _ => unreachable!(),
                    };
                    let not_val = Value::Const(Constant::bool(!known));
                    let next = self.vn.next;
                    let n = self.cmp_expr(f, not, ty, &a, &b);
                    if n < next {
                        let entries: Vec<(Value, BlockId)> = self.leaders.get(&n).cloned().unwrap_or_default();
                        for (v, at) in entries {
                            if !self.dt.dominates(at, src) && !self.dt.dominates(dst, at) {
                                continue;
                            }
                            if matches!(v, Value::Inst(_)) && self.replace_dominated(f, &v, &not_val, src, dst) > 0 {
                                changed = true;
                            }
                        }
                    }
                    for &bb in &scope {
                        self.insert_leader(n, not_val.clone(), bb);
                    }
                }
                Op::Cast(CastOp::Trunc, flags) if flags.int.nuw => {
                    let a = inst.args[0].clone();
                    let Type::Int(w) = f.value_type(&a) else { continue };
                    work.push((a, Value::Const(Constant::int(w, u128::from(known)))));
                }
                Op::Bin(BinOp::Xor, _) if all_ones(&inst.args[1]) => {
                    work.push((inst.args[0].clone(), Value::Const(Constant::bool(!known))));
                }
                _ => {}
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn numbering() {
        check("gvn", include_str!("../../tests/opt/gvn/numbering.ll"), include_str!("../../tests/opt/gvn/numbering.expected.ll"));
    }

    #[test]
    fn equality() {
        check("gvn", include_str!("../../tests/opt/gvn/equality.ll"), include_str!("../../tests/opt/gvn/equality.expected.ll"));
    }

    #[test]
    fn loads() {
        check("gvn", include_str!("../../tests/opt/gvn/loads.ll"), include_str!("../../tests/opt/gvn/loads.expected.ll"));
    }

    #[test]
    fn captures() {
        check("gvn", include_str!("../../tests/opt/gvn/capture.ll"), include_str!("../../tests/opt/gvn/capture.expected.ll"));
    }

    #[test]
    fn alias() {
        check("gvn", include_str!("../../tests/opt/gvn/alias.ll"), include_str!("../../tests/opt/gvn/alias.expected.ll"));
    }

    #[test]
    fn coerce() {
        check("gvn", include_str!("../../tests/opt/gvn/coerce.ll"), include_str!("../../tests/opt/gvn/coerce.expected.ll"));
    }

    #[test]
    fn constant_geps() {
        check("gvn", include_str!("../../tests/opt/gvn/constgep.ll"), include_str!("../../tests/opt/gvn/constgep.expected.ll"));
    }
}
