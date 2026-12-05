//! `early-cse` (LLVM's `EarlyCSEPass` without MemorySSA): down the dominator tree, each
//! instruction is removed if unused, simplified ([`super::simplify`]), or replaced by an equal
//! one that dominates it; a load by the value a dominating load or store left at its address
//! with no write between (one "generation" of memory); a store of what was just loaded from its
//! address, or one a later store overwrites with no read between, removed; a branch's condition
//! known in the blocks only it leads to.
//!
//! A call is what its attributes say: one that touches no memory a value; one that only reads
//! (or only writes) replaced by an equal one of the same generation; unused, of no side
//! effect, removed.
//!
//! Not (yet): `llvm.assume` / `invariant.start` / guards, target memory intrinsics.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use core::hash::{Hash, Hasher};

use super::dom::DomTree;
use super::effects::{call_is, call_memory};
use super::poison::Facts;
use super::simplify::{Query, pure_call, removable, simplify};
use super::uses::Uses;
use super::{Context, FunctionPass};
use crate::codegen::Layout;
use crate::ir::{BinOp, BlockId, CastOp, ConstKind, Constant, Function, IPred, Inst, InstId, Module, Op, Type, Value};

pub struct EarlyCse;

impl FunctionPass for EarlyCse {
    fn name(&self) -> &str {
        "early-cse"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, cx.module, cx.layout)
    }
}

/// An instruction that is only its operands (LLVM's `SimpleValue::canHandle`).
/// What EarlyCSE takes for a value (LLVM's `SimpleValue::canHandle`): arithmetic, compares,
/// casts and the like, and calls that touch no memory.
fn simple(inst: &Inst) -> bool {
    pure_call(inst)
        || matches!(
        &inst.op,
        Op::Cast(..) | Op::FNeg(_) | Op::Bin(..) | Op::ICmp(..) | Op::FCmp(..) | Op::Select(_) | Op::ExtractElement | Op::InsertElement | Op::ShuffleVector(_) | Op::ExtractValue(_) | Op::InsertValue(_) | Op::Freeze
    )
}

/// `op` without the flags that only make poison (or fast-math ones): what two instructions
/// equal when defined share.
pub(super) fn unflagged(op: &Op) -> Op {
    let mut op = op.clone();
    match &mut op {
        Op::Bin(_, f) | Op::Cast(_, f) => *f = Default::default(),
        Op::FNeg(m) | Op::FCmp(_, m) | Op::Select(m) => *m = Default::default(),
        Op::ICmp(_, samesign) => *samesign = false,
        Op::Gep { flags, .. } => *flags = Default::default(),
        _ => {}
    }
    op
}

/// LLVM's `isIdenticalToWhenDefined`.
fn identical(a: &Inst, b: &Inst) -> bool {
    a.ty == b.ty && a.args == b.args && unflagged(&a.op) == unflagged(&b.op)
}

/// `b`'s flags kept only where `a` has them too (LLVM's `andIRFlags`).
pub(super) fn and_flags(b: &mut Op, a: &Op) {
    let fmf = |x: &mut crate::ir::FastMath, y: &crate::ir::FastMath| {
        x.reassoc &= y.reassoc;
        x.nnan &= y.nnan;
        x.ninf &= y.ninf;
        x.nsz &= y.nsz;
        x.arcp &= y.arcp;
        x.contract &= y.contract;
        x.afn &= y.afn;
    };
    match (b, a) {
        (Op::Bin(_, x), Op::Bin(_, y)) | (Op::Cast(_, x), Op::Cast(_, y)) => {
            x.int.nuw &= y.int.nuw;
            x.int.nsw &= y.int.nsw;
            x.int.exact &= y.int.exact;
            x.int.disjoint &= y.int.disjoint;
            x.nneg &= y.nneg;
            fmf(&mut x.fmf, &y.fmf);
        }
        (Op::FNeg(x), Op::FNeg(y)) | (Op::FCmp(_, x), Op::FCmp(_, y)) | (Op::Select(x), Op::Select(y)) => fmf(x, y),
        (Op::ICmp(_, x), Op::ICmp(_, y)) => *x &= *y,
        (Op::Gep { flags: x, .. }, Op::Gep { flags: y, .. }) => {
            x.inbounds &= y.inbounds;
            x.nusw &= y.nusw;
            x.nuw &= y.nuw;
        }
        _ => {}
    }
}

