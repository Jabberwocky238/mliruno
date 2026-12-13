//! `instcombine` (LLVM's `InstCombinePass`): each instruction is simplified
//! ([`super::simplify`]) or rewritten to a simpler or more canonical form, from a worklist, as
//! LLVM's `InstCombinerImpl::run` does; one iteration, as LLVM's pipelines run it.
//!
//! The driver is LLVM's: the worklist (its `push` that keeps an instruction where it is, its
//! deferred instructions), `prepareWorklist` (constants folded, dead blocks emptied), sinking an
//! instruction to the block of its users, a new instruction in the place and with the name of
//! the one it replaces.
//!
//! The folds done (of LLVM's many): operands ordered by complexity; reassociation of constants
//! (`SimplifyAssociativeOrCommutative`); `sub x, c` to `add x, -c`; `mul` by `-1` or a power of
//! two; `udiv` and `urem` by a power of two; `not` of a compare; a compare's constant made
//! strict, its predicate made canonical when its users take the inverse freely; `icmp eq/ne` of a
//! `zext` of an `i1` and `0`; a branch on a `not`, a branch's condition known on its edges; `getelementptr`
//! canonical forms ([`gep`]); min / max `select`s as intrinsics ([`select`]).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use super::fold;
use super::known::{Branches, Cx, Known, abs_of, known, known_at, known_elems, sign_bits, sign_bits_elems};
use super::simplify::{Query, RECURSION, removable, simplify};
use super::{Context, FunctionPass};
use crate::codegen::Layout;
use crate::ir::{
    BinOp, BlockId, CastOp, ConstKind, Constant, FPred, FastMath, Flags, Function, IPred,
    Inst, InstId, Module, Op, Type, Value, sign_extend, truncate,
};

mod aggregate;
mod alloca;
mod call;
mod compare;
mod demanded;
mod libcall;
mod libm;
mod logic;
mod float;
mod freeze;
mod gep;
pub(super) use gep::canonical;
mod gep_of_gep;
mod into_phi;
mod memcpy;
mod negator;
mod select;
mod store;
mod trunc;

pub struct InstCombine;

impl FunctionPass for InstCombine {
    fn name(&self) -> &str {
        "instcombine"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, cx)
    }
}

/// LLVM's `MaxSinkNumUsers`.
const MAX_SINK_USERS: usize = 32;

fn run(f: &mut Function, cx: &Context<'_>) -> bool {
    if f.is_declaration() {
        return false;
    }
    let mut c = Combiner::new(f, cx);
    let prepared = c.prepare();
    let ran = c.run();
    prepared | ran
}

/// What visiting an instruction did.
enum Act {
    Nothing,
    /// It changed (or its uses went to another value).
    Same,
    /// It is to be replaced by this new instruction.
    New(Box<Inst>),
}

struct Combiner<'f> {
    f: &'f mut Function,
    module: &'f Module,
    layout: &'f Layout,
    /// Where the functions called anew are declared.
    cx: &'f Context<'f>,
    dt: DomTree,
    /// Each instruction's users, once per use, the newest last.
    users: Vec<Vec<InstId>>,
    /// Each argument's users, once per use, the newest last (some may no longer use it).
    arg_users: Vec<Vec<InstId>>,
    block: Vec<Option<BlockId>>,
    dead: Vec<bool>,
    list: Vec<Option<InstId>>,
    place: Vec<Option<usize>>,
    deferred: Vec<InstId>,
    dead_edges: BTreeSet<(BlockId, BlockId)>,
    /// The instruction visited: new ones go before it.
    at: InstId,
    /// The instruction whose demanded bits are looked at: the context of what is known.
    root: InstId,
    /// What is known of the demanded bits not by the dominating conditions (LLVM's
    /// `getWithoutDomCondCache`, of the compares).
    no_dom: bool,
    changed: bool,
    /// The function's names, once a new one is made (LLVM's symbol table).
    names: Option<BTreeSet<String>>,
    /// The conditional branches visited, with their blocks (LLVM's `DomConditionCache`).
    branches: Branches,
    /// Each block's incoming blocks in the order of its first phi visited (LLVM's `PredOrder`).
    pred_order: BTreeMap<BlockId, Vec<BlockId>>,
}

fn int_of(v: &Value) -> Option<(u32, u128)> {
    v.as_const().and_then(fold::int)
}

/// The bits of an integer type, or of each element of a fixed vector of integers.
fn int_width(ty: &Type) -> Option<u32> {
    match ty {
        Type::Int(w) => Some(*w),
        Type::Vector { scalable: false, elem, .. } => match **elem {
            Type::Int(w) => Some(w),
            _ => None,
        },
        _ => None,
    }
}

/// The integer a constant is, or every element of a vector constant is (LLVM's `m_APInt`): its
/// bits and value.
fn splat_of(v: &Value) -> Option<(u32, u128)> {
    let c = v.as_const()?;
    match (&c.ty, &c.kind) {
        (Type::Vector { .. }, ConstKind::Splat(e)) => fold::int(e),
        (Type::Vector { elem, .. }, ConstKind::Zero) => int_width(elem).map(|w| (w, 0)),
        (Type::Vector { .. }, ConstKind::Aggregate(es)) => {
            let first = fold::int(es.first()?)?;
            es.iter().all(|e| fold::int(e) == Some(first)).then_some(first)
        }
        _ => fold::int(c),
    }
}

/// `v` as a constant of `ty`: an integer, or a vector of it in every element (of zeros,
/// `zeroinitializer`), as LLVM's `ConstantInt::get` of the type makes it.
fn konst_of(ty: &Type, v: u128) -> Value {
    match ty {
        Type::Vector { elem, .. } => {
            let w = int_width(elem).expect("a vector of integers");
            let v = truncate(v, w);
            if v == 0 {
                return Value::Const(Constant { ty: ty.clone(), kind: ConstKind::Zero });
            }
            Value::Const(Constant { ty: ty.clone(), kind: ConstKind::Splat(Box::new(Constant::int(w, v))) })
        }
        Type::Int(w) => Value::Const(Constant::int(*w, truncate(v, *w))),
        _ => unreachable!("an integer or a vector of integers"),
    }
}

fn is_undef(v: &Value) -> bool {
    v.as_const()
        .is_some_and(|c| fold::is_undef(c) || fold::is_poison(c))
}

fn ones(w: u32) -> u128 {
    truncate(u128::MAX, w)
}