/// Whether an instruction is a floating-point operation (LLVM's `FPMathOperator`).
pub(super) fn fp_math(inst: &Inst) -> bool {
    match &inst.op {
        Op::FNeg(_) | Op::FCmp(..) => true,
        Op::Bin(b, _) => b.is_float(),
        Op::Cast(c, _) => matches!(c, CastOp::FPTrunc | CastOp::FPExt),
        Op::Select(_) | Op::Phi { .. } | Op::Call(_) => is_fp_type(&inst.ty),
        _ => false,
    }
}

fn is_fp_type(t: &Type) -> bool {
    match t {
        Type::Float(_) => true,
        Type::Vector { elem, .. } | Type::Array(_, elem) => is_fp_type(elem),
        Type::Struct { fields, .. } => !fields.is_empty() && fields.iter().all(|f| f == &fields[0]) && is_fp_type(&fields[0]),
        _ => false,
    }
}

/// The min / max a `select` of a compare of its arms is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flavor {
    Unknown,
    SMin,
    SMax,
    UMin,
    UMax,
}

/// A memory access as EarlyCSE looks at it (LLVM's `ParseMemoryInst` of a load or store).
#[derive(Clone)]
struct LoadValue {
    /// The load or store.
    def: InstId,
    generation: u32,
    atomic: bool,
}

struct Cse<'a> {
    dt: &'a DomTree,
    module: &'a Module,
    layout: &'a Layout,
    uses: Uses,
    /// LLVM's `AvailableValues`: an instruction, and the value an equal one is.
    values: Vec<(InstId, Value)>,
    /// The indices in `values` of each [`Cse::bucket`], oldest first.
    buckets: BTreeMap<u64, Vec<usize>>,
    /// Each value's bucket, as when it was added.
    keys: Vec<u64>,
    /// LLVM's `AvailableLoads`: an address, and what is there.
    loads: Vec<(Value, LoadValue)>,
    /// LLVM's `AvailableGEPs`: a `getelementptr`, its constant offset, and the value it is.
    geps: Vec<(InstId, Option<i64>, Value)>,
    /// LLVM's `AvailableCalls`: a call that only reads or only writes, and its generation.
    calls: Vec<(InstId, u32)>,
    generation: u32,
    changed: bool,
}

pub fn run(f: &mut Function, module: &Module, layout: &Layout) -> bool {
    let dt = DomTree::of(f);
    let Some(entry) = f.entry() else { return false };
    let mut children: Vec<Vec<BlockId>> = vec![Vec::new(); f.blocks.len()];
    for &b in dt.rpo() {
        if let Some(d) = dt.idom(b) {
            children[d.0 as usize].push(b);
        }
    }
    let mut cse = Cse { dt: &dt, module, layout, uses: Uses::of(f), values: Vec::new(), buckets: BTreeMap::new(), keys: Vec::new(), loads: Vec::new(), geps: Vec::new(), calls: Vec::new(), generation: 0, changed: false };
    // a node, the scopes' sizes to go back to, the generation its children start at, the
    // children left
    struct Node {
        scopes: (usize, usize, usize, usize),
        child_generation: u32,
        next: usize,
        block: BlockId,
    }
    let mut stack: Vec<Node> = Vec::new();
    let enter = |cse: &mut Cse<'_>, f: &mut Function, b: BlockId, generation: u32| -> Node {
        let scopes = (cse.values.len(), cse.loads.len(), cse.geps.len(), cse.calls.len());
        cse.generation = generation;
        cse.node(f, b);
        Node { scopes, child_generation: cse.generation, next: 0, block: b }
    };
    let root = enter(&mut cse, f, entry, 0);
    stack.push(root);
    while let Some(top) = stack.last_mut() {
        let b = top.block;
        if let Some(&c) = children[b.0 as usize].get(top.next) {
            top.next += 1;
            let g = top.child_generation;
            let node = enter(&mut cse, f, c, g);
            stack.push(node);
        } else {
            let (v, l, g, c) = top.scopes;
            cse.pop_values(v);
            cse.loads.truncate(l);
            cse.geps.truncate(g);
            cse.calls.truncate(c);
            stack.pop();
        }
    }
    cse.changed
}

impl Cse<'_> {
    /// LLVM's `mayReadFromMemory`, of a call by its attributes.
    fn may_read(&self, f: &Function, i: InstId) -> bool {
        call_memory(self.module, f, i).map_or_else(|| may_read(f.inst(i)), |m| m.1)
    }

    /// LLVM's `mayWriteToMemory`, of a call by its attributes.
    fn may_write(&self, f: &Function, i: InstId) -> bool {
        call_memory(self.module, f, i).map_or_else(|| may_write(f.inst(i)), |m| m.0)
    }

    /// LLVM's `mayThrow`: a call or invoke not `nounwind`, `resume`.
    fn may_throw(&self, f: &Function, i: InstId) -> bool {
        match f.inst(i).op {
            Op::Call(_) | Op::Invoke { .. } => !call_is(self.module, f, i, "nounwind"),
            Op::Resume => true,
            _ => false,
        }
    }

    /// LLVM's `wouldInstructionBeTriviallyDead`: of a call that returns, it neither writes nor
    /// throws, or is a libm call sure not to fail.
    fn removable(&self, f: &Function, i: InstId) -> bool {
        match f.inst(i).op {
            Op::Call(_) => removable(f.inst(i)) || (call_is(self.module, f, i, "willreturn") && ((!self.may_write(f, i) && !self.may_throw(f, i)) || math_noop(f.inst(i)))),
            _ => removable(f.inst(i)),
        }
    }

    /// LLVM's `SimpleValue::canHandle`: also a call of a value that touches no memory.
    fn simple(&self, f: &Function, i: InstId) -> bool {
        let inst = f.inst(i);
        simple(inst) || (matches!(inst.op, Op::Call(_)) && inst.ty != Type::Void && call_memory(self.module, f, i) == Some((false, false)) && !call_is(self.module, f, i, "convergent"))
    }

    /// LLVM's `CallValue` equality (`isIdenticalToWhenDefined`): the same callee, arguments,
    /// type, calling convention and tail marker.
    fn same_call(f: &Function, a: InstId, b: InstId) -> bool {
        let (x, y) = (f.inst(a), f.inst(b));
        let (Op::Call(c), Op::Call(d)) = (&x.op, &y.op) else { return false };
        let tail = |c: &crate::ir::Call| matches!(c.tail, crate::ir::Tail::Tail | crate::ir::Tail::MustTail);
        x.args == y.args && x.ty == y.ty && c.fty == d.fty && c.cc == d.cc && tail(c) == tail(d)
    }

    fn def<'f>(&self, f: &'f Function, v: &Value) -> Option<&'f Inst> {
        v.as_inst().map(|i| f.inst(i))
    }

    /// LLVM's `matchSelectWithOptionalNotCond`: `select c, a, b` (`c` the condition without
    /// a `not`), and the min / max it is.
    fn select_parts<'f>(&self, f: &'f Function, i: &'f Inst) -> Option<(&'f Value, &'f Value, &'f Value, Flavor)> {
        if !matches!(i.op, Op::Select(_)) {
            return None;
        }
        let (mut c, mut a, mut b) = (&i.args[0], &i.args[1], &i.args[2]);
        if let Some(d) = self.def(f, c)
            && matches!(d.op, Op::Bin(BinOp::Xor, _))
            && is_true_mask(&d.args[1])
        {
            c = &d.args[0];
            core::mem::swap(&mut a, &mut b);
        }
        let mut flavor = Flavor::Unknown;
        if let Some(d) = self.def(f, c)
            && let Op::ICmp(p, _) = d.op
        {
            let pred = if d.args[0] == *a && d.args[1] == *b {
                Some(p)
            } else if d.args[0] == *b && d.args[1] == *a {
                Some(p.swapped())
            } else {
                None
            };
            flavor = match pred {
                Some(IPred::Ugt | IPred::Uge) => Flavor::UMax,
                Some(IPred::Ult | IPred::Ule) => Flavor::UMin,
                Some(IPred::Sgt | IPred::Sge) => Flavor::SMax,
                Some(IPred::Slt | IPred::Sle) => Flavor::SMin,
                _ => Flavor::Unknown,
            };
        }
        Some((c, a, b, flavor))
    }

    /// LLVM's `isEqual` of two `SimpleValue`s.
    fn equal(&self, f: &Function, x: InstId, y: InstId) -> bool {
        let (l, r) = (f.inst(x), f.inst(y));
        if core::mem::discriminant(&l.op) != core::mem::discriminant(&r.op) {
            return false;
        }
        if let (Op::Bin(a, _), Op::Bin(b, _)) = (&l.op, &r.op)
            && a != b
        {
            return false;
        }
        if let (Op::Cast(a, _), Op::Cast(b, _)) = (&l.op, &r.op)
            && a != b
        {
            return false;
        }
        if identical(l, r) {
            return true;
        }
        match (&l.op, &r.op) {
            (Op::Bin(b, _), Op::Bin(..)) => b.is_commutative() && l.args[0] == r.args[1] && l.args[1] == r.args[0],
            (Op::ICmp(p, _), Op::ICmp(q, _)) => l.args[0] == r.args[1] && l.args[1] == r.args[0] && p.swapped() == *q,
            (Op::FCmp(p, _), Op::FCmp(q, _)) => l.args[0] == r.args[1] && l.args[1] == r.args[0] && fswapped(*p) == *q,
            (Op::Select(_), Op::Select(_)) => {
                let (Some((cl, la, lb, lf)), Some((cr, ra, rb, rf))) = (self.select_parts(f, l), self.select_parts(f, r)) else { return false };
                if lf == rf {
                    if lf != Flavor::Unknown {
                        return (la == ra && lb == rb) || (la == rb && lb == ra);
                    }
                    if cl == cr && la == ra && lb == rb {
                        return true;
                    }
                }
                if la == rb && lb == ra
                    && let (Some(dl), Some(dr)) = (self.def(f, cl), self.def(f, cr))
                    && dl.args.len() == 2
                    && dl.args == dr.args
                {
                    return match (&dl.op, &dr.op) {
                        (Op::ICmp(p, _), Op::ICmp(q, _)) => p.inverse() == *q,
                        (Op::FCmp(p, _), Op::FCmp(q, _)) => finverse(*p) == *q,
                        _ => false,
                    };
                }
                false
            }
            _ => false,
        }
    }

    fn lookup_value(&self, f: &Function, i: InstId) -> Option<Value> {
        let list = self.buckets.get(&self.bucket(f, i))?;
        list.iter().rev().map(|&n| &self.values[n]).find(|(k, _)| self.equal(f, *k, i)).map(|(_, v)| v.clone())
    }

    /// A hash equal instructions ([`Cse::equal`]) share: the operation, and the operands (as
    /// a set where they may be swapped).
    fn bucket(&self, f: &Function, i: InstId) -> u64 {
        let inst = f.inst(i);
        let one = |v: &Value| {
            let mut h = Fnv::default();
            v.hash(&mut h);
            h.finish()
        };
        let mut h = Fnv::default();
        core::mem::discriminant(&inst.op).hash(&mut h);
        match &inst.op {
            Op::Bin(b, _) => {
                b.hash(&mut h);
                h.write_u64(one(&inst.args[0]).wrapping_add(one(&inst.args[1])));
            }
            Op::ICmp(..) | Op::FCmp(..) => h.write_u64(one(&inst.args[0]).wrapping_add(one(&inst.args[1]))),
            Op::Select(_) => {
                if let Some((_, a, b, _)) = self.select_parts(f, inst) {
                    h.write_u64(one(a).wrapping_add(one(b)));
                }
            }
            op => {
                if let Op::Cast(c, _) = op {
                    c.hash(&mut h);
                }
                for a in &inst.args {
                    a.hash(&mut h);
                }
            }
        }
        h.finish()
    }

    fn push_value(&mut self, f: &Function, i: InstId, v: Value) {
        let k = self.bucket(f, i);
        self.buckets.entry(k).or_default().push(self.values.len());
        self.values.push((i, v));
        self.keys.push(k);
    }

    /// Back to the first `n` values (a scope left).
    fn pop_values(&mut self, n: usize) {
        while self.values.len() > n {
            self.values.pop();
            let k = self.keys.pop().expect("a key each");
            if let Some(l) = self.buckets.get_mut(&k) {
                l.pop();
                if l.is_empty() {
                    self.buckets.remove(&k);
                }
            }
        }
    }

    /// A `getelementptr`'s constant offset, when its indices are constants.
    fn gep_offset(&self, inst: &Inst) -> Option<i64> {
        let Op::Gep { elem, .. } = &inst.op else { return None };
        let idx: Option<Vec<i64>> = inst.args[1..]
            .iter()
            .map(|a| a.as_const().and_then(super::fold::int).map(|(w, v)| crate::ir::sign_extend(v, w) as i64))
            .collect();
        self.layout.offset(elem, &idx?).ok().map(|o| o.0)
    }

    /// The instruction a later one that only reads `ty` at the place of `def` could take
    /// (LLVM's `getOrCreateResult` without making one): a load's result, a store's value.
    fn result(f: &Function, def: InstId, ty: &Type) -> Option<Value> {
        let d = f.inst(def);
        match d.op {
            Op::Load { .. } if d.ty == *ty => Some(Value::Inst(def)),
            Op::Store { .. } if f.value_type(&d.args[0]) == *ty => Some(d.args[0].clone()),
            _ => None,
        }
    }

    /// Removes `i`, its uses `v` (LLVM's CSE of an instruction: flags of what is kept that
    /// `i` has not are dropped, if they may make poison and poison there would not be undefined).
    fn replace(&mut self, f: &mut Function, i: InstId, v: &Value, combine: bool) {
        if combine
            && let Value::Inst(k) = v
        {
            let keep = f.inst(*k);
            let drop = fp_math(keep) || {
                let facts = Facts::new(f, self.dt);
                !facts.undefined_if_poison(v)
            };
            if drop {
                let from = f.inst(i).op.clone();
                and_flags(&mut f.inst_mut(*k).op, &from);
            }
        }
        self.uses.replace(f, i, v);
        self.uses.erase(f, i);
        self.changed = true;
    }

    /// LLVM's `handleBranchCondition`: `cond` (and, down a true edge, the operands of an `and`
    /// it is; down a false one, of an `or`) known in `b`, only `pred` leading to it.
    fn branch_condition(&mut self, f: &mut Function, cond: InstId, pred: BlockId, b: BlockId, taken: bool) {
        let known = Value::Const(Constant::bool(taken));
        let mut work = vec![cond];
        let mut visited = vec![cond];
        while let Some(c) = work.pop() {
            self.push_value(f, c, known.clone());
            let dt = self.dt;
            let block_of = |u: InstId| self.uses.block(u);
            let at: Vec<(InstId, Option<BlockId>, Option<Vec<BlockId>>)> = self
                .uses
                .users(c)
                .into_iter()
                .map(|u| {
                    let blocks = match &f.inst(u).op {
                        Op::Phi { blocks, .. } => Some(blocks.clone()),
                        _ => None,
                    };
                    (u, block_of(u), blocks)
                })
                .collect();
            let n = self.uses.replace_if(f, c, &known, |u, k| {
                let Some((_, Some(ub), blocks)) = at.iter().find(|x| x.0 == u) else { return false };
                match blocks {
                    // a phi's use is at the end of the block it comes from
                    Some(bs) => {
                        let from = bs[k];
                        (*ub == b && from == pred) || dt.dominates(b, from)
                    }
                    None => dt.dominates(b, *ub),
                }
            });
            if n > 0 {
                self.changed = true;
            }
            let inst = f.inst(c);
            let parts: Option<(&Value, &Value)> = match (&inst.op, taken) {
                (Op::Bin(BinOp::And, _), true) | (Op::Bin(BinOp::Or, _), false) if inst.ty == Type::I1 => Some((&inst.args[0], &inst.args[1])),
                (Op::Select(_), true) if inst.ty == Type::I1 && is_false(&inst.args[2]) => Some((&inst.args[0], &inst.args[1])),
                (Op::Select(_), false) if inst.ty == Type::I1 && is_true(&inst.args[1]) => Some((&inst.args[0], &inst.args[2])),
                _ => None,
            };
            if let Some((x, y)) = parts {
                for v in [x, y] {
                    if let Value::Inst(o) = v
                        && simple(f.inst(*o))
                        && !visited.contains(o)
                    {
                        visited.push(*o);
                        work.push(*o);
                    }
                }
            }
        }
    }

    /// LLVM's `processNode`.
    fn node(&mut self, f: &mut Function, b: BlockId) {
        let preds = self.dt.preds(b);
        let single = if preds.len() == 1 { Some(preds[0]) } else { None };
        if single.is_none() {
            self.generation += 1;
        }
        if let Some(p) = single
            && let Some(t) = f.terminator(p)
            && let Op::CondBr(tb, fb) = f.inst(t).op
            && tb != fb
            && let Value::Inst(c) = f.inst(t).args[0]
            && simple(f.inst(c))
        {
            self.branch_condition(f, c, p, b, tb == b);
        }
        let mut last_store: Option<InstId> = None;
        for i in f.block(b).insts.clone() {
            if self.uses.is_dead(i) {
                continue;
            }
            if self.uses.unused(i) && self.removable(f, i) {
                self.uses.erase(f, i);
                self.changed = true;
                continue;
            }
            let q = Query { f, dt: self.dt, at: i };
            // simplifyLoadInst: a load from a constant global's initializer
            let folded = simplify(&q, i).or_else(|| match &f.inst(i).op {
                Op::Load { volatile: false, atomic: None, .. } => {
                    let inst = f.inst(i);
                    super::fold::load(self.module, self.layout, inst.args[0].as_const()?, &inst.ty).map(Value::Const)
                }
                _ => None,
            });
            if let Some(v) = folded {
                if !self.uses.unused(i) {
                    self.uses.replace(f, i, &v);
                    self.changed = true;
                }
                if self.removable(f, i) {
                    self.uses.erase(f, i);
                    self.changed = true;
                    continue;
                }
            }
            if self.may_throw(f, i) {
                last_store = None;
            }
            let inst = f.inst(i);
            if self.simple(f, i) {
                if let Some(v) = self.lookup_value(f, i) {
                    self.replace(f, i, &v, true);
                    continue;
                }
                self.push_value(f, i, Value::Inst(i));
                continue;
            }
            match inst.op.clone() {
                Op::Load { volatile, atomic, .. } => {
                    let unordered = atomic.as_ref().is_none_or(|a| a.ordering == crate::ir::Ordering::Unordered);
                    if volatile || !unordered {
                        last_store = None;
                        self.generation += 1;
                    }
                    let ptr = inst.args[0].clone();
                    let ty = inst.ty.clone();
                    if let Some(found) = self.loads.iter().rev().find(|(p, _)| *p == ptr).map(|x| x.1.clone())
                        && !volatile
                        && unordered
                        && !(atomic.is_some() && !found.atomic)
                        && found.generation == self.generation
                        && let Some(v) = Self::result(f, found.def, &ty)
                    {
                        self.uses.replace(f, i, &v);
                        self.uses.erase(f, i);
                        self.changed = true;
                        continue;
                    }
                    self.loads.push((ptr, LoadValue { def: i, generation: self.generation, atomic: atomic.is_some() }));
                    last_store = None;
                    continue;
                }
                Op::Gep { .. } => {
                    let off = self.gep_offset(inst);
                    let found = self.geps.iter().rev().find(|(k, o, _)| {
                        let other = f.inst(*k);
                        other.args[0] == inst.args[0]
                            && match (o, off) {
                                (Some(a), Some(b)) => *a == b,
                                _ => identical(other, inst),
                            }
                    });
                    if let Some((_, _, v)) = found {
                        let v = v.clone();
                        self.replace(f, i, &v, true);
                        continue;
                    }
                    self.geps.push((i, off, Value::Inst(i)));
                    continue;
                }
                Op::Fence(a) if a.ordering == crate::ir::Ordering::Release => continue,
                _ => {}
            }
            if self.may_read(f, i) {
                last_store = None;
            }
            // a call that only reads or only writes (not a memset: DSE does better)
            if let Some((writes, reads)) = call_memory(self.module, f, i)
                && matches!(inst.op, Op::Call(_))
                && (!writes || !reads)
                && !matches!(inst.args.first(), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. })) if n.starts_with("llvm.memset."))
            {
                if let Some(&(earlier, g)) = self.calls.iter().rev().find(|&&(c, _)| Self::same_call(f, c, i))
                    && g == self.generation
                    && self.may_read(f, earlier) == reads
                {
                    if !self.uses.unused(i) {
                        self.uses.replace(f, i, &Value::Inst(earlier));
                    }
                    self.uses.erase(f, i);
                    self.changed = true;
                    continue;
                }
                if writes {
                    self.generation += 1;
                }
                self.calls.push((i, self.generation));
                continue;
            }
            let inst = f.inst(i);
            if let Op::Store { volatile, atomic, .. } = &inst.op {
                let unordered = !volatile && atomic.as_ref().is_none_or(|a| a.ordering == crate::ir::Ordering::Unordered);
                let ptr = inst.args[1].clone();
                // a store of what was just read from its address
                if let Some(found) = self.loads.iter().rev().find(|(p, _)| *p == ptr).map(|x| x.1.clone())
                    && unordered
                    && found.generation == self.generation
                    && Self::result(f, i, &f.inst(found.def).ty) == Some(Value::Inst(found.def))
                {
                    self.uses.erase(f, i);
                    self.changed = true;
                    continue;
                }
            }
            let inst = f.inst(i);
            if self.may_write(f, i) {
                self.generation += 1;
                if let Op::Store { volatile, atomic, .. } = &inst.op {
                    let unordered = unordered_access(*volatile, atomic);
                    let is_atomic = atomic.is_some();
                    let ptr = inst.args[1].clone();
                    if let Some(earlier) = last_store {
                        let e = f.inst(earlier);
                        if e.args[1] == ptr && f.value_type(&e.args[0]) == f.value_type(&inst.args[0]) && unordered {
                            self.uses.erase(f, earlier);
                            self.changed = true;
                        }
                    }
                    self.loads.push((ptr, LoadValue { def: i, generation: self.generation, atomic: is_atomic }));
                    last_store = if unordered { Some(i) } else { None };
                }
            }
        }
    }
}