impl<'f> Combiner<'f> {
    fn new(f: &'f mut Function, cx: &'f Context<'f>) -> Combiner<'f> {
        let (module, layout) = (cx.module, cx.layout);
        let dt = DomTree::of(f);
        let n = f.insts.len();
        let mut users = vec![Vec::new(); n];
        let mut block = vec![None; n];
        let mut arg_users = vec![Vec::new(); f.params.len()];
        for (b, i) in f.walk() {
            block[i.0 as usize] = Some(b);
            for a in &f.inst(i).args {
                match a {
                    Value::Inst(d) => users[d.0 as usize].push(i),
                    Value::Arg(k) => {
                        if let Some(u) = arg_users.get_mut(*k as usize) {
                            u.push(i);
                        }
                    }
                    _ => {}
                }
            }
        }
        Combiner {
            f,
            module,
            layout,
            cx,
            dt,
            users,
            arg_users,
            block,
            dead: vec![false; n],
            list: Vec::new(),
            place: vec![None; n],
            deferred: Vec::new(),
            dead_edges: BTreeSet::new(),
            at: InstId(0),
            root: InstId(0),
            no_dom: false,
            changed: false,
            names: None,
            branches: Branches::default(),
            pred_order: BTreeMap::new(),
        }
    }

    fn grow(&mut self) {
        let n = self.f.insts.len();
        self.users.resize(n, Vec::new());
        self.block.resize(n, None);
        self.dead.resize(n, false);
        self.place.resize(n, None);
    }

    // ---- the worklist (LLVM's `InstructionWorklist`) ----

    fn push(&mut self, i: InstId) {
        if self.dead[i.0 as usize] || self.place[i.0 as usize].is_some() {
            return;
        }
        self.place[i.0 as usize] = Some(self.list.len());
        self.list.push(Some(i));
    }

    fn add(&mut self, i: InstId) {
        if !self.deferred.contains(&i) {
            self.deferred.push(i);
        }
    }

    fn unlist(&mut self, i: InstId) {
        if let Some(p) = self.place[i.0 as usize].take() {
            self.list[p] = None;
        }
        self.deferred.retain(|&d| d != i);
    }

    fn remove_one(&mut self) -> Option<Option<InstId>> {
        let i = self.list.pop()?;
        if let Some(i) = i {
            self.place[i.0 as usize] = None;
        }
        Some(i)
    }

    /// The users of `i`, newest first (LLVM's use list), once per use.
    fn users_of(&self, i: InstId) -> Vec<InstId> {
        self.users[i.0 as usize].iter().rev().copied().collect()
    }

    fn push_users(&mut self, i: InstId) {
        for u in self.users_of(i) {
            self.push(u);
        }
    }

    fn use_decrement(&mut self, v: &Value) {
        if let Value::Inst(d) = v
            && !self.dead[d.0 as usize]
        {
            self.add(*d);
            if self.users[d.0 as usize].len() == 1 {
                let u = self.users[d.0 as usize][0];
                self.add(u);
            }
        }
    }

    // ---- the IR, its uses kept ----

    fn unuse(&mut self, v: &Value, user: InstId) {
        let us = match v {
            Value::Inst(d) => &mut self.users[d.0 as usize],
            Value::Arg(k) => match self.arg_users.get_mut(*k as usize) {
                Some(us) => us,
                None => return,
            },
            Value::Const(_) => return,
        };
        if let Some(p) = us.iter().rposition(|&u| u == user) {
            us.remove(p);
        }
    }

    /// `user` a new user of `v`.
    fn use_by(&mut self, v: &Value, user: InstId) {
        match v {
            Value::Inst(n) => self.users[n.0 as usize].push(user),
            Value::Arg(k) => {
                if let Some(us) = self.arg_users.get_mut(*k as usize) {
                    us.push(user);
                }
            }
            Value::Const(_) => {}
        }
    }

    fn set_arg(&mut self, u: InstId, k: usize, v: Value) {
        let old = core::mem::replace(&mut self.f.inst_mut(u).args[k], v.clone());
        self.unuse(&old, u);
        self.use_by(&v, u);
    }

    /// LLVM's `replaceOperand`.
    fn replace_operand(&mut self, u: InstId, k: usize, v: Value) {
        let old = self.f.inst(u).args[k].clone();
        self.set_arg(u, k, v);
        self.use_decrement(&old);
    }

    /// LLVM's `replaceAllUsesWith`.
    fn rauw(&mut self, i: InstId, v: &Value) {
        for u in self.users_of(i) {
            for k in 0..self.f.inst(u).args.len() {
                if self.f.inst(u).args[k] == Value::Inst(i) {
                    self.set_arg(u, k, v.clone());
                }
            }
        }
    }

    /// LLVM's `replaceInstUsesWith`.
    fn replace(&mut self, i: InstId, v: Value) -> Act {
        if self.users[i.0 as usize].is_empty() {
            return Act::Nothing;
        }
        self.push_users(i);
        let v = if v == Value::Inst(i) {
            Value::Const(Constant::poison(self.f.inst(i).ty.clone()))
        } else {
            v
        };
        if let Value::Inst(n) = v
            && self.users[n.0 as usize].is_empty()
            && self.f.inst(n).name.is_none()
        {
            self.f.inst_mut(n).name = self.f.inst_mut(i).name.take();
        }
        self.rauw(i, &v);
        Act::Same
    }

    fn trivially_dead(&self, i: InstId) -> bool {
        self.users[i.0 as usize].is_empty() && removable(self.f.inst(i))
    }

    /// LLVM's `eraseInstFromFunction`.
    fn erase(&mut self, i: InstId) {
        if let (Some(names), Some(n)) = (&mut self.names, &self.f.inst(i).name) {
            names.remove(n);
        }
        let args = self.f.inst(i).args.clone();
        self.unlist(i);
        if let Some(b) = self.block[i.0 as usize] {
            self.f.remove(b, i);
        }
        self.dead[i.0 as usize] = true;
        for a in &args {
            self.unuse(a, i);
        }
        for a in &args {
            self.use_decrement(a);
        }
        self.changed = true;
    }

    /// `inst` put before `before` (its uses counted): not on the worklist.
    fn insert(&mut self, inst: Inst, before: InstId) -> InstId {
        let b = self.block[before.0 as usize].unwrap();
        let n = self.f.new_inst(inst);
        self.grow();
        let pos = self
            .f
            .block(b)
            .insts
            .iter()
            .position(|&x| x == before)
            .unwrap();
        self.f.block_mut(b).insts.insert(pos, n);
        self.block[n.0 as usize] = Some(b);
        for a in self.f.inst(n).args.clone() {
            self.use_by(&a, n);
        }
        n
    }

    fn unique(&mut self, base: &str) -> String {
        let mut names = self.names.take().unwrap_or_else(|| self.f.names());
        let n = self.f.unique_name(base, &mut names);
        self.names = Some(names);
        n
    }

    /// `name`, of type `fty`, declared in the module, for a call made of it.
    fn declare(&self, name: &str, fty: &Type) {
        if let Type::Function(ft) = fty {
            self.cx.declare(crate::ir::declaration(name, ft));
        }
    }

    /// A new instruction before the one visited (LLVM's `Builder`), named `name` if not empty;
    /// one of constants is folded instead.
    fn build(&mut self, op: Op, ty: Type, args: Vec<Value>, name: &str) -> Value {
        if let Op::Bin(bop, _) = op
            && let (Some(x), Some(y)) = (args[0].as_const(), args[1].as_const())
            && let Some(c) = fold::bin(bop, x, y)
        {
            return Value::Const(c);
        }
        let name = if name.is_empty() {
            None
        } else {
            Some(self.unique(name))
        };
        let n = self.insert(Inst { op, ty, args, name }, self.at);
        self.add(n);
        Value::Inst(n)
    }

    // ---- the driver ----

    /// LLVM's `prepareWorklist`.
    fn prepare(&mut self) -> bool {
        let mut changed = false;
        let entry = self.f.entry().unwrap();
        let mut live = vec![false; self.f.blocks.len()];
        let mut order = Vec::new();
        let rpo = self.dt.rpo().to_vec();
        for b in rpo {
            if b != entry
                && self
                    .dt
                    .preds(b)
                    .iter()
                    .all(|&p| self.dead_edges.contains(&(p, b)) || self.dt.dominates(b, p))
            {
                changed |= self.only_live_successor(b, None);
                continue;
            }
            live[b.0 as usize] = true;
            for i in self.f.block(b).insts.clone() {
                // constant operands folded (ConstantFoldConstant)
                for k in 0..self.f.inst(i).args.len() {
                    if let Some(c) = self.f.inst(i).args[k].as_const()
                        && let Some(c) = gep::canonical(self.module, self.layout, c)
                    {
                        self.f.inst_mut(i).args[k] = Value::Const(c);
                        changed = true;
                    }
                }
                let inst = self.f.inst(i);
                if !self.users[i.0 as usize].is_empty()
                    && !matches!(inst.op, Op::Phi { .. })
                    && !inst.args.is_empty()
                    && inst.args.iter().all(|a| a.as_const().is_some())
                    && let Some(v @ Value::Const(_)) = simplify(
                        &Query {
                            f: self.f,
                            dt: &self.dt,
                            at: i,
                        },
                        i,
                    )
                {
                    self.rauw(i, &v);
                    if self.trivially_dead(i) {
                        self.erase(i);
                    }
                    changed = true;
                    continue;
                }
                order.push(i);
            }
            let t = self.f.terminator(b).unwrap();
            let term = self.f.inst(t);
            match &term.op {
                Op::CondBr(x, y) => {
                    if is_undef(&term.args[0]) {
                        changed |= self.only_live_successor(b, None);
                    } else if let Some((_, c)) = int_of(&term.args[0]) {
                        let s = if c != 0 { *x } else { *y };
                        changed |= self.only_live_successor(b, Some(s));
                    }
                }
                Op::Switch { default, cases } => {
                    if is_undef(&term.args[0]) {
                        changed |= self.only_live_successor(b, None);
                    } else if let Some((_, c)) = int_of(&term.args[0]) {
                        let s = cases
                            .iter()
                            .find(|(k, _)| fold::int(k).is_some_and(|(_, v)| v == c))
                            .map_or(*default, |k| k.1);
                        changed |= self.only_live_successor(b, Some(s));
                    }
                }
                _ => {}
            }
        }
        for b in self.f.layout.clone() {
            if live[b.0 as usize] {
                continue;
            }
            // removeAllNonTerminatorAndEHPadInstructions
            let insts = self.f.block(b).insts.clone();
            for &i in insts.iter().rev() {
                let inst = self.f.inst(i);
                if inst.op.is_terminator() || inst.op.is_eh_pad() {
                    continue;
                }
                if !self.users[i.0 as usize].is_empty() {
                    let p = Value::Const(Constant::poison(inst.ty.clone()));
                    self.rauw(i, &p);
                }
                self.erase(i);
                changed = true;
            }
        }
        for &i in order.iter().rev() {
            if self.dead[i.0 as usize] {
                continue;
            }
            if self.trivially_dead(i) {
                self.erase(i);
                changed = true;
                continue;
            }
            self.push(i);
        }
        self.deferred.clear();
        changed
    }

    /// The edges from `b` but to `live` are dead: what the `phi`s take on them is `poison`.
    fn only_live_successor(&mut self, b: BlockId, live: Option<BlockId>) -> bool {
        let mut changed = false;
        for s in self.f.successors(b) {
            if Some(s) == live || !self.dead_edges.insert((b, s)) {
                continue;
            }
            for i in self.f.block(s).insts.clone() {
                let Op::Phi { blocks, .. } = &self.f.inst(i).op else {
                    break;
                };
                let blocks = blocks.clone();
                for (k, p) in blocks.iter().enumerate() {
                    let a = &self.f.inst(i).args[k];
                    if *p == b && !a.as_const().is_some_and(fold::is_poison) {
                        let poison = Value::Const(Constant::poison(self.f.inst(i).ty.clone()));
                        self.set_arg(i, k, poison);
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// LLVM's `InstCombinerImpl::run`.
    fn run(&mut self) -> bool {
        loop {
            while let Some(i) = self.deferred.pop() {
                if self.dead[i.0 as usize] {
                    continue;
                }
                if self.trivially_dead(i) {
                    self.erase(i);
                    continue;
                }
                self.push(i);
            }
            let Some(i) = self.remove_one() else { break };
            let Some(i) = i else { continue };
            if self.dead[i.0 as usize] {
                continue;
            }
            if self.trivially_dead(i) {
                self.erase(i);
                continue;
            }
            if let Some(dest) = self.sink_block(i)
                && self.sink(i, dest)
            {
                self.changed = true;
                for a in self.f.inst(i).args.clone() {
                    if let Value::Inst(d) = a {
                        self.push(d);
                    }
                }
            }
            self.at = i;
            match self.visit(i) {
                Act::Nothing => {}
                Act::New(inst) => {
                    let n = self.insert(*inst, i);
                    self.rauw(i, &Value::Inst(n));
                    self.f.inst_mut(n).name = self.f.inst_mut(i).name.take();
                    self.push_users(n);
                    self.push(n);
                    self.erase(i);
                    self.changed = true;
                }
                Act::Same => {
                    if self.trivially_dead(i) {
                        self.erase(i);
                    } else {
                        self.push_users(i);
                        self.push(i);
                    }
                    self.changed = true;
                }
            }
        }
        self.changed
    }

    /// The block `i` could sink to: the one block of its users, which only `i`'s block leads
    /// to (LLVM's `getOptionalSinkBlockForInst`).
    fn sink_block(&self, i: InstId) -> Option<BlockId> {
        let bb = self.block[i.0 as usize]?;
        let mut user_block: Option<BlockId> = None;
        let mut n = 0;
        let mut seen: Vec<InstId> = Vec::new();
        for u in self.users_of(i) {
            // a user that uses `i` twice counts twice, its phi blocks each
            let inst = self.f.inst(u);
            let blocks: Vec<BlockId> = match &inst.op {
                Op::Phi { blocks, .. } => {
                    if seen.contains(&u) {
                        continue;
                    }
                    seen.push(u);
                    inst.args
                        .iter()
                        .zip(blocks)
                        .filter(|(a, _)| **a == Value::Inst(i))
                        .map(|(_, b)| *b)
                        .collect()
                }
                _ => vec![self.block[u.0 as usize]?],
            };
            for ub in blocks {
                if n > MAX_SINK_USERS {
                    return None;
                }
                if user_block.is_some_and(|p| p != ub) {
                    return None;
                }
                user_block = Some(ub);
                if n == 0 {
                    if ub == bb || !self.dt.is_reachable(ub) {
                        return None;
                    }
                    let preds = self.dt.preds(ub);
                    let unique = !preds.is_empty() && preds.iter().all(|&p| p == preds[0]);
                    if !(unique && preds[0] == bb) && !self.f.successors(ub).is_empty() {
                        return None;
                    }
                }
                n += 1;
            }
        }
        user_block
    }

    /// LLVM's `tryToSinkInstruction`, for what neither writes nor may not return.
    fn sink(&mut self, i: InstId, dest: BlockId) -> bool {
        let inst = self.f.inst(i);
        match &inst.op {
            Op::Phi { .. } | Op::Alloca { .. } => return false,
            op if op.is_eh_pad() => return false,
            // not into a block that ends in a catchswitch (no place to put it)
            _ if self.f.terminator(dest).is_some_and(|t| matches!(self.f.inst(t).op, Op::CatchSwitch { .. })) => return false,
            Op::Load {
                volatile, atomic, ..
            } => {
                if *volatile || atomic.is_some() {
                    return false;
                }
                let src = self.block[i.0 as usize].unwrap();
                let preds = self.dt.preds(dest);
                if preds.is_empty() || preds.iter().any(|&p| p != src) {
                    return false;
                }
                let insts = &self.f.block(src).insts;
                let at = insts.iter().position(|&x| x == i).unwrap();
                if insts[at + 1..].iter().any(|&s| writes(self.f.inst(s))) {
                    return false;
                }
            }
            _ => {
                // `llvm.stacksave` may go when unused, but it writes memory: it stays
                let stacksave = matches!((&inst.op, inst.args.first()), (Op::Call(_), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. }))) if n.starts_with("llvm.stacksave."));
                if !removable(inst) || stacksave {
                    return false;
                }
            }
        }
        let src = self.block[i.0 as usize].unwrap();
        self.f.remove(src, i);
        let insts = &self.f.block(dest).insts;
        let pos = insts
            .iter()
            .position(|&x| !matches!(self.f.inst(x).op, Op::Phi { .. }) && !self.f.inst(x).op.is_eh_pad())
            .unwrap_or(insts.len());
        self.f.block_mut(dest).insts.insert(pos, i);
        self.block[i.0 as usize] = Some(dest);
        true
    }

    // ---- the visits ----

    fn visit(&mut self, i: InstId) -> Act {
        // nothing of integers of more than 128 bits, not all here
        if fold::wide_inst(self.f, self.f.inst(i)) {
            return Act::Nothing;
        }
        match self.f.inst(i).op.clone() {
            Op::Bin(op, flags) => self.binary(i, op, flags),
            Op::ICmp(..) => self.icmp(i),
            Op::FCmp(pred, fmf) => self.fcmp(i, pred, fmf),
            Op::CondBr(..) => self.cond_br(i),
            Op::Cast(op @ (CastOp::ZExt | CastOp::SExt), flags) => self.ext(i, op, flags),
            Op::FNeg(fmf) => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => self.fneg(i, fmf),
            },
            Op::Cast(CastOp::IntToPtr | CastOp::PtrToInt, _) => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => self.int_ptr_pair(i).unwrap_or(Act::Nothing),
            },
            Op::Cast(CastOp::Trunc, _) => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => self.trunc(i),
            },
            Op::Cast(CastOp::SIToFP, _) => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => self.sitofp(i),
            },
            Op::Gep { .. } => self.gep(i),
            Op::Alloca { .. } => self.alloca(i),
            Op::Select(_) => self.select(i),
            Op::Load {
                volatile: false,
                atomic: None,
                ..
            } => match self.load_constant(i) {
                Some(c) => self.replace(i, Value::Const(c)),
                None => Act::Nothing,
            },
            Op::Store { .. } => self.store(i),
            Op::Ret
            | Op::Br(_)
            | Op::Switch { .. }
            | Op::Unreachable => Act::Nothing,
            Op::Call(_) => match &self.f.inst(i).args[0] {
                Value::Const(Constant { kind: ConstKind::Global(n), .. })
                    if n.starts_with("llvm.memcpy.p") || n.starts_with("llvm.memmove.p") =>
                {
                    let n = n.clone();
                    match self.mem_transfer(i, &n) {
                        // then visitCallBase, if it is still there and not volatile
                        Act::Nothing if !self.dead[i.0 as usize] && self.arg(i, 4).as_int() == Some(0) => self.call_base(i),
                        a => a,
                    }
                }
                Value::Const(Constant { kind: ConstKind::Global(n), .. }) if n.starts_with("llvm.memset.") => {
                    if self.arg(i, 3).as_int() == Some(0) {
                        self.erase(i);
                        return Act::Nothing;
                    }
                    if self.arg(i, 4).as_int() != Some(0) {
                        return Act::Nothing;
                    }
                    if let Some(a) = self.mem_set(i) {
                        return a;
                    }
                    self.call_base(i)
                }
                Value::Const(Constant { kind: ConstKind::Global(n), .. }) if n.starts_with("llvm.stackrestore.") => self.stack_restore(i),
                Value::Const(Constant { kind: ConstKind::Global(n), .. }) if n.starts_with("llvm.va_end.") => self.va_end(i),
                // simplifyCall only of a call with uses
                _ => match if self.users[i.0 as usize].is_empty() { None } else { simplify(&self.query(i), i) } {
                    Some(v) => self.replace(i, v),
                    None if self.caller_nounwind(i) => Act::Same,
                    None if self.constant_to_rhs(i) => Act::Same,
                    None => self.call_base(i),
                },
            },
            Op::Invoke { .. } => self.invoke(i),
            Op::Freeze => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => self.freeze(i),
            },
            Op::Phi { .. } => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => self.phi(i).unwrap_or(Act::Nothing),
            },
            Op::InsertValue(_) => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => self.insert_value(i),
            },
            // a constant index as an i64 (`getPreferredVectorIndex`)
            op @ (Op::ExtractElement | Op::InsertElement) => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => {
                    let k = if op == Op::ExtractElement { 1 } else { 2 };
                    match int_of(&self.arg(i, k)) {
                        Some((w, v)) if w != 64 && v <= u128::from(u64::MAX) => {
                            self.replace_operand(i, k, Value::Const(Constant::int(64, v)));
                            Act::Same
                        }
                        // SimplifyDemandedVectorElts of an extract: an element another insert
                        // of one use does not write is the vector's it inserts into
                        Some((_, k)) if op == Op::ExtractElement => match self.arg(i, 0) {
                            Value::Inst(ie)
                                if matches!(self.f.inst(ie).op, Op::InsertElement)
                                    && self.users[ie.0 as usize].len() == 1
                                    && matches!(self.f.inst(ie).ty, Type::Vector { scalable: false, .. })
                                    && int_of(&self.arg(ie, 2)).is_some_and(|(_, j)| j != k) =>
                            {
                                let v = self.arg(ie, 0);
                                self.replace_operand(i, 0, v);
                                Act::Same
                            }
                            _ => Act::Nothing,
                        },
                        _ => Act::Nothing,
                    }
                }
            },
            _ => match simplify(&self.query(i), i) {
                Some(v) => self.replace(i, v),
                None => Act::Nothing,
            },
        }
    }

    /// LLVM's `visitFCmpInst`, the part of it there is: the operands the more complex first,
    /// then the compare simplified.
    fn fcmp(&mut self, i: InstId, pred: FPred, fmf: FastMath) -> Act {
        let swap = self.complexity(&self.arg(i, 0)) < self.complexity(&self.arg(i, 1));
        if swap {
            let inst = self.f.inst_mut(i);
            inst.args.swap(0, 1);
            inst.op = Op::FCmp(super::earlycse::fswapped(pred), fmf);
        }
        if let Some(v) = simplify(&self.query(i), i) {
            return self.replace(i, v);
        }
        let done = if swap { Act::Same } else { Act::Nothing };
        // the compare of a min / max `select`: left as it is (but for a clamp the select's
        // constant makes redundant)
        if let [u] = self.users[i.0 as usize][..]
            && matches!(self.f.inst(u).op, Op::Select(_))
            && let Some(m) = self.fp_pattern(u, false)
            && !self.redundant_clamp(m.max, &m.l, &m.r)
        {
            return done;
        }
        // fcmp X, -0.0: X, 0.0
        let r = self.arg(i, 1);
        if let Some(c) = r.as_const()
            && fold::float(c).is_some_and(|x| x == 0.0 && x.is_sign_negative())
            && let Some(z) = fold::make_float(&c.ty, 0.0)
        {
            self.replace_operand(i, 1, Value::Const(z));
            return Act::Same;
        }
        done
    }

    /// LLVM's `isMinMaxCmpSelectEliminable`: whether a min / max of an integer converted
    /// (`a`) and `b` is `a`, `b` the least integer of `a`'s type (of a max) or the greatest
    /// (of a min).
    fn redundant_clamp(&self, max: bool, a: &Value, b: &Value) -> bool {
        let Some(v) = b.as_const().and_then(fold::float) else {
            return false;
        };
        let Some(d) = a.as_inst() else {
            return false;
        };
        let unsigned = match self.f.inst(d).op {
            Op::Cast(CastOp::UIToFP, _) => true,
            Op::Cast(CastOp::SIToFP, _) => false,
            _ => return false,
        };
        let Type::Int(w) = self.f.value_type(&self.arg(d, 0)) else {
            return false;
        };
        if w > 126 {
            return false;
        }
        let bound: i128 = match (max, unsigned) {
            (true, true) => 0,
            (true, false) => -(1i128 << (w - 1)),
            (false, true) => (1i128 << w) - 1,
            (false, false) => (1i128 << (w - 1)) - 1,
        };
        // exactly that integer, not one rounded to it
        v == bound as f64 && v as i128 == bound
    }

    fn query(&self, i: InstId) -> Query<'_> {
        Query {
            f: self.f,
            dt: &self.dt,
            at: i,
        }
    }

    fn arg(&self, i: InstId, k: usize) -> Value {
        self.f.inst(i).args[k].clone()
    }

    fn bin_of(&self, v: &Value) -> Option<(BinOp, Flags, InstId)> {
        let d = v.as_inst()?;
        match self.f.inst(d).op {
            Op::Bin(op, flags) => Some((op, flags, d)),
            _ => None,
        }
    }

    /// LLVM's `getComplexity`.
    fn complexity(&self, v: &Value) -> u32 {
        match v {
            Value::Const(_) => u32::from(!is_undef(v)),
            Value::Arg(_) => 3,
            Value::Inst(d) => {
                let inst = self.f.inst(*d);
                match &inst.op {
                    Op::Cast(..) | Op::FNeg(_) => 2,
                    Op::Bin(BinOp::Sub, _)
                        if int_of(&inst.args[0]).is_some_and(|(_, x)| x == 0) =>
                    {
                        2
                    }
                    Op::Bin(BinOp::Xor, _)
                        if int_of(&inst.args[1]).is_some_and(|(w, x)| x == ones(w)) =>
                    {
                        2
                    }
                    _ => 3,
                }
            }
        }
    }

    fn set_flags(&mut self, i: InstId, flags: Flags) {
        if let Op::Bin(_, f) = &mut self.f.inst_mut(i).op {
            *f = flags;
        }
    }

    fn simplify_bin(&self, i: InstId, op: BinOp, a: Value, b: Value) -> Option<Value> {
        self.query(i).bin(op, a, b, Flags::default(), RECURSION)
    }

    /// LLVM's `SimplifyAssociativeOrCommutative` (without `simplifyAssocCastAssoc`).
    fn associative(&mut self, i: InstId, op: BinOp) -> bool {
        let mut changed = false;
        let assoc = matches!(
            op,
            BinOp::Add | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor
        );
        let comm = op.is_commutative();
        loop {
            if comm && self.complexity(&self.arg(i, 0)) < self.complexity(&self.arg(i, 1)) {
                self.f.inst_mut(i).args.swap(0, 1);
                changed = true;
            }
            if !assoc || op.is_float() {
                return changed;
            }
            let Op::Bin(_, flags) = self.f.inst(i).op else {
                return changed;
            };
            let op0 = self.bin_of(&self.arg(i, 0)).filter(|b| b.0 == op);
            let op1 = self.bin_of(&self.arg(i, 1)).filter(|b| b.0 == op);
            // (A op B) op C -> A op (B op C) if B op C simplifies
            if let Some((_, f0, d)) = op0 {
                let (a, b, c) = (self.arg(d, 0), self.arg(d, 1), self.arg(i, 1));
                if let Some(v) = self.simplify_bin(i, op, b.clone(), c.clone()) {
                    self.replace_operand(i, 0, a);
                    self.replace_operand(i, 1, v);
                    let nuw = flags.int.nuw && f0.int.nuw;
                    let nsw = keeps_nsw(op, flags, &b, &c) && f0.int.nsw;
                    let mut nf = flags;
                    nf.int.disjoint = false;
                    nf.int.nuw = nuw;
                    nf.int.nsw = nsw;
                    self.set_flags(i, nf);
                    changed = true;
                    continue;
                }
            }
            // A op (B op C) -> (A op B) op C if A op B simplifies
            if let Some((_, _, d)) = op1 {
                let (a, b, c) = (self.arg(i, 0), self.arg(d, 0), self.arg(d, 1));
                if let Some(v) = self.simplify_bin(i, op, a, b) {
                    self.replace_operand(i, 0, v);
                    self.replace_operand(i, 1, c);
                    self.set_flags(i, drop_poison_flags(flags));
                    changed = true;
                    continue;
                }
            }
            if !comm {
                return changed;
            }
            // (A op B) op C -> (C op A) op B if C op A simplifies
            if let Some((_, _, d)) = op0 {
                let (a, b, c) = (self.arg(d, 0), self.arg(d, 1), self.arg(i, 1));
                if let Some(v) = self.simplify_bin(i, op, c, a) {
                    self.replace_operand(i, 0, v);
                    self.replace_operand(i, 1, b);
                    self.set_flags(i, drop_poison_flags(flags));
                    changed = true;
                    continue;
                }
            }
            // A op (B op C) -> B op (C op A) if C op A simplifies
            if let Some((_, _, d)) = op1 {
                let (a, b, c) = (self.arg(i, 0), self.arg(d, 0), self.arg(d, 1));
                if let Some(v) = self.simplify_bin(i, op, c, a) {
                    self.replace_operand(i, 0, b);
                    self.replace_operand(i, 1, v);
                    self.set_flags(i, drop_poison_flags(flags));
                    changed = true;
                    continue;
                }
            }
            // (A op C1) op (B op C2) -> (A op B) op (C1 op C2)
            if let (Some((_, f0, d0)), Some((_, f1, d1))) = (op0, op1)
                && self.users[d0.0 as usize].len() == 1
                && self.users[d1.0 as usize].len() == 1
                && let (Some(c1), Some(c2)) = (
                    self.arg(d0, 1).as_const().cloned(),
                    self.arg(d1, 1).as_const().cloned(),
                )
                && let Some(cres) = fold::bin(op, &c1, &c2)
            {
                let nuw = flags.int.nuw && f0.int.nuw && f1.int.nuw;
                let mut nflags = Flags::default();
                nflags.int.nuw = nuw && op == BinOp::Add;
                let ty = self.f.inst(i).ty.clone();
                let (a, b) = (self.arg(d0, 0), self.arg(d1, 0));
                let n = self.insert(
                    Inst {
                        op: Op::Bin(op, nflags),
                        ty,
                        args: vec![a, b],
                        name: None,
                    },
                    i,
                );
                self.add(n);
                self.f.inst_mut(n).name = self.f.inst_mut(d1).name.take();
                self.replace_operand(i, 0, Value::Inst(n));
                self.replace_operand(i, 1, Value::Const(cres));
                let mut nf = drop_poison_flags(flags);
                nf.int.nuw = nuw;
                self.set_flags(i, nf);
                changed = true;
                continue;
            }
            return changed;
        }
    }

    fn binary(&mut self, i: InstId, op: BinOp, flags: Flags) -> Act {
        if let Some(v) = simplify(&self.query(i), i) {
            return self.replace(i, v);
        }
        if matches!(
            op,
            BinOp::Add
                | BinOp::Mul
                | BinOp::And
                | BinOp::Or
                | BinOp::Xor
                | BinOp::FAdd
                | BinOp::FMul
        ) && self.associative(i, op)
        {
            return Act::Same;
        }
        let ty = self.f.inst(i).ty.clone();
        let Type::Int(w) = ty else {
            if let Some(w) = int_width(&ty) {
                return self.vector_binary(i, op, flags, w);
            }
            return self.float_binary(i, op, flags);
        };
        // SimplifyDemandedInstructionBits
        if matches!(
            op,
            BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Shl | BinOp::LShr | BinOp::AShr
        ) && let Some(a) = self.demanded_inst(i)
        {
            return a;
        }
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        let c = int_of(&y).map(|(_, v)| v);
        let new = |op: BinOp, flags: Flags, a: Value, b: Value| {
            Act::New(Box::new(Inst {
                op: Op::Bin(op, flags),
                ty: Type::Int(w),
                args: vec![a, b],
                name: None,
            }))
        };
        let konst = |v: u128| Value::Const(Constant::int(w, truncate(v, w)));
        let min_signed = 1u128 << (w - 1);
        match op {
            BinOp::Add => {
                // canonicalizeLowbitMask: (1 << N) - 1 -> ~(-1 << N)
                if c == Some(ones(w))
                    && let Some((BinOp::Shl, _, d)) = self.bin_of(&x)
                    && self.users[d.0 as usize].len() == 1
                    && int_of(&self.arg(d, 0)).is_some_and(|(_, v)| v == 1)
                {
                    let n = self.arg(d, 1);
                    let mut nf = Flags::default();
                    nf.int.nsw = true;
                    nf.int.nuw = flags.int.nuw;
                    self.at = i;
                    let mask = self.build(Op::Bin(BinOp::Shl, nf), ty.clone(), vec![konst(ones(w)), n], "notmask");
                    return new(BinOp::Xor, Flags::default(), mask, konst(ones(w)));
                }
                // foldAddWithConstant: into a phi
                if c.is_some()
                    && let Some(a) = self.bin_into_phi(i)
                {
                    return a;
                }
                if let Some(c) = c {
                    // foldAddWithConstant: (C1 - X) + C2 -> (C1 + C2) - X
                    if let Some((BinOp::Sub, _, d)) = self.bin_of(&x)
                        && let Some((_, c1)) = int_of(&self.arg(d, 0))
                    {
                        let v = self.arg(d, 1);
                        return new(BinOp::Sub, Flags::default(), konst(c1.wrapping_add(c)), v);
                    }
                    // ~X + C -> (C - 1) - X, `nsw` if the add's and C - 1 does not overflow
                    if let Some((BinOp::Xor, _, d)) = self.bin_of(&x)
                        && int_of(&self.arg(d, 1)).is_some_and(|(_, m)| m == ones(w))
                    {
                        let mut nf = Flags::default();
                        nf.int.nsw = flags.int.nsw && c != min_signed;
                        let v = self.arg(d, 0);
                        return new(BinOp::Sub, nf, konst(c.wrapping_sub(1)), v);
                    }
                }
                // foldAddWithConstant: X + signmask -> X ^ signmask
                if c == Some(min_signed) {
                    return new(BinOp::Xor, Flags::default(), x, konst(min_signed));
                }
                if let Some(c) = c
                    && let Some(a) = self.add_xor_const(x.clone(), w, c)
                {
                    return a;
                }
                if w == 1 {
                    return new(BinOp::Xor, Flags::default(), x, y);
                }
                // X + X -> X << 1
                if x == y {
                    let mut nf = Flags::default();
                    nf.int.nsw = flags.int.nsw;
                    nf.int.nuw = flags.int.nuw;
                    return new(BinOp::Shl, nf, x, konst(1));
                }
                // -A + B -> B - A; A + -B -> A - B
                let neg = |v: &Value| {
                    self.bin_of(v).and_then(|(op, _, d)| {
                        (op == BinOp::Sub
                            && int_of(&self.arg(d, 0)).is_some_and(|(_, z)| z == 0))
                        .then(|| self.arg(d, 1))
                    })
                };
                if let Some(a) = neg(&x) {
                    return new(BinOp::Sub, Flags::default(), y, a);
                }
                if let Some(b) = neg(&y) {
                    return new(BinOp::Sub, Flags::default(), x, b);
                }
                if let Some(a) = self.add_of_exts(i, w) {
                    return a;
                }
                // (A * -2^C) + B -> B - (A << C)
                for (m, b) in [(&x, &y), (&y, &x)] {
                    if let Some((BinOp::Mul, _, d)) = self.bin_of(m)
                        && self.users[d.0 as usize].len() == 1
                        && let Some((_, c)) = int_of(&self.arg(d, 1))
                        && let n = c.wrapping_neg() & ones(w)
                        && n.is_power_of_two()
                    {
                        self.at = i;
                        let a = self.arg(d, 0);
                        let k = konst(u128::from(n.trailing_zeros()));
                        let shl = self.build(Op::Bin(BinOp::Shl, Flags::default()), Type::Int(w), vec![a, k], "");
                        return new(BinOp::Sub, Flags::default(), b.clone(), shl);
                    }
                }
                let (l, r) = (self.known(&x), self.known(&y));
                // A + B -> A | B when they have no bit set in common
                if (l.zero | r.zero) == ones(w) {
                    let mut nf = Flags::default();
                    nf.int.disjoint = true;
                    return new(BinOp::Or, nf, x, y);
                }
                // (A s>> (w - 1)) + zext (A s> 0) -> (A s>> (w - 1)) | zext (A != 0)
                if let Some((BinOp::AShr, _, s)) = self.bin_of(&x)
                    && int_of(&self.arg(s, 1)).is_some_and(|(_, k)| k == u128::from(w - 1))
                    && let Value::Inst(e) = y
                    && matches!(self.f.inst(e).op, Op::Cast(CastOp::ZExt, _))
                    && self.users[e.0 as usize].len() == 1
                    && let Value::Inst(c) = self.arg(e, 0)
                    && self.users[c.0 as usize].len() == 1
                    && matches!(self.f.inst(c).op, Op::ICmp(IPred::Sgt, _))
                    && self.arg(c, 0) == self.arg(s, 0)
                    && int_of(&self.arg(c, 1)).is_some_and(|(_, z)| z == 0)
                {
                    self.at = i;
                    let a = self.arg(s, 0);
                    let ne = self.build(Op::ICmp(IPred::Ne, Default::default()), Type::I1, vec![a, konst(0)], "isnotnull");
                    let z = self.build(Op::Cast(CastOp::ZExt, Flags::default()), Type::Int(w), vec![ne], "isnotnull.zext");
                    return new(BinOp::Or, Flags::default(), x, z);
                }
                self.no_wrap(i, true, flags, &l, &r)
            }
            BinOp::Sub => {
                // X - (0 - Y) -> X + Y; X - C -> X + -C
                if let Some((BinOp::Sub, f1, d)) = self.bin_of(&y)
                    && int_of(&self.arg(d, 0)).is_some_and(|(_, z)| z == 0)
                {
                    let mut nf = Flags::default();
                    nf.int.nsw = f1.int.nsw && flags.int.nsw;
                    let v = self.arg(d, 1);
                    return new(BinOp::Add, nf, x, v);
                }
                if let Some(c) = c {
                    let mut nf = Flags::default();
                    nf.int.nsw = flags.int.nsw && c != min_signed;
                    return new(BinOp::Add, nf, x, konst(c.wrapping_neg()));
                }
                // sub X, Y -> add (-Y), X, -Y made of what Y is (the Negator); not of a
                // negation a select of it and of Y makes abs / nabs
                let negation = int_of(&x).is_some_and(|(_, z)| z == 0);
                let abs = negation
                    && self.users_of(i).into_iter().any(|u| {
                        matches!(self.f.inst(u).op, Op::Select(_)) && {
                            let a = &self.f.inst(u).args;
                            (a[1] == y && a[2] == Value::Inst(i)) || (a[2] == y && a[1] == Value::Inst(i))
                        }
                    });
                if !abs && let Some(neg) = self.negate(negation, negation && flags.int.nsw, &y) {
                    return new(BinOp::Add, Flags::default(), neg, x);
                }
                if negation {
                    let (l, r) = (self.known(&x), self.known(&y));
                    return self.no_wrap(i, false, flags, &l, &r);
                }
                // (X + -1) - Y -> ~Y + X
                if let Some((BinOp::Add, _, d)) = self.bin_of(&x)
                    && self.users[d.0 as usize].len() == 1
                    && int_of(&self.arg(d, 1)).is_some_and(|(_, m)| m == ones(w))
                {
                    let not = self.build(Op::Bin(BinOp::Xor, Flags::default()), Type::Int(w), vec![y, konst(ones(w))], "");
                    let a = self.arg(d, 0);
                    return new(BinOp::Add, Flags::default(), not, a);
                }
                let one_sub = |s: &Self, v: &Value| {
                    s.bin_of(v)
                        .filter(|&(op, _, d)| op == BinOp::Sub && s.users[d.0 as usize].len() == 1)
                        .map(|(_, f, d)| (s.arg(d, 0), s.arg(d, 1), f))
                };
                // ((X - Y) + Z) - W -> (X + Z) - (Y + W)
                if let Some((BinOp::Add, _, d)) = self.bin_of(&x)
                    && self.users[d.0 as usize].len() == 1
                {
                    let (a, b) = (self.arg(d, 0), self.arg(d, 1));
                    let found = one_sub(self, &a).map(|s| (s, b.clone())).or_else(|| one_sub(self, &b).map(|s| (s, a.clone())));
                    if let Some(((sx, sy, _), z)) = found {
                        let xz = self.build(Op::Bin(BinOp::Add, Flags::default()), Type::Int(w), vec![sx, z], "");
                        let yw = self.build(Op::Bin(BinOp::Add, Flags::default()), Type::Int(w), vec![sy, y], "");
                        return new(BinOp::Sub, Flags::default(), xz, yw);
                    }
                }
                // (X - Y) - W -> X - (Y + W)
                if let Some((sx, sy, f0)) = one_sub(self, &x) {
                    let nuw = flags.int.nuw && f0.int.nuw;
                    let nsw = nuw && flags.int.nsw && f0.int.nsw;
                    let mut nf = Flags::default();
                    nf.int.nuw = nuw;
                    nf.int.nsw = nsw;
                    let add = self.build(Op::Bin(BinOp::Add, nf), Type::Int(w), vec![sy, y], "");
                    return new(BinOp::Sub, nf, sx, add);
                }
                let (l, r) = (self.known(&x), self.known(&y));
                self.no_wrap(i, false, flags, &l, &r)
            }
            // i1 mul: and
            BinOp::Mul if w == 1 => new(BinOp::And, Flags::default(), x, y),
            BinOp::Mul => {
                let Some(c) = c else { return self.mul_no_wrap(i, flags) };
                if c == ones(w) {
                    let mut nf = Flags::default();
                    nf.int.nsw = flags.int.nsw;
                    return new(BinOp::Sub, nf, konst(0), x);
                }
                // (X << C2) * C1 -> X * (C1 << C2)
                if let Some((BinOp::Shl, f0, d)) = self.bin_of(&x)
                    && let Some((_, c2)) = int_of(&self.arg(d, 1))
                    && c2 < u128::from(w)
                {
                    let shl = truncate(c << c2, w);
                    let mut nf = Flags::default();
                    nf.int.nuw = flags.int.nuw && f0.int.nuw;
                    nf.int.nsw = flags.int.nsw && f0.int.nsw && shl != min_signed;
                    let v = self.arg(d, 0);
                    return new(BinOp::Mul, nf, v, konst(shl));
                }
                if c.is_power_of_two() {
                    let k = c.trailing_zeros();
                    let mut nf = Flags::default();
                    nf.int.nuw = flags.int.nuw;
                    nf.int.nsw = flags.int.nsw && k != w - 1;
                    return new(BinOp::Shl, nf, x, konst(u128::from(k)));
                }
                // foldBinOpIntoSelectOrPhi
                if let Some(a) = self.bin_into_phi(i) {
                    return a;
                }
                self.mul_no_wrap(i, flags)
            }
            BinOp::SDiv | BinOp::UDiv
                if let Some(c2) = c
                    && let Some(a) = self.div_of_div(op, &x, c2, w) =>
            {
                a
            }
            BinOp::SDiv | BinOp::UDiv
                if c.is_none()
                    && let Some(a) = self.div_by_select_one(i, op, flags, &x, &y, w) =>
            {
                a
            }
            BinOp::SDiv => {
                let Some(c) = c else {
                    // both non-negative: udiv
                    if self.known(&x).sign_bit_zero() && self.known(&y).sign_bit_zero() {
                        let mut nf = Flags::default();
                        nf.int.exact = flags.int.exact;
                        return new(BinOp::UDiv, nf, x, y);
                    }
                    return Act::Nothing;
                };
                let nsw = Flags {
                    int: crate::ir::IntFlags {
                        nsw: true,
                        ..Default::default()
                    },
                    ..Flags::default()
                };
                let exact = Flags {
                    int: crate::ir::IntFlags {
                        exact: true,
                        ..Default::default()
                    },
                    ..Flags::default()
                };
                // sdiv X, -1 -> -X
                if c == ones(w) {
                    return new(BinOp::Sub, nsw, konst(0), x);
                }
                // X / INT_MIN -> zext (X == INT_MIN)
                if c == min_signed {
                    let cmp = self.build(
                        Op::ICmp(IPred::Eq, false),
                        Type::I1,
                        vec![x, konst(min_signed)],
                        "",
                    );
                    return Act::New(Box::new(Inst {
                        op: Op::Cast(CastOp::ZExt, Flags::default()),
                        ty,
                        args: vec![cmp],
                        name: None,
                    }));
                }
                let neg = truncate(c.wrapping_neg(), w);
                if flags.int.exact {
                    // sdiv exact X, 1<<C -> ashr exact X, C
                    if c.is_power_of_two() && c < min_signed {
                        return new(BinOp::AShr, exact, x, konst(u128::from(c.trailing_zeros())));
                    }
                    // sdiv exact X, -1<<C -> -(ashr exact X, C)
                    if neg.is_power_of_two() {
                        let name = format!(
                            "{}.neg",
                            self.f.inst(i).name.as_deref().unwrap_or("")
                        );
                        let a = self.build(
                            Op::Bin(BinOp::AShr, exact),
                            ty,
                            vec![x, konst(u128::from(neg.trailing_zeros()))],
                            &name,
                        );
                        return new(BinOp::Sub, nsw, konst(0), a);
                    }
                }
                let k = self.known(&x);
                // the dividend a multiple of the power of two: exact
                if !flags.int.exact
                    && (c.is_power_of_two() || neg.is_power_of_two())
                    && k.trailing_zeros() >= c.trailing_zeros()
                {
                    let mut nf = flags;
                    nf.int.exact = true;
                    self.set_flags(i, nf);
                    return Act::Same;
                }
                // both non-negative: udiv
                if k.sign_bit_zero() && c < min_signed {
                    let mut nf = Flags::default();
                    nf.int.exact = flags.int.exact;
                    return new(BinOp::UDiv, nf, x, y);
                }
                Act::Nothing
            }
            BinOp::UDiv => {
                let Some(c) = c.filter(|c| c.is_power_of_two()) else {
                    return Act::Nothing;
                };
                let mut nf = Flags::default();
                nf.int.exact = flags.int.exact;
                let name = self.f.inst(i).name.clone().unwrap_or_default();
                let v = self.build(
                    Op::Bin(BinOp::LShr, nf),
                    ty,
                    vec![x, konst(u128::from(c.trailing_zeros()))],
                    &name,
                );
                self.replace(i, v)
            }
            BinOp::SRem => {
                // X % -C -> X % C
                if let Some(c) = c
                    && c & min_signed != 0
                    && c != min_signed
                {
                    self.replace_operand(i, 1, konst(truncate(c.wrapping_neg(), w)));
                    return Act::Same;
                }
                // both non-negative: urem
                if self.known(&y).sign_bit_zero() && self.known(&x).sign_bit_zero() {
                    return new(BinOp::URem, Flags::default(), x, y);
                }
                Act::Nothing
            }
            BinOp::URem => {
                let Some(c) = c.filter(|c| c.is_power_of_two()) else {
                    // X urem Y -> X and Y-1, Y a power of two (or zero)
                    if super::known::power_of_two(self.f, &y, true, 0) {
                        self.at = i;
                        let m = self.build(Op::Bin(BinOp::Add, Flags::default()), ty.clone(), vec![y, konst(ones(w))], "");
                        return new(BinOp::And, Flags::default(), x, m);
                    }
                    return Act::Nothing;
                };
                new(BinOp::And, Flags::default(), x, konst(c - 1))
            }
            // visitLShr: lshr (zext iM X to iN), C --> zext (lshr X, C) to iN
            BinOp::LShr
                if let Some(c) = c
                    && let Some(d) = x.as_inst()
                    && self.users[d.0 as usize].len() == 1
                    && let Op::Cast(CastOp::ZExt, _) = self.f.inst(d).op
                    && let Type::Int(xw) = self.f.value_type(&self.arg(d, 0))
                    && u128::from(xw) > c
                    && self.should_change(w, xw) =>
            {
                let a = self.arg(d, 0);
                let v = self.build(
                    Op::Bin(BinOp::LShr, Flags::default()),
                    Type::Int(xw),
                    vec![a, Value::Const(Constant::int(xw, c))],
                    "",
                );
                Act::New(Box::new(Inst {
                    op: Op::Cast(CastOp::ZExt, Flags::default()),
                    ty,
                    args: vec![v],
                    name: None,
                }))
            }
            // (X >> C) << C --> X & (-1 << C): of an lshr of one use, the and in its place and
            // of its name (`foldShiftedShift`), else new (visitShl)
            BinOp::Shl
                if let Some(c) = c
                    && c < u128::from(w)
                    && let Some((sop @ (BinOp::LShr | BinOp::AShr), _, d)) = self.bin_of(&x)
                    && self.arg(d, 1) == y =>
            {
                let a = self.arg(d, 0);
                let mask = konst(truncate(ones(w) << c, w));
                if sop == BinOp::LShr && self.users[d.0 as usize].len() == 1 {
                    let name = self.f.inst_mut(d).name.take();
                    let n = self.insert(Inst { op: Op::Bin(BinOp::And, Flags::default()), ty: Type::Int(w), args: vec![a, mask], name }, d);
                    self.add(n);
                    return self.replace(i, Value::Inst(n));
                }
                new(BinOp::And, Flags::default(), a, mask)
            }
            BinOp::Shl | BinOp::LShr | BinOp::AShr => self
                .shift_of_shift(i, op, flags, w)
                .or_else(|| self.shift_of_cmp(i, op, w))
                .unwrap_or_else(|| self.shift_flags(i, op, flags, &x, &y, w)),
            BinOp::And | BinOp::Or
                if w == 1
                    && let Some(a) = self.and_or_ranges(i, op == BinOp::And) =>
            {
                a
            }
            BinOp::And => {
                // what the mask clears is known to be clear already
                if let Some(c) = c
                    && (!self.known(&x).zero & ones(w)) & !c == 0
                {
                    return self.replace(i, x);
                }
                if let Some(a) = self.and_neg_bit(i) {
                    return a;
                }
                if let Some(a) = self.and_bool(i) {
                    return a;
                }
                if let Some(c) = c
                    && let Some(a) = self.and_through_constant(i, c, w)
                {
                    return a;
                }
                self.bin_into_phi(i).or_else(|| self.casted_logic(i)).unwrap_or(Act::Nothing)
            }
            BinOp::Or => {
                if !flags.int.disjoint {
                    let (l, r) = (self.known(&x), self.known(&y));
                    if (l.zero | r.zero) == ones(w) {
                        let mut nf = flags;
                        nf.int.disjoint = true;
                        self.set_flags(i, nf);
                        return Act::Same;
                    }
                }
                if let Some(a) = self.signum(i, w) {
                    return a;
                }
                self.bin_into_phi(i).or_else(|| self.casted_logic(i)).unwrap_or(Act::Nothing)
            }
            BinOp::Xor => {
                // foldNot: not (cmp) -> the inverse cmp, if it has no other use
                if c == Some(ones(w))
                    && let Some(d) = x.as_inst()
                    && self.users[d.0 as usize].len() == 1
                    && let Op::ICmp(pred, samesign) = self.f.inst(d).op
                {
                    self.f.inst_mut(d).op = Op::ICmp(pred.inverse(), samesign);
                    return self.replace(i, x);
                }
                self.bin_into_phi(i).or_else(|| self.casted_logic(i)).unwrap_or(Act::Nothing)
            }
            _ => Act::Nothing,
        }
    }

    /// [`Self::binary`] of a vector of integers, the part of it written for any integer type:
    /// demanded bits; of a splat constant, the xor folds of `add`, `and` through a constant;
    /// the flags of shifts.
    fn vector_binary(&mut self, i: InstId, op: BinOp, flags: Flags, w: u32) -> Act {
        if matches!(op, BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Shl | BinOp::LShr | BinOp::AShr)
            && let Some(a) = self.demanded_inst(i)
        {
            return a;
        }
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        let c = splat_of(&y).map(|(_, v)| v);
        let ty = self.f.inst(i).ty.clone();
        match op {
            BinOp::Add => {
                // foldAddWithConstant: into a phi
                if c.is_some()
                    && let Some(a) = self.bin_into_phi(i)
                {
                    return a;
                }
                let Some(c) = c else { return Act::Nothing };
                // X + signmask -> X ^ signmask
                if c == 1u128 << (w - 1) {
                    return Act::New(Box::new(Inst { op: Op::Bin(BinOp::Xor, Flags::default()), ty: ty.clone(), args: vec![x, konst_of(&ty, c)], name: None }));
                }
                self.add_xor_const(x, w, c).unwrap_or(Act::Nothing)
            }
            BinOp::And => {
                // what the mask clears is known to be clear already
                if let Some(c) = c
                    && (!self.known_e(&x).zero & ones(w)) & !c == 0
                {
                    return self.replace(i, x);
                }
                if let Some(a) = self.and_neg_bit(i) {
                    return a;
                }
                if let Some(a) = self.and_bool(i) {
                    return a;
                }
                if let Some(c) = c
                    && let Some(a) = self.and_through_constant(i, c, w)
                {
                    return a;
                }
                self.bin_into_phi(i).unwrap_or(Act::Nothing)
            }
            BinOp::Or | BinOp::Xor => self.bin_into_phi(i).unwrap_or(Act::Nothing),
            BinOp::Mul if w == 1 => Act::New(Box::new(Inst { op: Op::Bin(BinOp::And, Flags::default()), ty, args: vec![x, y], name: None })),
            // mul X, (1 << C) -> shl X, C, of each element
            BinOp::Mul if let Some(k) = self.log2_elems(&y, &ty) => {
                let mut nf = Flags::default();
                nf.int.nuw = flags.int.nuw;
                // (nsw of a splat only)
                nf.int.nsw = flags.int.nsw && splat_of(&k).is_some_and(|(_, s)| s != u128::from(w - 1));
                Act::New(Box::new(Inst { op: Op::Bin(BinOp::Shl, nf), ty, args: vec![x, k], name: None }))
            }
            BinOp::Shl | BinOp::LShr | BinOp::AShr => self.shift_of_cmp(i, op, w).unwrap_or_else(|| self.shift_flags(i, op, flags, &x, &y, w)),
            _ => Act::Nothing,
        }
    }

    /// `visitOr`'s signum: `or (ashr X, w-1), zext (icmp ne|sgt X, 0)` (either way round, one
    /// of them of one use) is `llvm.scmp(X, 0)`.
    fn signum(&mut self, i: InstId, w: u32) -> Option<Act> {
        let ty = self.f.inst(i).ty.clone();
        if ty != Type::Int(w) {
            return None;
        }
        let (a, b) = (self.arg(i, 0), self.arg(i, 1));
        for (sh, ext) in [(&a, &b), (&b, &a)] {
            let (Some(s), Some(e)) = (sh.as_inst(), ext.as_inst()) else { continue };
            if !matches!(self.f.inst(s).op, Op::Bin(BinOp::AShr, _))
                || int_of(&self.arg(s, 1)).is_none_or(|(_, k)| k != u128::from(w - 1))
                || !matches!(self.f.inst(e).op, Op::Cast(CastOp::ZExt, _))
            {
                continue;
            }
            let x = self.arg(s, 0);
            let Some(c) = self.arg(e, 0).as_inst() else { continue };
            if !matches!(self.f.inst(c).op, Op::ICmp(IPred::Ne | IPred::Sgt, _))
                || self.arg(c, 0) != x
                || int_of(&self.arg(c, 1)).is_none_or(|(_, k)| k != 0)
                || (self.users[s.0 as usize].len() != 1 && self.users[e.0 as usize].len() != 1)
            {
                continue;
            }
            return Some(self.three_way(i, true, x, Value::Const(Constant::int(w, 0))));
        }
        None
    }

    /// `i` replaced by `llvm.scmp(a, b)` (`signed`) or `llvm.ucmp(a, b)`, of integers.
    fn three_way(&mut self, i: InstId, signed: bool, a: Value, b: Value) -> Act {
        let ty = self.f.inst(i).ty.clone();
        let at = self.f.value_type(&a);
        let (Some(rw), Some(aw)) = (ty.int_bits(), at.int_bits()) else {
            return Act::Nothing;
        };
        let name = alloc::format!("llvm.{}cmp.i{rw}.i{aw}", if signed { 's' } else { 'u' });
        let fty = Type::Function(Box::new(crate::ir::FunctionType { ret: ty.clone(), params: vec![at.clone(), at], vararg: false }));
        self.declare(&name, &fty);
        self.at = i;
        let callee = Value::Const(Constant::global(name));
        let mut call = crate::ir::Call { fty, ..crate::ir::Call::default() };
        call.attrs.args = vec![Default::default(); 2];
        let v = self.build(Op::Call(call), ty, vec![callee, a, b], "");
        self.replace(i, v)
    }

    /// `visitAdd`'s `zext(A) + sext(A)` of a bool as 0, and `sext(A < B) + zext(A > B)` as
    /// `llvm.scmp` / `llvm.ucmp` of A and B.
    fn add_of_exts(&mut self, i: InstId, w: u32) -> Option<Act> {
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        let ext = |s: &Self, v: &Value, op: CastOp| match v {
            Value::Inst(d) if matches!(s.f.inst(*d).op, Op::Cast(o, _) if o == op) => Some(s.arg(*d, 0)),
            _ => None,
        };
        for (sx, zx) in [(&x, &y), (&y, &x)] {
            let (Some(a), Some(b)) = (ext(self, sx, CastOp::SExt), ext(self, zx, CastOp::ZExt)) else { continue };
            if a == b && self.f.value_type(&a) == Type::I1 {
                return Some(self.replace(i, Value::Const(Constant::int(w, 0))));
            }
            let cmp = |s: &Self, v: &Value| match v {
                Value::Inst(d) => match s.f.inst(*d).op {
                    Op::ICmp(p, _) => Some((p, s.arg(*d, 0), s.arg(*d, 1))),
                    _ => None,
                },
                _ => None,
            };
            let (Some((mut lp, mut l0, mut l1)), Some((gp, g0, g1))) = (cmp(self, &a), cmp(self, &b)) else { continue };
            if !self.f.value_type(&l0).is_int() {
                continue;
            }
            let mut gp = if (g0.clone(), g1.clone()) == (l0.clone(), l1.clone()) {
                gp
            } else if (g0, g1) == (l1.clone(), l0.clone()) {
                gp.swapped()
            } else {
                continue;
            };
            if matches!(lp, IPred::Sgt | IPred::Ugt) {
                core::mem::swap(&mut lp, &mut gp);
                core::mem::swap(&mut l0, &mut l1);
            }
            let signed = |p: IPred| matches!(p, IPred::Slt | IPred::Sgt);
            if matches!(lp, IPred::Slt | IPred::Ult)
                && matches!(gp, IPred::Sgt | IPred::Ugt)
                && signed(lp) == signed(gp)
            {
                return Some(self.three_way(i, signed(lp), l0, l1));
            }
        }
        None
    }

    fn icmp(&mut self, i: InstId) -> Act {
        let mut changed = false;
        if self.complexity(&self.arg(i, 0)) < self.complexity(&self.arg(i, 1)) {
            self.f.inst_mut(i).args.swap(0, 1);
            if let Op::ICmp(p, s) = self.f.inst(i).op {
                self.f.inst_mut(i).op = Op::ICmp(p.swapped(), s);
            }
            changed = true;
        }
        if let Some(v) = simplify(&self.query(i), i) {
            return self.replace(i, v);
        }
        let Op::ICmp(pred, _) = self.f.inst(i).op else {
            return Act::Nothing;
        };
        if let Some(b) = self
            .global_address_vs_zero(pred, &self.arg(i, 0), &self.arg(i, 1))
            .or_else(|| self.global_address_vs_zero(pred.swapped(), &self.arg(i, 1), &self.arg(i, 0)))
        {
            return self.replace(i, Value::Const(Constant::bool(b)));
        }
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        let new = |p: IPred, a: Value, b: Value| {
            Act::New(Box::new(Inst {
                op: Op::ICmp(p, false),
                ty: Type::I1,
                args: vec![a, b],
                name: None,
            }))
        };
        if self.f.value_type(&x).scalar() == &Type::I1 {
            return self.icmp_bool(i, pred, x, y);
        }
        // canonicalizeCmpWithConstant: x <= C -> x < C+1, x >= C -> x > C-1
        if let Some((w, c)) = int_of(&y)
            && matches!(pred, IPred::Sle | IPred::Sge | IPred::Ule | IPred::Uge)
        {
            let extreme = match pred {
                IPred::Sle => c == ones(w) >> 1,
                IPred::Sge => c == 1u128 << (w - 1),
                IPred::Ule => c == ones(w),
                _ => c == 0,
            };
            if !extreme {
                let (p, k) = match pred {
                    IPred::Sle => (IPred::Slt, c.wrapping_add(1)),
                    IPred::Ule => (IPred::Ult, c.wrapping_add(1)),
                    IPred::Sge => (IPred::Sgt, c.wrapping_sub(1)),
                    _ => (IPred::Ugt, c.wrapping_sub(1)),
                };
                return new(p, x, Value::Const(Constant::int(w, truncate(k, w))));
            }
        }
        // canonicalizeICmpPredicate: the inverse predicate, its users swapped
        if matches!(
            pred,
            IPred::Ne | IPred::Sle | IPred::Sge | IPred::Ule | IPred::Uge
        ) && self.freely_invertible(i)
        {
            if let Op::ICmp(p, _) = &mut self.f.inst_mut(i).op {
                *p = pred.inverse();
            }
            let name = self.f.inst_mut(i).name.take().unwrap_or_default();
            if let Some(names) = &mut self.names {
                names.remove(&name);
            }
            let n = self.unique(&alloc::format!("{name}.not"));
            self.f.inst_mut(i).name = Some(n);
            self.invert_users(i);
            return Act::Same;
        }
        if let Some(a) = self.icmp_known(i, pred, &x, &y) {
            return a;
        }
        // foldICmpSubConstant: (C1 - Y) == C --> Y == C1 - C; X - Y == 0 --> X == Y (no phi
        // using the subtraction)
        if matches!(pred, IPred::Eq | IPred::Ne)
            && let Some((w, c)) = int_of(&y)
            && let Some((BinOp::Sub, _, d)) = self.bin_of(&x)
        {
            let (a, b) = (self.arg(d, 0), self.arg(d, 1));
            if let Some((_, k)) = int_of(&a) {
                return new(pred, b, Value::Const(Constant::int(w, truncate(k.wrapping_sub(c), w))));
            }
            if c == 0
                && !self.users[d.0 as usize]
                    .iter()
                    .any(|&u| matches!(self.f.inst(u).op, Op::Phi { .. }))
            {
                return new(pred, a, b);
            }
        }
        let samesign = matches!(self.f.inst(i).op, Op::ICmp(_, true));
        if let Some(a) = self.icmp_binop_const(i, pred, samesign) {
            return a;
        }
        // foldIRemByPowerOfTwoToBitTest: (X % 2^k) ==/!= 0 -> (X & (2^k - 1)) ==/!= 0
        if matches!(pred, IPred::Eq | IPred::Ne)
            && int_of(&y).is_some_and(|(_, c)| c == 0)
            && let Some((BinOp::SRem | BinOp::URem, _, d)) = self.bin_of(&x)
            && self.users[d.0 as usize].len() == 1
            && let Some((w, c)) = int_of(&self.arg(d, 1))
            && c.is_power_of_two()
        {
            let a = self.arg(d, 0);
            let mask = Value::Const(Constant::int(w, c - 1));
            let masked = self.build(
                Op::Bin(BinOp::And, Flags::default()),
                Type::Int(w),
                vec![a, mask],
                "",
            );
            return new(pred, masked, y.clone());
        }
        // icmp eq/ne (zext i1 b), 0 -> icmp eq/ne b, false
        if matches!(pred, IPred::Eq | IPred::Ne)
            && int_of(&y).is_some_and(|(_, c)| c == 0)
            && let Some(d) = x.as_inst()
            && let Op::Cast(CastOp::ZExt, _) = self.f.inst(d).op
            && self.f.value_type(&self.arg(d, 0)) == Type::I1
        {
            let b = self.arg(d, 0);
            return new(pred, b, Value::Const(Constant::bool(false)));
        }
        if let Some(a) = self.icmp_ext(i, pred) {
            return a;
        }
        if let Some(a) = self.icmp_and_offset_pow2(i, pred, &x, &y) {
            return a;
        }
        // x >u SMAX --> x <s 0, x <u SMIN --> x >s -1; not of a min / max or abs select
        // (`matchSelectPattern`: the select of the compare's operands, or of one and its
        // negation)
        if let Some((w, c)) = int_of(&y)
            && ((pred == IPred::Ugt && c == ones(w) >> 1) || (pred == IPred::Ult && c == 1u128 << (w - 1)))
        {
            let us = &self.users[i.0 as usize];
            let neg_of = |s: &Self, a: &Value, b: &Value| matches!(s.bin_of(a), Some((BinOp::Sub, _, d)) if int_of(&s.arg(d, 0)).is_some_and(|(_, z)| z == 0) && s.arg(d, 1) == *b);
            let min_max = us.len() == 1 && matches!(self.f.inst(us[0]).op, Op::Select(_)) && self.f.inst(us[0]).args[0] == Value::Inst(i) && {
                let (t, e) = (self.arg(us[0], 1), self.arg(us[0], 2));
                ((t == x && e == y) || (t == y && e == x)) || neg_of(self, &t, &e) || neg_of(self, &e, &t)
            };
            if !min_max {
                return if pred == IPred::Ugt {
                    new(IPred::Slt, x, Value::Const(Constant::int(w, 0)))
                } else {
                    new(IPred::Sgt, x, Value::Const(Constant::int(w, ones(w))))
                };
            }
        }
        if let Some(a) = self.icmp_subs(pred, &x, &y) {
            return a;
        }
        if changed { Act::Same } else { Act::Nothing }
    }

    /// `foldICmpBinOp` of subtractions, where they cannot wrap the compare's way (an equality,
    /// an unsigned one `nuw`, a signed one `nsw`): `(A-B) pred A` as `0 pred B`, `C pred (C-D)`
    /// as `D pred 0`, `(A-B) pred (C-B)` as `A pred C`, `(A-B) pred (A-D)` as `D pred B`.
    fn icmp_subs(&mut self, pred: IPred, x: &Value, y: &Value) -> Option<Act> {
        let equality = matches!(pred, IPred::Eq | IPred::Ne);
        let ok = |fl: Flags| equality || (!pred.is_signed() && fl.int.nuw) || (pred.is_signed() && fl.int.nsw);
        let sub = |s: &Self, v: &Value| match s.bin_of(v) {
            Some((BinOp::Sub, fl, d)) => Some((s.arg(d, 0), s.arg(d, 1), ok(fl))),
            _ => None,
        };
        let (l, r) = (sub(self, x), sub(self, y));
        let ty = self.f.value_type(x);
        let new = |p: IPred, a: Value, b: Value| Some(Act::New(Box::new(Inst { op: Op::ICmp(p, false), ty: select::bool_of(&ty), args: vec![a, b], name: None })));
        let zero = || konst_of(&ty, 0);
        if let Some((a, b, true)) = &l
            && a == y
        {
            return new(pred, zero(), b.clone());
        }
        if let Some((c, d, true)) = &r
            && c == x
        {
            return new(pred, d.clone(), zero());
        }
        if let (Some((a, b, true)), Some((c, d, true))) = (&l, &r) {
            if b == d {
                return new(pred, a.clone(), c.clone());
            }
            if a == c {
                return new(pred, d.clone(), b.clone());
            }
        }
        None
    }

    /// What a load from a constant global reads.
    fn load_constant(&self, i: InstId) -> Option<Constant> {
        let inst = self.f.inst(i);
        fold::load(self.module, self.layout, inst.args[0].as_const()?, &inst.ty)
    }

    /// The known bits of `v` at the instruction visited.
    fn known(&self, v: &Value) -> Known {
        match self.block.get(self.at.0 as usize).copied().flatten() {
            Some(block) => {
                let cx = Cx {
                    dt: &self.dt,
                    block,
                    branches: &self.branches,
                };
                known_at(self.f, v, 0, Some(&cx))
            }
            None => known(self.f, v, 0),
        }
    }

    /// [`Self::known`] of an integer or of every element of a vector of integers.
    fn known_e(&self, v: &Value) -> Known {
        match self.block.get(self.at.0 as usize).copied().flatten() {
            Some(block) => {
                let cx = Cx { dt: &self.dt, block, branches: &self.branches };
                known_elems(self.f, v, 0, Some(&cx))
            }
            None => known_elems(self.f, v, 0, None),
        }
    }

    /// The end of `visitAdd` and `visitSub`: `nsw` and `nuw` where it cannot wrap.
    /// `nsw` / `nuw` a multiplication is known not to need (LLVM's `willNotOverflowSignedMul`
    /// and `computeOverflowForUnsignedMul`, ranges from known bits).
    fn mul_no_wrap(&mut self, i: InstId, flags: Flags) -> Act {
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        let (l, r) = (self.known(&x), self.known(&y));
        let w = l.w;
        let mut nf = flags;
        if !nf.int.nsw {
            nf.int.nsw = sign_bits(self.f, &x, 0) + sign_bits(self.f, &y, 0) > w + 1;
        }
        if !nf.int.nuw {
            nf.int.nuw = (nf.int.nsw && l.sign_bit_zero() && r.sign_bit_zero()) || l.max().checked_mul(r.max()).is_some_and(|p| p <= ones(w));
        }
        if nf == flags {
            return Act::Nothing;
        }
        self.set_flags(i, nf);
        Act::Same
    }

    fn no_wrap(&mut self, i: InstId, add: bool, flags: Flags, l: &Known, r: &Known) -> Act {
        let w = l.w;
        let mut nf = flags;
        if !flags.int.nsw {
            let (x, y) = (self.arg(i, 0), self.arg(i, 1));
            nf.int.nsw = (sign_bits(self.f, &x, 0) > 1 && sign_bits(self.f, &y, 0) > 1) || {
                let (lmin, lmax) = (sign_extend(l.smin(), w), sign_extend(l.smax(), w));
                let (rmin, rmax) = (sign_extend(r.smin(), w), sign_extend(r.smax(), w));
                // of 128 bits, what does not fit is what overflows
                let (lo, hi) = if add {
                    (lmin.checked_add(rmin), lmax.checked_add(rmax))
                } else {
                    (lmin.checked_sub(rmax), lmax.checked_sub(rmin))
                };
                let (smin, smax) = (i128::MIN >> (128 - w), i128::MAX >> (128 - w));
                matches!((lo, hi), (Some(lo), Some(hi)) if lo >= smin && hi <= smax)
            };
        }
        if !flags.int.nuw {
            nf.int.nuw = if add {
                // computeConstantRange: an `abs` of no poison is at most INT_MIN
                let (x, y) = (self.arg(i, 0), self.arg(i, 1));
                let bound = |v: &Value, k: &Known| match v {
                    Value::Inst(d) if abs_of(self.f, *d) == Some(false) => k.max().min(1u128 << (w - 1)),
                    _ => k.max(),
                };
                bound(&x, l).checked_add(bound(&y, r)).is_some_and(|m| m <= ones(w))
            } else {
                // computeOverflowForUnsignedSub: a dominating condition, then the ranges
                let (x, y) = (self.arg(i, 0), self.arg(i, 1));
                match self.implied_by_dom(IPred::Uge, &x, &y) {
                    Some(c) => c,
                    None => l.min() >= r.max(),
                }
            };
        }
        if nf == flags {
            return Act::Nothing;
        }
        self.set_flags(i, nf);
        // the users of an add recurrence's phi
        if add {
            for k in 0..2 {
                if let Value::Inst(p) = self.arg(i, k)
                    && matches!(self.f.inst(p).op, Op::Phi { .. })
                    && self.f.inst(p).args.len() == 2
                    && self.f.inst(p).args.contains(&Value::Inst(i))
                {
                    self.push_users(p);
                    break;
                }
            }
        }
        Act::Same
    }

    /// Two shifts of constants the same way: `shl (shl X, C1), C2` of an inner shift of one use
    /// that shift made `shl X, C1+C2` (`canEvaluateShifted`; 0 past the width); else
    /// `X op (C1+C2)` new, the flags both had (`reassociateShiftAmtsOfTwoSameDirectionShifts`), and
    /// of `ashr`s past the width `ashr X, w-1`.
    fn shift_of_shift(&mut self, i: InstId, op: BinOp, flags: Flags, w: u32) -> Option<Act> {
        let (_, c2) = int_of(&self.arg(i, 1))?;
        let (iop, ifl, d) = self.bin_of(&self.arg(i, 0))?;
        if iop != op {
            return None;
        }
        let (_, c1) = int_of(&self.arg(d, 1))?;
        if c1 >= u128::from(w) || c2 >= u128::from(w) {
            return None;
        }
        let sum = c1 + c2;
        let x = self.arg(d, 0);
        let ty = Type::Int(w);
        if op == BinOp::Shl && self.users[d.0 as usize].len() == 1 {
            if sum >= u128::from(w) {
                return Some(self.replace(i, Value::Const(Constant::int(w, 0))));
            }
            self.replace_operand(d, 1, Value::Const(Constant::int(w, sum)));
            let mut nf = ifl;
            nf.int.nuw = false;
            nf.int.nsw = false;
            self.f.inst_mut(d).op = Op::Bin(BinOp::Shl, nf);
            return Some(self.replace(i, Value::Inst(d)));
        }
        let amount = if sum < u128::from(w) {
            sum
        } else if op == BinOp::AShr {
            u128::from(w - 1)
        } else {
            return None;
        };
        let mut nf = Flags::default();
        if sum < u128::from(w) {
            nf.int.nuw = flags.int.nuw && ifl.int.nuw;
            nf.int.nsw = flags.int.nsw && ifl.int.nsw;
            nf.int.exact = flags.int.exact && ifl.int.exact;
        }
        Some(Act::New(Box::new(Inst { op: Op::Bin(op, nf), ty, args: vec![x, Value::Const(Constant::int(w, amount))], name: None })))
    }

    /// `commonShiftTransforms`' last fold: `lshr` / `ashr` of a `llvm.ucmp` / `llvm.scmp` of one
    /// use by its width less one is its "less than" compare zero / sign extended.
    fn shift_of_cmp(&mut self, i: InstId, op: BinOp, w: u32) -> Option<Act> {
        if op == BinOp::Shl || splat_of(&self.arg(i, 1)).map(|(_, c)| c) != Some(u128::from(w - 1)) {
            return None;
        }
        let d = self.arg(i, 0).as_inst()?;
        let inst = self.f.inst(d);
        if self.users[d.0 as usize].len() != 1 || !matches!(inst.op, Op::Call(_)) {
            return None;
        }
        let Some(Constant { kind: ConstKind::Global(callee), .. }) = inst.args[0].as_const() else { return None };
        let pred = if callee.starts_with("llvm.scmp.") {
            IPred::Slt
        } else if callee.starts_with("llvm.ucmp.") {
            IPred::Ult
        } else {
            return None;
        };
        let (a, b) = (inst.args[1].clone(), inst.args[2].clone());
        let cty = select::bool_of(&self.f.value_type(&a));
        self.at = i;
        let cmp = self.build(Op::ICmp(pred, false), cty, vec![a, b], "");
        let ext = if op == BinOp::LShr { CastOp::ZExt } else { CastOp::SExt };
        let ty = self.f.inst(i).ty.clone();
        Some(Act::New(Box::new(Inst { op: Op::Cast(ext, Flags::default()), ty, args: vec![cmp], name: None })))
    }

    /// LLVM's `setShiftFlags`.
    fn shift_flags(
        &mut self,
        i: InstId,
        op: BinOp,
        flags: Flags,
        x: &Value,
        y: &Value,
        w: u32,
    ) -> Act {
        let mut nf = flags;
        if op == BinOp::Shl {
            if flags.int.nuw && flags.int.nsw {
                return Act::Nothing;
            }
        } else {
            if flags.int.exact {
                return Act::Nothing;
            }
            if let Some((BinOp::Shl, _, d)) = self.bin_of(x)
                && self.arg(d, 1) == *y
            {
                nf.int.exact = true;
                self.set_flags(i, nf);
                return Act::Same;
            }
        }
        let cnt = self.known_e(y);
        let max = u32::try_from(cnt.max()).unwrap_or(u32::MAX).min(w - 1);
        let k = self.known_e(x);
        if op == BinOp::Shl {
            if !flags.int.nuw && max <= k.leading_zeros() {
                nf.int.nuw = true;
            }
            if !flags.int.nsw && (max < k.sign_bits() || max < sign_bits_elems(self.f, x, 0)) {
                nf.int.nsw = true;
            }
        } else {
            nf.int.exact = max <= k.trailing_zeros();
        }
        if nf == flags {
            return Act::Nothing;
        }
        self.set_flags(i, nf);
        Act::Same
    }

    /// `isEliminableCastPair` of an integer and a pointer, with the data layout: `inttoptr
    /// (ptrtoint P)` is P when the integer holds the pointer (and the address space is the same),
    /// `ptrtoint (inttoptr X)` is X when the integer types are the same and the pointer holds it.
    fn int_ptr_pair(&mut self, i: InstId) -> Option<Act> {
        let Op::Cast(second, _) = self.f.inst(i).op else { return None };
        let d = self.arg(i, 0).as_inst()?;
        let Op::Cast(first, _) = self.f.inst(d).op else { return None };
        let src = self.arg(d, 0);
        let (st, mt, dt) = (self.f.value_type(&src), self.f.inst(d).ty.clone(), self.f.inst(i).ty.clone());
        if st != dt {
            return None;
        }
        let ok = match (first, second) {
            (CastOp::PtrToInt, CastOp::IntToPtr) => mt.int_bits()? >= self.layout.bits(&st).ok()?,
            (CastOp::IntToPtr, CastOp::PtrToInt) => st.int_bits()? <= self.layout.bits(&mt).ok()?,
            _ => false,
        };
        ok.then(|| self.replace(i, src))
    }

    /// LLVM's `getLogBase2` of a vector constant: of each element a power of two, its log.
    fn log2_elems(&self, c: &Value, ty: &Type) -> Option<Value> {
        let k = c.as_const()?;
        let Type::Vector { elem, .. } = ty else { return None };
        let w = elem.int_bits()?;
        let log = |e: &Constant| int_of(&Value::Const(e.clone())).filter(|(_, v)| v.is_power_of_two()).map(|(_, v)| Constant::int(w, u128::from(v.trailing_zeros())));
        let kind = match &k.kind {
            crate::ir::ConstKind::Splat(e) => crate::ir::ConstKind::Splat(Box::new(log(e)?)),
            crate::ir::ConstKind::Aggregate(es) => crate::ir::ConstKind::Aggregate(es.iter().map(log).collect::<Option<Vec<_>>>()?),
            _ => return None,
        };
        Some(Value::Const(Constant { ty: ty.clone(), kind }.canonical()))
    }

    /// `commonIDivTransforms`: `(X / C1) / C2` as `X / (C1*C2)` when the product does not
    /// overflow (signed of `sdiv`s).
    fn div_of_div(&mut self, op: BinOp, x: &Value, c2: u128, w: u32) -> Option<Act> {
        let (iop, _, d) = self.bin_of(x)?;
        if iop != op {
            return None;
        }
        let (_, c1) = int_of(&self.arg(d, 1))?;
        let product = if op == BinOp::SDiv {
            let p = crate::ir::sign_extend(c1, w).checked_mul(crate::ir::sign_extend(c2, w))?;
            let half = 1i128 << (w - 1);
            if w < 128 && (p < -half || p >= half) {
                return None;
            }
            truncate(p as u128, w)
        } else {
            let p = c1.checked_mul(c2)?;
            if w < 128 && p >> w != 0 {
                return None;
            }
            p
        };
        let a = self.arg(d, 0);
        Some(Act::New(Box::new(Inst { op: Op::Bin(op, Flags::default()), ty: Type::Int(w), args: vec![a, Value::Const(Constant::int(w, product))], name: None })))
    }

    /// `commonIDivTransforms`: `X / (select C, 1, Y)` as `select C, X, X / Y` (and the arms the
    /// other way), the select of one use and `Y` a constant other than 0 (and -1 of `sdiv`).
    fn div_by_select_one(&mut self, i: InstId, op: BinOp, flags: Flags, x: &Value, y: &Value, w: u32) -> Option<Act> {
        let s = y.as_inst()?;
        if !matches!(self.f.inst(s).op, Op::Select(_)) || self.users[s.0 as usize].len() != 1 {
            return None;
        }
        let (c, t, e) = (self.arg(s, 0), self.arg(s, 1), self.arg(s, 2));
        let is_one = |v: &Value| int_of(v).is_some_and(|(_, k)| k == 1);
        let safe = |v: &Value| int_of(v).is_some_and(|(_, k)| k != 0 && (op == BinOp::UDiv || k != ones(w)));
        let (one_true, d) = if is_one(&t) && safe(&e) {
            (true, e)
        } else if is_one(&e) && safe(&t) {
            (false, t)
        } else {
            return None;
        };
        let mut nf = Flags::default();
        nf.int.exact = flags.int.exact;
        self.at = i;
        let div = self.build(Op::Bin(op, nf), Type::Int(w), vec![x.clone(), d], "");
        let (a, b) = if one_true { (x.clone(), div) } else { (div, x.clone()) };
        Some(Act::New(Box::new(Inst { op: Op::Select(Default::default()), ty: Type::Int(w), args: vec![c, a, b], name: None })))
    }

    /// `ConstantFoldCompareInstOperands` of `ptrtoint @g` (as wide as a pointer) against 0: the
    /// address of a global or a function (not `extern_weak`, in address space 0) is not null.
    fn global_address_vs_zero(&self, pred: IPred, x: &Value, y: &Value) -> Option<bool> {
        let (w, z) = int_of(y)?;
        if z != 0 {
            return None;
        }
        let Constant { kind: ConstKind::Expr(e), .. } = x.as_const()? else { return None };
        let crate::ir::ConstExpr::Cast { op: CastOp::PtrToInt, v } = &**e else { return None };
        let ConstKind::Global(name) = &v.kind else { return None };
        if v.ty != Type::Ptr(0) || self.layout.bits(&v.ty).ok()? != w {
            return None;
        }
        let weak = |l: &Option<String>| l.as_deref() == Some("extern_weak");
        let known = match self.module.function(name) {
            Some(f) => !weak(&f.linkage),
            None => self.module.globals.iter().find(|g| g.name == *name).is_some_and(|g| !weak(&g.linkage)),
        };
        if !known {
            return None;
        }
        // the address is unsigned greater than 0
        match pred {
            IPred::Eq | IPred::Ult | IPred::Ule => Some(false),
            IPred::Ne | IPred::Ugt | IPred::Uge => Some(true),
            _ => None,
        }
    }

    /// LLVM's `canonicalizeICmpBool`: a compare of booleans as their logic (`eq` `~(A ^ B)`, `ne`
    /// `A ^ B`, `ult` `~A & B`, `slt` `A & ~B`, `ule` `~A | B`, `sle` `A | ~B`, the others the
    /// operands swapped).
    fn icmp_bool(&mut self, i: InstId, pred: IPred, x: Value, y: Value) -> Act {
        let ty = self.f.value_type(&x);
        let ones = konst_of(&ty, 1);
        self.at = i;
        let not = |s: &mut Self, v: Value| s.build(Op::Bin(BinOp::Xor, Flags::default()), ty.clone(), vec![v, ones.clone()], "");
        let new = |op: BinOp, a: Value, b: Value| Act::New(Box::new(Inst { op: Op::Bin(op, Flags::default()), ty: ty.clone(), args: vec![a, b], name: None }));
        let (a, b) = match pred {
            IPred::Ugt | IPred::Sgt | IPred::Uge | IPred::Sge => (y, x),
            _ => (x, y),
        };
        match pred {
            IPred::Eq => {
                let v = self.build(Op::Bin(BinOp::Xor, Flags::default()), ty.clone(), vec![a, b], "");
                new(BinOp::Xor, v, ones.clone())
            }
            IPred::Ne => new(BinOp::Xor, a, b),
            IPred::Ult | IPred::Ugt => {
                let na = not(self, a);
                new(BinOp::And, na, b)
            }
            IPred::Slt | IPred::Sgt => {
                let nb = not(self, b);
                new(BinOp::And, a, nb)
            }
            IPred::Ule | IPred::Uge => {
                let na = not(self, a);
                new(BinOp::Or, na, b)
            }
            IPred::Sle | IPred::Sge => {
                let nb = not(self, b);
                new(BinOp::Or, a, nb)
            }
        }
    }

    /// `visitZExt` of a `trunc`: `zext (trunc A)` as a mask of `A`'s low bits (`A & mask` of
    /// `A`'s type, then extended or truncated to the result's).
    fn zext_of_trunc(&mut self, i: InstId) -> Option<Act> {
        let t = self.arg(i, 0).as_inst()?;
        if !matches!(self.f.inst(t).op, Op::Cast(CastOp::Trunc, _)) {
            return None;
        }
        let a = self.arg(t, 0);
        let (Type::Int(sw), Type::Int(mw), Type::Int(dw)) = (self.f.value_type(&a), self.f.inst(t).ty.clone(), self.f.inst(i).ty.clone()) else {
            return None;
        };
        let ty = Type::Int(dw);
        self.at = i;
        let and = |s: &mut Self, x: Value, w: u32, name: &str| {
            let m = Value::Const(Constant::int(w, truncate(u128::MAX, mw)));
            s.build(Op::Bin(BinOp::And, Flags::default()), Type::Int(w), vec![x, m], name)
        };
        let new = |op, args| Some(Act::New(Box::new(Inst { op, ty: ty.clone(), args, name: None })));
        match sw.cmp(&dw) {
            core::cmp::Ordering::Less => {
                let name = format!("{}.mask", self.f.inst(t).name.clone().unwrap_or_default());
                let x = and(self, a, sw, &name);
                new(Op::Cast(CastOp::ZExt, Flags::default()), vec![x])
            }
            core::cmp::Ordering::Equal => new(Op::Bin(BinOp::And, Flags::default()), vec![a, Value::Const(Constant::int(dw, truncate(u128::MAX, mw)))]),
            core::cmp::Ordering::Greater => {
                let x = self.build(Op::Cast(CastOp::Trunc, Flags::default()), ty.clone(), vec![a], "");
                new(Op::Bin(BinOp::And, Flags::default()), vec![x, Value::Const(Constant::int(dw, truncate(u128::MAX, mw)))])
            }
        }
    }

    /// `visitZExt` and `visitSExt`: of what is not negative, a `zext nneg`.
    fn ext(&mut self, i: InstId, op: CastOp, flags: Flags) -> Act {
        if let Some(v) = simplify(&self.query(i), i) {
            return self.replace(i, v);
        }
        let us = &self.users[i.0 as usize];
        if us.len() == 1 && matches!(self.f.inst(us[0]).op, Op::Cast(CastOp::Trunc, _)) {
            return Act::Nothing;
        }
        if op == CastOp::ZExt
            && let Some(a) = self.zext_evaluated(i)
        {
            return a;
        }
        if op == CastOp::ZExt
            && let Some(a) = self.zext_of_trunc(i)
        {
            return a;
        }
        if let Some(a) = self.ext_sign(i, op) {
            return a;
        }
        let src = self.arg(i, 0);
        if src.as_const().is_some() || flags.nneg {
            return Act::Nothing;
        }
        let k = self.known(&src);
        if k.w < 2 || !k.sign_bit_zero() {
            if op == CastOp::SExt
                && let Some(a) = self.sext_evaluated(i)
            {
                return a;
            }
            return Act::Nothing;
        }
        let nf = Flags {
            nneg: true,
            ..Flags::default()
        };
        if op == CastOp::ZExt {
            if let Op::Cast(_, f) = &mut self.f.inst_mut(i).op {
                f.nneg = true;
            }
            return Act::Same;
        }
        let ty = self.f.inst(i).ty.clone();
        Act::New(Box::new(Inst {
            op: Op::Cast(CastOp::ZExt, nf),
            ty,
            args: vec![src],
            name: None,
        }))
    }

    /// `foldICmpEquality`'s `A & P2 == P2` as `A & P2 != 0` (and the inverse);
    /// `(icmp eq/ne (and (add/sub/xor X, P2), P2), P2)` as `(icmp eq/ne (and X, P2), 0)`, and of
    /// `0` as of `P2`, the `and` of one use: `P2` a constant power of 2 (or zero).
    fn icmp_and_offset_pow2(&mut self, i: InstId, pred: IPred, x: &Value, y: &Value) -> Option<Act> {
        if !matches!(pred, IPred::Eq | IPred::Ne) {
            return None;
        }
        let ty = self.f.value_type(x);
        int_width(&ty)?;
        // A & P2 ==/!= P2 --> A & P2 !=/== 0, P2 a power of 2 (not zero)
        for (and, p2) in [(x, y), (y, x)] {
            if splat_of(p2).is_some_and(|(_, c)| c.is_power_of_two())
                && let Some((BinOp::And, _, d)) = self.bin_of(and)
                && (self.arg(d, 0) == *p2 || self.arg(d, 1) == *p2)
            {
                return Some(Act::New(Box::new(Inst { op: Op::ICmp(pred.inverse(), false), ty: self.f.inst(i).ty.clone(), args: vec![and.clone(), konst_of(&ty, 0)], name: None })));
            }
        }
        // the and's operands: the power of 2 and the other's other operand
        let split = |s: &Self, and: &Value| -> Option<(Value, Value)> {
            let (BinOp::And, _, d) = s.bin_of(and)? else { return None };
            if s.users[d.0 as usize].len() != 1 {
                return None;
            }
            for (a, m) in [(s.arg(d, 0), s.arg(d, 1)), (s.arg(d, 1), s.arg(d, 0))] {
                if splat_of(&a).is_none_or(|(_, c)| c & c.wrapping_sub(1) != 0) {
                    continue;
                }
                let Some((op, _, e)) = s.bin_of(&m) else { continue };
                let (l, r) = (s.arg(e, 0), s.arg(e, 1));
                let b = match op {
                    BinOp::Add | BinOp::Xor if r == a => l,
                    BinOp::Add | BinOp::Xor if l == a => r,
                    BinOp::Sub if r == a => l,
                    _ => continue,
                };
                return Some((a, b));
            }
            None
        };
        let (a, b, is_zero) = if let Some((a, b)) = split(self, x).filter(|(a, _)| a == y) {
            (a, b, false)
        } else if let Some((a, b)) = split(self, y).filter(|(a, _)| a == x) {
            (a, b, false)
        } else if splat_of(y).is_some_and(|(_, c)| c == 0)
            && let Some((a, b)) = split(self, x)
        {
            (a, b, true)
        } else {
            return None;
        };
        let and = self.build(Op::Bin(BinOp::And, Flags::default()), ty.clone(), vec![b, a.clone()], "");
        let rhs = if is_zero { a } else { konst_of(&ty, 0) };
        Some(Act::New(Box::new(Inst { op: Op::ICmp(pred, false), ty: self.f.inst(i).ty.clone(), args: vec![and, rhs], name: None })))
    }

    /// The end of LLVM's `foldAddWithConstant`: `add (zext (xor X, SMIN)), sext SMIN` a `sext`;
    /// `(X ^ signmask) + C` as `X + (signmask ^ C)`; `(X ^ C2) + C` as `(C2 + C) - X` when `X`
    /// has no bits but `C2`'s, as shifts when it is a sign extension in the register.
    fn add_xor_const(&mut self, x: Value, w: u32, c: u128) -> Option<Act> {
        let ty = self.f.value_type(&x);
        let konst = |v: u128| konst_of(&ty, v);
        let new = |op: BinOp, a: Value, b: Value| Act::New(Box::new(Inst { op: Op::Bin(op, Flags::default()), ty: ty.clone(), args: vec![a, b], name: None }));
        let d = x.as_inst()?;
        if let Op::Cast(CastOp::ZExt, _) = self.f.inst(d).op
            && let Some((BinOp::Xor, _, e)) = self.bin_of(&self.arg(d, 0))
            && let Some((nw, c2)) = splat_of(&self.arg(e, 1))
            && c2 == 1u128 << (nw - 1)
            && truncate(sign_extend(c2, nw) as u128, w) == c
        {
            let a = self.arg(e, 0);
            return Some(Act::New(Box::new(Inst { op: Op::Cast(CastOp::SExt, Flags::default()), ty: ty.clone(), args: vec![a], name: None })));
        }
        let Some((BinOp::Xor, _, d)) = self.bin_of(&x) else { return None };
        let (_, c2) = splat_of(&self.arg(d, 1))?;
        let a = self.arg(d, 0);
        if c2 == 1u128 << (w - 1) {
            return Some(new(BinOp::Add, a, konst(c2 ^ c)));
        }
        let known = self.known_e(&a);
        if (c2 | known.zero) & ones(w) == ones(w) {
            return Some(new(BinOp::Sub, konst(c2.wrapping_add(c)), a));
        }
        if self.users[d.0 as usize].len() == 1 && c2 == truncate(c.wrapping_neg(), w) {
            let log = |v: u128| 127 - v.leading_zeros();
            let sh = if c.is_power_of_two() {
                w - log(c) - 1
            } else if c2.is_power_of_two() {
                w - log(c2) - 1
            } else {
                0
            };
            let high = truncate(ones(w) << (w - sh).min(127), w);
            if sh != 0 && known.zero & high == high {
                let amount = konst(u128::from(sh));
                let shl = self.build(Op::Bin(BinOp::Shl, Flags::default()), ty.clone(), vec![a, amount.clone()], "sext");
                return Some(new(BinOp::AShr, shl, amount));
            }
        }
        None
    }

    /// LLVM's `foldICmpUsingKnownBits` (without `SimplifyDemandedBits` of the operands).
    fn icmp_known(&mut self, i: InstId, pred: IPred, x: &Value, y: &Value) -> Option<Act> {
        let Type::Int(w) = self.f.value_type(x) else {
            return None;
        };
        if w > 128 {
            return None;
        }
        // SimplifyDemandedBits of the operands: of the left, the bits the compare looks at
        let mask = match int_of(y) {
            Some((_, c)) => {
                let (smin, smax) = (1u128 << (w - 1), ones(w) >> 1);
                let sign_test = match pred {
                    IPred::Slt | IPred::Sge => c == 0,
                    IPred::Sle | IPred::Sgt => c == ones(w),
                    IPred::Ugt | IPred::Ule => c == smax,
                    IPred::Uge | IPred::Ult => c == smin,
                    _ => false,
                };
                if sign_test {
                    smin
                } else {
                    match pred {
                        IPred::Ugt => truncate(ones(w) << c.trailing_ones().min(w).min(127), w),
                        IPred::Ult => truncate(ones(w) << c.trailing_zeros().min(w).min(127), w),
                        _ => ones(w),
                    }
                }
            }
            None => ones(w),
        };
        if self.demanded_cmp(i, mask, w) {
            return Some(Act::Same);
        }
        // not by the dominating conditions (getWithoutDomCondCache): what a signed compare
        // becomes then other passes may not undo
        let (l, r) = (known(self.f, x, 0), known(self.f, y, 0));
        let new = |p: IPred, a: Value, b: Value| {
            Some(Act::New(Box::new(Inst {
                op: Op::ICmp(p, false),
                ty: Type::I1,
                args: vec![a, b],
                name: None,
            })))
        };
        let konst = |v: u128| Value::Const(Constant::int(w, truncate(v, w)));
        if x.as_const().is_none() && l.is_constant() {
            return new(pred, konst(l.one), y.clone());
        }
        if y.as_const().is_none() && r.is_constant() {
            return new(pred, x.clone(), konst(r.one));
        }
        if let Some(b) = compare(pred, &l, &r) {
            return Some(self.replace(i, Value::Const(Constant::bool(b))));
        }
        let signed = pred.is_signed();
        // the bounds as i128: of 128 bits, only the samesign part below
        if w < 128
            && let Some(a) = self.icmp_bounds(pred, x, y, &l, &r, w)
        {
            return Some(a);
        }
        let same_sign =
            (l.sign_bit_zero() && r.sign_bit_zero()) || (l.sign_bit_one() && r.sign_bit_one());
        let Op::ICmp(_, samesign) = self.f.inst(i).op else {
            return None;
        };
        let unsigned = matches!(pred, IPred::Ugt | IPred::Uge | IPred::Ult | IPred::Ule);
        if same_sign && (signed || (unsigned && !samesign)) {
            let p = match pred {
                IPred::Sgt => IPred::Ugt,
                IPred::Sge => IPred::Uge,
                IPred::Slt => IPred::Ult,
                IPred::Sle => IPred::Ule,
                p => p,
            };
            self.f.inst_mut(i).op = Op::ICmp(p, true);
            return Some(Act::Same);
        }
        None
    }

    /// `foldICmpUsingKnownBits` by the operands' bounds (of fewer than 128 bits).
    fn icmp_bounds(&mut self, pred: IPred, x: &Value, y: &Value, l: &Known, r: &Known, w: u32) -> Option<Act> {
        let new = |p: IPred, a: Value, b: Value| {
            Some(Act::New(Box::new(Inst {
                op: Op::ICmp(p, false),
                ty: Type::I1,
                args: vec![a, b],
                name: None,
            })))
        };
        let konst = |v: u128| Value::Const(Constant::int(w, truncate(v, w)));
        let signed = pred.is_signed();
        let s = |v: u128| if signed { sign_extend(v, w) } else { v as i128 };
        let (min0, max0) = if signed {
            (s(l.smin()), s(l.smax()))
        } else {
            (l.min() as i128, l.max() as i128)
        };
        let (min1, max1) = if signed {
            (s(r.smin()), s(r.smax()))
        } else {
            (r.min() as i128, r.max() as i128)
        };
        let c = int_of(y).map(|(_, c)| s(c));
        match pred {
            IPred::Ult | IPred::Slt => {
                if min1 == max0 {
                    return new(IPred::Ne, x.clone(), y.clone());
                }
                if let Some(c) = c {
                    if c == min0 + 1 {
                        return new(IPred::Eq, x.clone(), konst((c - 1) as u128));
                    }
                    if pred == IPred::Ult && l.trailing_zeros() >= ceil_log2(c as u128) {
                        return new(IPred::Eq, x.clone(), konst(0));
                    }
                }
            }
            IPred::Ugt | IPred::Sgt => {
                if max1 == min0 {
                    return new(IPred::Ne, x.clone(), y.clone());
                }
                if let Some(c) = c {
                    if c == max0 - 1 {
                        return new(IPred::Eq, x.clone(), konst((c + 1) as u128));
                    }
                    if pred == IPred::Ugt && l.trailing_zeros() >= 128 - (c as u128).leading_zeros()
                    {
                        return new(IPred::Ne, x.clone(), konst(0));
                    }
                }
            }
            IPred::Sge | IPred::Uge if min1 == max0 => return new(IPred::Eq, x.clone(), y.clone()),
            IPred::Sle | IPred::Ule if max1 == min0 => return new(IPred::Eq, x.clone(), y.clone()),
            _ => {}
        }
        None
    }

    /// LLVM's `canFreelyInvertAllUsersOf`.
    fn freely_invertible(&self, i: InstId) -> bool {
        let me = Value::Inst(i);
        self.users_of(i).iter().all(|&u| {
            let inst = self.f.inst(u);
            match &inst.op {
                Op::Select(_) => {
                    inst.args[0] == me
                        && inst.args[1] != me
                        && inst.args[2] != me
                        && !self.logical(u)
                }
                Op::CondBr(..) => true,
                Op::Bin(BinOp::Xor, _) => int_of(&inst.args[1]).is_some_and(|(w, c)| c == ones(w)),
                _ => false,
            }
        })
    }

    /// `select a, b, false` or `select a, true, b` (an `i1` one).
    fn logical(&self, s: InstId) -> bool {
        let inst = self.f.inst(s);
        inst.ty == Type::I1
            && (int_of(&inst.args[2]).is_some_and(|(_, c)| c == 0)
                || int_of(&inst.args[1]).is_some_and(|(_, c)| c == 1))
    }

    /// LLVM's `freelyInvertAllUsersOf`.
    fn invert_users(&mut self, i: InstId) {
        let mut seen = Vec::new();
        for u in self.users_of(i) {
            if seen.contains(&u) {
                continue;
            }
            seen.push(u);
            match self.f.inst(u).op.clone() {
                Op::Select(_) => self.f.inst_mut(u).args.swap(1, 2),
                Op::CondBr(t, e) => self.f.inst_mut(u).op = Op::CondBr(e, t),
                _ => {
                    self.replace(u, Value::Inst(i));
                    self.add(u);
                }
            }
        }
    }

    fn cond_br(&mut self, i: InstId) -> Act {
        let Op::CondBr(t, e) = self.f.inst(i).op else {
            return Act::Nothing;
        };
        let cond = self.arg(i, 0);
        // br (not X), T, F -> br X, F, T
        if let Some((BinOp::Xor, _, d)) = self.bin_of(&cond)
            && int_of(&self.arg(d, 1)).is_some_and(|(w, c)| c == ones(w))
            && self.arg(d, 0).as_const().is_none()
        {
            self.f.inst_mut(i).op = Op::CondBr(e, t);
            let x = self.arg(d, 0);
            self.replace_operand(i, 0, x);
            return Act::Same;
        }
        if cond.as_const().is_none() && t == e {
            self.replace_operand(i, 0, Value::Const(Constant::bool(false)));
            return Act::Same;
        }
        // the condition's uses the edges dominate are known
        if let Some(c) = cond.as_inst()
            && t != e
        {
            let b = self.block[i.0 as usize].unwrap();
            for u in self.users_of(c) {
                if u == i || self.dead[u.0 as usize] || matches!(self.f.inst(u).op, Op::Phi { .. })
                {
                    continue;
                }
                let Some(ub) = self.block[u.0 as usize] else {
                    continue;
                };
                let known = if self.edge_dominates(b, t, ub) {
                    true
                } else if self.edge_dominates(b, e, ub) {
                    false
                } else {
                    continue;
                };
                if let Some(k) = self.f.inst(u).args.iter().position(|a| *a == cond) {
                    self.replace_operand(u, k, Value::Const(Constant::bool(known)));
                    self.add(u);
                }
            }
        }
        // DC.registerBranch
        let b = self.block[i.0 as usize].unwrap();
        self.branches.register(self.f, b, i);
        Act::Nothing
    }

    /// Whether the edge `src` to `dst` dominates `ub`.
    fn edge_dominates(&self, src: BlockId, dst: BlockId, ub: BlockId) -> bool {
        if !self.dt.dominates(dst, ub) {
            return false;
        }
        let preds = self.dt.preds(dst);
        let mut seen = false;
        for &p in preds {
            if p == src {
                if seen {
                    return false;
                }
                seen = true;
            } else if !self.dt.dominates(dst, p) {
                return false;
            }
        }
        true
    }
}