fn is_true(v: &Value) -> bool {
    matches!(v, Value::Const(Constant { ty: Type::Int(1), kind: ConstKind::Int(1) }))
}

fn is_false(v: &Value) -> bool {
    matches!(v, Value::Const(Constant { ty: Type::Int(1), kind: ConstKind::Int(0) | ConstKind::Zero }))
}

/// `-1` of `xor x, -1` (of any integer type).
fn is_true_mask(v: &Value) -> bool {
    v.as_const().and_then(super::fold::int).is_some_and(|(w, x)| x == crate::ir::truncate(u128::MAX, w))
}

fn unordered_access(volatile: bool, atomic: &Option<crate::ir::Atomic>) -> bool {
    !volatile && atomic.as_ref().is_none_or(|a| a.ordering == crate::ir::Ordering::Unordered)
}

/// LLVM's `isMathLibCallNoop`: a libm call (not `nobuiltin` nor `strictfp`) sure not to fail.
pub(super) fn math_noop(inst: &Inst) -> bool {
    let Op::Call(c) = &inst.op else { return false };
    if c.attrs.func.iter().any(|w| w == "nobuiltin" || w == "strictfp") {
        return false;
    }
    let Some(Value::Const(Constant { kind: ConstKind::Global(name), .. })) = inst.args.first() else { return false };
    super::fold::lib_call_noop(name, &c.fty, inst.call_args())
}

/// LLVM's `mayReadFromMemory`.
fn may_read(inst: &Inst) -> bool {
    if pure_call(inst) {
        return false;
    }
    match &inst.op {
        Op::Load { .. } | Op::Call(_) | Op::Invoke { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg => true,
        Op::Store { volatile, atomic, .. } => !unordered_access(*volatile, atomic),
        _ => false,
    }
}

/// LLVM's `mayWriteToMemory`.
fn may_write(inst: &Inst) -> bool {
    if pure_call(inst) {
        return false;
    }
    match &inst.op {
        Op::Store { .. } | Op::Call(_) | Op::Invoke { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg => true,
        Op::Load { volatile, atomic, .. } => !unordered_access(*volatile, atomic),
        _ => false,
    }
}

pub(super) fn fswapped(p: crate::ir::FPred) -> crate::ir::FPred {
    use crate::ir::FPred::*;
    match p {
        Ogt => Olt,
        Oge => Ole,
        Olt => Ogt,
        Ole => Oge,
        Ugt => Ult,
        Uge => Ule,
        Ult => Ugt,
        Ule => Uge,
        p => p,
    }
}

pub(super) fn finverse(p: crate::ir::FPred) -> crate::ir::FPred {
    use crate::ir::FPred::*;
    match p {
        False => True,
        True => False,
        Oeq => Une,
        Une => Oeq,
        Ogt => Ule,
        Ule => Ogt,
        Oge => Ult,
        Ult => Oge,
        Olt => Uge,
        Uge => Olt,
        Ole => Ugt,
        Ugt => Ole,
        One => Ueq,
        Ueq => One,
        Ord => Uno,
        Uno => Ord,
    }
}

/// FNV-1a, for [`Cse::bucket`].
pub(super) struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn values() {
        check("early-cse", include_str!("../../tests/opt/early-cse/values.ll"), include_str!("../../tests/opt/early-cse/values.expected.ll"));
    }

    #[test]
    fn memory() {
        check("early-cse", include_str!("../../tests/opt/early-cse/memory.ll"), include_str!("../../tests/opt/early-cse/memory.expected.ll"));
    }

    #[test]
    fn conditions() {
        check("early-cse", include_str!("../../tests/opt/early-cse/branch.ll"), include_str!("../../tests/opt/early-cse/branch.expected.ll"));
    }

    #[test]
    fn calls() {
        check("early-cse", include_str!("../../tests/opt/early-cse/calls.ll"), include_str!("../../tests/opt/early-cse/calls.expected.ll"));
    }

    #[test]
    fn constants() {
        check("early-cse", include_str!("../../tests/opt/early-cse/constants.ll"), include_str!("../../tests/opt/early-cse/constants.expected.ll"));
    }

    #[test]
    fn vectors() {
        check("early-cse", include_str!("../../tests/opt/early-cse/vectors.ll"), include_str!("../../tests/opt/early-cse/vectors.expected.ll"));
    }

    #[test]
    fn metadata_strings() {
        check("early-cse", include_str!("../../tests/opt/early-cse/mdstring.ll"), include_str!("../../tests/opt/early-cse/mdstring.expected.ll"));
    }
}