/// The ceiling of log2 of `c` (0 for 0 and 1).
fn ceil_log2(c: u128) -> u32 {
    if c <= 1 {
        0
    } else {
        128 - (c - 1).leading_zeros()
    }
}

/// What the known bits say of `l pred r` (LLVM's `ICmpInst::compare` of `KnownBits`).
fn compare(pred: IPred, l: &Known, r: &Known) -> Option<bool> {
    let w = l.w;
    let s = |v: u128| sign_extend(v, w);
    let eq = || {
        if (l.zero & r.one) | (l.one & r.zero) != 0 {
            Some(false)
        } else if l.is_constant() && r.is_constant() {
            Some(true)
        } else {
            None
        }
    };
    let ugt = |a: &Known, b: &Known| {
        if a.min() > b.max() {
            Some(true)
        } else if a.max() <= b.min() {
            Some(false)
        } else {
            None
        }
    };
    let uge = |a: &Known, b: &Known| {
        if a.min() >= b.max() {
            Some(true)
        } else if a.max() < b.min() {
            Some(false)
        } else {
            None
        }
    };
    let sgt = |a: &Known, b: &Known| {
        if s(a.smin()) > s(b.smax()) {
            Some(true)
        } else if s(a.smax()) <= s(b.smin()) {
            Some(false)
        } else {
            None
        }
    };
    let sge = |a: &Known, b: &Known| {
        if s(a.smin()) >= s(b.smax()) {
            Some(true)
        } else if s(a.smax()) < s(b.smin()) {
            Some(false)
        } else {
            None
        }
    };
    match pred {
        IPred::Eq => eq(),
        IPred::Ne => eq().map(|b| !b),
        IPred::Ugt => ugt(l, r),
        IPred::Uge => uge(l, r),
        IPred::Ult => ugt(r, l),
        IPred::Ule => uge(r, l),
        IPred::Sgt => sgt(l, r),
        IPred::Sge => sge(l, r),
        IPred::Slt => sgt(r, l),
        IPred::Sle => sge(r, l),
    }
}

/// Whether a store, call or the like.
fn writes(inst: &Inst) -> bool {
    match &inst.op {
        Op::Load {
            volatile, atomic, ..
        } => *volatile || atomic.is_some(),
        Op::Store { .. }
        | Op::Call(_)
        | Op::Invoke { .. }
        | Op::AtomicRmw { .. }
        | Op::CmpXchg { .. }
        | Op::Fence(_)
        | Op::VaArg => true,
        _ => false,
    }
}

fn drop_poison_flags(mut f: Flags) -> Flags {
    f.int.nuw = false;
    f.int.nsw = false;
    f.int.exact = false;
    f.int.disjoint = false;
    f
}

/// LLVM's `maintainNoSignedWrap`: `B op C` of constants does not overflow, signed.
fn keeps_nsw(op: BinOp, flags: Flags, b: &Value, c: &Value) -> bool {
    if !flags.int.nsw {
        return false;
    }
    let (Some((w, x)), Some((_, y))) = (int_of(b), int_of(c)) else {
        return false;
    };
    let (x, y) = (sign_extend(x, w), sign_extend(y, w));
    let r = match op {
        BinOp::Add => x.checked_add(y),
        BinOp::Sub => x.checked_sub(y),
        BinOp::Mul => x.checked_mul(y),
        _ => None,
    };
    r.is_some_and(|r| sign_extend(truncate(r as u128, w), w) == r)
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn arithmetic() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/arith.ll"),
            include_str!("../../tests/opt/instcombine/arith.expected.ll"),
        );
    }

    #[test]
    fn compares() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/cmp.ll"),
            include_str!("../../tests/opt/instcombine/cmp.expected.ll"),
        );
    }

    #[test]
    fn known_bits() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/known.ll"),
            include_str!("../../tests/opt/instcombine/known.expected.ll"),
        );
    }

    #[test]
    fn memory_and_masks() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/memory.ll"),
            include_str!("../../tests/opt/instcombine/memory.expected.ll"),
        );
    }

    #[test]
    fn sinking_and_branches() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/sink.ll"),
            include_str!("../../tests/opt/instcombine/sink.expected.ll"),
        );
    }

    #[test]
    fn getelementptr() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/gep.ll"),
            include_str!("../../tests/opt/instcombine/gep.expected.ll"),
        );
    }

    #[test]
    fn min_max() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/minmax.ll"),
            include_str!("../../tests/opt/instcombine/minmax.expected.ll"),
        );
    }

    #[test]
    fn dominating_conditions() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/dom.ll"),
            include_str!("../../tests/opt/instcombine/dom.expected.ll"),
        );
    }

    #[test]
    fn alloca_copied_from_constant() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/alloca.ll"),
            include_str!("../../tests/opt/instcombine/alloca.expected.ll"),
        );
    }

    #[test]
    fn vectors() {
        check("instcombine", include_str!("../../tests/opt/instcombine/vector.ll"), include_str!("../../tests/opt/instcombine/vector.expected.ll"));
    }

    #[test]
    fn valid_results() {
        check("instcombine", include_str!("../../tests/opt/instcombine/validity.ll"), include_str!("../../tests/opt/instcombine/validity.expected.ll"));
    }

    #[test]
    fn add_of_xor_constants() {
        check("instcombine", include_str!("../../tests/opt/instcombine/addxor.ll"), include_str!("../../tests/opt/instcombine/addxor.expected.ll"));
    }

    #[test]
    fn alloca_copied_from_constant_byval() {
        check("instcombine", include_str!("../../tests/opt/instcombine/byvalcopy.ll"), include_str!("../../tests/opt/instcombine/byvalcopy.expected.ll"));
    }

    #[test]
    fn folds() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/folds.ll"),
            include_str!("../../tests/opt/instcombine/folds.expected.ll"),
        );
    }

    #[test]
    fn ranges() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/ranges.ll"),
            include_str!("../../tests/opt/instcombine/ranges.expected.ll"),
        );
    }

    #[test]
    fn truncation() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/trunc.ll"),
            include_str!("../../tests/opt/instcombine/trunc.expected.ll"),
        );
    }

    #[test]
    fn libcalls() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/libcall.ll"),
            include_str!("../../tests/opt/instcombine/libcall.expected.ll"),
        );
    }

    #[test]
    fn allocation_sites_by_allocsize_only() {
        check("instcombine", include_str!("../../tests/opt/instcombine/allocsite.ll"), include_str!("../../tests/opt/instcombine/allocsite.expected.ll"));
    }

    #[test]
    fn strcat() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/strcat.ll"),
            include_str!("../../tests/opt/instcombine/strcat.expected.ll"),
        );
    }

    #[test]
    fn bcmp_and_constant_allocas() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/bcmp.ll"),
            include_str!("../../tests/opt/instcombine/bcmp.expected.ll"),
        );
    }

    #[test]
    fn samesign_without_dominating_conditions() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/samesign.ll"),
            include_str!("../../tests/opt/instcombine/samesign.expected.ll"),
        );
    }

    #[test]
    fn fortified_libcalls() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/fortify.ll"),
            include_str!("../../tests/opt/instcombine/fortify.expected.ll"),
        );
    }

    #[test]
    fn fp_min_max() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/fpminmax.ll"),
            include_str!("../../tests/opt/instcombine/fpminmax.expected.ll"),
        );
    }

    #[test]
    fn add_equality() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/addeq.ll"),
            include_str!("../../tests/opt/instcombine/addeq.expected.ll"),
        );
    }

    #[test]
    fn three_way_compares() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/threeway.ll"),
            include_str!("../../tests/opt/instcombine/threeway.expected.ll"),
        );
    }

    #[test]
    fn signum() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/signum.ll"),
            include_str!("../../tests/opt/instcombine/signum.expected.ll"),
        );
    }

    #[test]
    fn bool_masks() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/boolmask.ll"),
            include_str!("../../tests/opt/instcombine/boolmask.expected.ll"),
        );
    }

    #[test]
    fn remainders() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/rem.ll"),
            include_str!("../../tests/opt/instcombine/rem.expected.ll"),
        );
    }

    #[test]
    fn negation() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/fneg.ll"),
            include_str!("../../tests/opt/instcombine/fneg.expected.ll"),
        );
    }

    #[test]
    fn stack() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/stack.ll"),
            include_str!("../../tests/opt/instcombine/stack.expected.ll"),
        );
    }

    #[test]
    fn mem_transfer() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/memcpy.ll"),
            include_str!("../../tests/opt/instcombine/memcpy.expected.ll"),
        );
    }

    #[test]
    fn narrow() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/narrow.ll"),
            include_str!("../../tests/opt/instcombine/narrow.expected.ll"),
        );
    }

    #[test]
    fn implied() {
        check(
            "instcombine",
            include_str!("../../tests/opt/instcombine/implied.ll"),
            include_str!("../../tests/opt/instcombine/implied.expected.ll"),
        );
    }

    #[test]
    fn global_addresses_not_null() {
        check("instcombine", include_str!("../../tests/opt/instcombine/globaddr.ll"), include_str!("../../tests/opt/instcombine/globaddr.expected.ll"));
    }

    #[test]
    fn vector_math() {
        check("instcombine", include_str!("../../tests/opt/instcombine/vecmath.ll"), include_str!("../../tests/opt/instcombine/vecmath.expected.ll"));
    }

    #[test]
    fn selects_of_booleans_and_pointer_casts() {
        check("instcombine", include_str!("../../tests/opt/instcombine/boolsel.ll"), include_str!("../../tests/opt/instcombine/boolsel.expected.ll"));
    }

    #[test]
    fn divisions_of_divisions() {
        check("instcombine", include_str!("../../tests/opt/instcombine/divdiv.ll"), include_str!("../../tests/opt/instcombine/divdiv.expected.ll"));
    }

    #[test]
    fn vector_elements() {
        check("instcombine", include_str!("../../tests/opt/instcombine/vecelts.ll"), include_str!("../../tests/opt/instcombine/vecelts.expected.ll"));
    }

    #[test]
    fn compares_of_subtractions() {
        check("instcombine", include_str!("../../tests/opt/instcombine/icmpsub.ll"), include_str!("../../tests/opt/instcombine/icmpsub.expected.ll"));
    }

    #[test]
    fn shifts_of_shifts() {
        check("instcombine", include_str!("../../tests/opt/instcombine/shiftshift.ll"), include_str!("../../tests/opt/instcombine/shiftshift.expected.ll"));
    }

    #[test]
    fn booleans_and_zext_of_trunc() {
        check("instcombine", include_str!("../../tests/opt/instcombine/boolzext.ll"), include_str!("../../tests/opt/instcombine/boolzext.expected.ll"));
    }

    #[test]
    fn not_into_a_catchswitch() {
        check("instcombine", include_str!("../../tests/opt/instcombine/catchswitch.ll"), include_str!("../../tests/opt/instcombine/catchswitch.expected.ll"));
    }

    #[test]
    fn shift_of_three_way_compare() {
        check("instcombine", include_str!("../../tests/opt/instcombine/shiftcmp.ll"), include_str!("../../tests/opt/instcombine/shiftcmp.expected.ll"));
    }
}
