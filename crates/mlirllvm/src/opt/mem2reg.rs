//! `mem2reg` (LLVM's `PromotePass` and `PromoteMemToReg`): the `alloca`s of the entry block
//! that only loads and stores of one type touch become SSA values, `phi`s where paths with
//! different stores meet.
//!
//! As LLVM does it, so that the result is `opt -passes=mem2reg`'s:
//!
//! - the allocas are taken in the entry block's order; one done early (no use left, one store
//!   that dominates its loads, or all in one block) leaves its place to the last;
//! - the others get `phi`s on the iterated dominance frontier of their stores, only where the
//!   variable is live, each named after the alloca and a version (`%x.0`, `%.0` for an unnamed
//!   one), put first in its block (so a later alloca's comes before an earlier one's);
//! - the loads and stores are renamed by a depth-first walk from the entry, the successors in
//!   order; a `phi` gets its incoming values in the order the walk comes to it;
//! - a `phi` that merges one value (and `undef`s, if that value dominates it and is never
//!   poison) is that value; a `phi` missing a predecessor the walk never came from gets
//!   `poison` for it. A load nothing was stored before is `undef`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use super::poison::Facts;
use super::{Context, FunctionPass};
use crate::ir::{BlockId, ConstKind, Constant, FastMath, Function, Inst, InstId, Op, Type, Value};

/// `-passes=mem2reg`
pub struct Mem2Reg;

impl FunctionPass for Mem2Reg {
    fn name(&self) -> &str {
        "mem2reg"
    }

    fn run(&self, f: &mut Function, _: &Context<'_>) -> bool {
        promote(f)
    }
}

/// Promotes what it can, until nothing in the entry block is promotable.
pub fn promote(f: &mut Function) -> bool {
    let mut changed = false;
    loop {
        let allocas = promotable(f);
        if allocas.is_empty() {
            return changed;
        }
        Promote::new(f, allocas).run();
        changed = true;
    }
}

/// Promotes `allocas` (each promotable), in that order (LLVM's `PromoteMemToReg` of a list).
pub(super) fn promote_these(f: &mut Function, allocas: Vec<InstId>) {
    Promote::new(f, allocas).run();
}

/// What reads or writes an alloca.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    Load,
    Store,
    /// `llvm.lifetime.start` / `.end`: dropped.
    Lifetime,
}

/// The users of each value that is an alloca of the entry block, in order.
fn alloca_users(f: &Function) -> BTreeMap<InstId, Vec<(InstId, usize)>> {
    let mut users: BTreeMap<InstId, Vec<(InstId, usize)>> = BTreeMap::new();
    let Some(entry) = f.entry() else { return users };
    for &i in &f.block(entry).insts {
        if matches!(f.inst(i).op, Op::Alloca { .. }) {
            users.insert(i, Vec::new());
        }
    }
    for (_, i) in f.walk() {
        for (k, a) in f.inst(i).args.iter().enumerate() {
            if let Value::Inst(a) = a
                && let Some(u) = users.get_mut(a)
            {
                u.push((i, k));
            }
        }
    }
    users
}

/// How `user` touches the alloca it reads as operand `k`, if it is one promotion allows.
fn use_of(f: &Function, user: InstId, k: usize) -> Option<Use> {
    let inst = f.inst(user);
    match &inst.op {
        Op::Load { volatile: false, .. } => Some(Use::Load),
        Op::Store { volatile: false, .. } if k == 1 => Some(Use::Store),
        Op::Call(_) if k > 0 => match &inst.args[0] {
            Value::Const(Constant { kind: ConstKind::Global(name), .. }) if name.starts_with("llvm.lifetime.") => Some(Use::Lifetime),
            _ => None,
        },
        _ => None,
    }
}

/// The promotable allocas of the entry block, in order (LLVM's `isAllocaPromotable`): every
/// user a load or a store into it, not volatile, all of one type; or a lifetime marker.
fn promotable(f: &Function) -> Vec<InstId> {
    let Some(entry) = f.entry() else { return Vec::new() };
    let users = alloca_users(f);
    let insts = &f.block(entry).insts;
    let mut out = Vec::new();
    for &a in &insts[..insts.len().saturating_sub(1)] {
        let Some(us) = users.get(&a) else { continue };
        let mut ty: Option<Type> = None;
        let ok = us.iter().all(|&(u, k)| {
            let t = match use_of(f, u, k) {
                Some(Use::Load) => f.inst(u).ty.clone(),
                Some(Use::Store) => f.value_type(&f.inst(u).args[0]),
                Some(Use::Lifetime) => return true,
                None => return false,
            };
            match &ty {
                None => {
                    ty = Some(t);
                    true
                }
                Some(e) => *e == t,
            }
        });
        if ok {
            out.push(a);
        }
    }
    out
}

struct Promote<'f> {
    f: &'f mut Function,
    dt: DomTree,
    /// Each instruction's block and place at the start.
    at: Vec<Option<(BlockId, u32)>>,
    erased: Vec<bool>,
    /// What an erased load (or `phi`, alloca) became.
    subst: BTreeMap<InstId, Value>,
    names: BTreeSet<String>,
    users: BTreeMap<InstId, Vec<(InstId, usize)>>,
    allocas: Vec<InstId>,
    /// The type each alloca's loads and stores have.
    types: BTreeMap<InstId, Type>,
    /// Each block's new `phi`s, first first.
    phis: BTreeMap<BlockId, Vec<InstId>>,
    phi_alloca: BTreeMap<InstId, InstId>,
    /// The new `phi`s in the order they were made.
    made: Vec<InstId>,
}

/// What `AnalyzeAlloca` finds of an alloca's live users.
struct Info {
    stores: Vec<InstId>,
    loads: Vec<InstId>,
    defining: Vec<BlockId>,
    using: Vec<BlockId>,
    one_block: bool,
    ty: Type,
}

impl<'f> Promote<'f> {
    fn new(f: &'f mut Function, allocas: Vec<InstId>) -> Promote<'f> {
        let dt = DomTree::of(f);
        let mut at = vec![None; f.insts.len()];
        for &b in &f.layout {
            for (k, &i) in f.block(b).insts.iter().enumerate() {
                at[i.0 as usize] = Some((b, k as u32));
            }
        }
        let erased = vec![false; f.insts.len()];
        let names = f.names();
        let users = alloca_users(f);
        Promote { f, dt, at, erased, subst: BTreeMap::new(), names, users, allocas, types: BTreeMap::new(), phis: BTreeMap::new(), phi_alloca: BTreeMap::new(), made: Vec::new() }
    }

    fn erase(&mut self, i: InstId) {
        self.erased[i.0 as usize] = true;
        if let Some(n) = &self.f.inst(i).name {
            self.names.remove(n);
        }
    }

    fn block_of(&self, i: InstId) -> BlockId {
        self.at[i.0 as usize].expect("an instruction in a block").0
    }

    fn pos(&self, i: InstId) -> u32 {
        self.at[i.0 as usize].expect("an instruction in a block").1
    }

    /// `v` with what erased values became.
    fn resolve(&self, v: &Value) -> Value {
        let mut v = v.clone();
        for _ in 0..=self.subst.len() {
            match &v {
                Value::Inst(i) if self.subst.contains_key(i) => v = self.subst[i].clone(),
                _ => return v,
            }
        }
        // a value stored from itself, in unreachable code
        Value::Const(Constant::poison(self.f.value_type(&v)))
    }

    fn live_users(&self, a: InstId) -> Vec<(InstId, Use)> {
        self.users[&a].iter().filter(|&&(u, _)| !self.erased[u.0 as usize]).map(|&(u, k)| (u, use_of(self.f, u, k).expect("a promotable use"))).collect()
    }

    fn run(mut self) {
        let mut k = 0;
        while k < self.allocas.len() {
            let a = self.allocas[k];
            for (u, how) in self.live_users(a) {
                if how == Use::Lifetime {
                    self.erase(u);
                }
            }
            let users = self.live_users(a);
            if users.is_empty() {
                self.erase(a);
                self.allocas.swap_remove(k);
                continue;
            }
            let mut info = self.analyze(&users);
            if info.stores.len() == 1 && self.single_store(&mut info) {
                self.erase(a);
                self.allocas.swap_remove(k);
                continue;
            }
            if info.one_block && self.single_block(&info) {
                self.erase(a);
                self.allocas.swap_remove(k);
                continue;
            }
            self.place_phis(a, &info);
            self.types.insert(a, info.ty);
            k += 1;
        }
        if !self.allocas.is_empty() {
            self.rename();
            for a in self.allocas.clone() {
                self.erase(a);
                self.subst.insert(a, Value::Const(Constant::poison(Type::Ptr(0))));
            }
        }
        self.place_new_phis();
        self.materialize();
        self.simplify_phis();
        self.fill_phis();
    }

    fn analyze(&self, users: &[(InstId, Use)]) -> Info {
        let (mut stores, mut loads, mut defining, mut using) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut ty = None;
        let first = self.block_of(users[0].0);
        let mut one_block = true;
        for &(u, how) in users {
            let b = self.block_of(u);
            one_block &= b == first;
            let t = if how == Use::Store {
                stores.push(u);
                defining.push(b);
                self.f.value_type(&self.f.inst(u).args[0])
            } else {
                loads.push(u);
                using.push(b);
                self.f.inst(u).ty.clone()
            };
            ty.get_or_insert(t);
        }
        Info { stores, loads, defining, using, one_block, ty: ty.unwrap_or(Type::Void) }
    }

    /// LLVM's `rewriteSingleStoreAlloca`: the loads the one store dominates read what it
    /// stored (any load does when what it stored is never poison and no instruction).
    fn single_store(&mut self, info: &mut Info) -> bool {
        let store = info.stores[0];
        let repl = self.resolve(&self.f.inst(store).args[0]);
        let require = match &repl {
            Value::Inst(_) => true,
            v => !Facts::new(self.f, &self.dt).not_poison(v, None),
        };
        let sb = self.block_of(store);
        info.using.clear();
        for &l in &info.loads.clone() {
            if require {
                let lb = self.block_of(l);
                if lb == sb {
                    if self.pos(store) > self.pos(l) {
                        info.using.push(sb);
                        continue;
                    }
                } else if !self.dt.dominates(sb, lb) {
                    info.using.push(lb);
                    continue;
                }
            }
            let v = if repl == Value::Inst(l) { Value::Const(Constant::poison(self.f.inst(l).ty.clone())) } else { repl.clone() };
            self.subst.insert(l, v);
            self.erase(l);
        }
        if !info.using.is_empty() {
            return false;
        }
        self.erase(store);
        true
    }

    /// LLVM's `promoteSingleBlockAlloca`: each load reads the nearest store before it, `undef`
    /// if there is none at all; not done if a load comes before the first store.
    fn single_block(&mut self, info: &Info) -> bool {
        let mut stores: Vec<(u32, InstId)> = info.stores.iter().filter(|&&s| !self.erased[s.0 as usize]).map(|&s| (self.pos(s), s)).collect();
        stores.sort_unstable();
        for &l in &info.loads {
            if self.erased[l.0 as usize] {
                continue;
            }
            let p = self.pos(l);
            let before = stores.partition_point(|&(q, _)| q < p);
            let v = if before == 0 {
                if !stores.is_empty() {
                    return false;
                }
                Value::Const(Constant::undef(self.f.inst(l).ty.clone()))
            } else {
                self.resolve(&self.f.inst(stores[before - 1].1).args[0])
            };
            let v = if v == Value::Inst(l) { Value::Const(Constant::poison(self.f.inst(l).ty.clone())) } else { v };
            self.subst.insert(l, v);
            self.erase(l);
        }
        for (_, s) in stores {
            self.erase(s);
        }
        true
    }

    /// The blocks the variable is live into (LLVM's `ComputeLiveInBlocks`), and a `phi` in
    /// each of them on the iterated dominance frontier of its stores (`QueuePhiNode`).
    fn place_phis(&mut self, a: InstId, info: &Info) {
        let defs: BTreeSet<BlockId> = info.defining.iter().copied().collect();
        let mut work: Vec<BlockId> = Vec::new();
        for &b in &info.using {
            // a block that stores before it loads is not live-in
            if defs.contains(&b) {
                let first = self.f.block(b).insts.iter().copied().filter(|&i| !self.erased[i.0 as usize]).find_map(|i| match &self.f.inst(i).op {
                    Op::Store { .. } if self.f.inst(i).args[1] == Value::Inst(a) => Some(Use::Store),
                    Op::Load { .. } if self.f.inst(i).args[0] == Value::Inst(a) => Some(Use::Load),
                    _ => None,
                });
                if first == Some(Use::Store) {
                    continue;
                }
            }
            work.push(b);
        }
        let mut live = BTreeSet::new();
        while let Some(b) = work.pop() {
            if !live.insert(b) {
                continue;
            }
            for &p in self.dt.preds(b) {
                if !defs.contains(&p) {
                    work.push(p);
                }
            }
        }
        let mut blocks = self.dt.idf(&defs, &live);
        blocks.sort_unstable();
        let base = self.f.inst(a).name.clone().unwrap_or_default();
        for (version, b) in blocks.into_iter().enumerate() {
            let name = self.f.unique_name(&alloc::format!("{base}.{version}"), &mut self.names);
            let phi = self.f.new_inst(Inst { op: Op::Phi { blocks: Vec::new(), fmf: FastMath::default() }, ty: info.ty.clone(), args: Vec::new(), name: Some(name) });
            self.erased.push(false);
            self.at.push(None);
            self.phis.entry(b).or_default().insert(0, phi);
            self.phi_alloca.insert(phi, a);
            self.made.push(phi);
        }
    }

    /// LLVM's `RenamePass`, from the entry: each load is what the walk last stored, each `phi`
    /// gets what reaches it from the block the walk came from.
    fn rename(&mut self) {
        let lookup: BTreeMap<InstId, usize> = self.allocas.iter().enumerate().map(|(k, &a)| (a, k)).collect();
        let start: Vec<Value> = self.allocas.iter().map(|a| Value::Const(Constant::undef(self.types[a].clone()))).collect();
        let Some(entry) = self.f.entry() else { return };
        let mut visited = vec![false; self.f.blocks.len()];
        let mut work: Vec<(BlockId, Option<BlockId>, Vec<Value>)> = vec![(entry, None, start)];
        while let Some((b, pred, mut incoming)) = work.pop() {
            if let (Some(pred), Some(phis)) = (pred, self.phis.get(&b)) {
                let edges = self.f.successors(pred).iter().filter(|&&s| s == b).count();
                for &phi in phis {
                    let ai = lookup[&self.phi_alloca[&phi]];
                    let v = incoming[ai].clone();
                    let inst = self.f.inst_mut(phi);
                    for _ in 0..edges {
                        inst.args.push(v.clone());
                        if let Op::Phi { blocks, .. } = &mut inst.op {
                            blocks.push(pred);
                        }
                    }
                    incoming[ai] = Value::Inst(phi);
                }
            }
            if visited[b.0 as usize] {
                continue;
            }
            visited[b.0 as usize] = true;
            let insts = self.f.block(b).insts.clone();
            for &i in &insts[..insts.len().saturating_sub(1)] {
                if self.erased[i.0 as usize] {
                    continue;
                }
                let inst = self.f.inst(i);
                match inst.op {
                    Op::Load { .. } => {
                        if let Value::Inst(p) = inst.args[0]
                            && let Some(&ai) = lookup.get(&p)
                        {
                            self.subst.insert(i, incoming[ai].clone());
                            self.erase(i);
                        }
                    }
                    Op::Store { .. } => {
                        if let Value::Inst(p) = inst.args[1]
                            && let Some(&ai) = lookup.get(&p)
                        {
                            incoming[ai] = inst.args[0].clone();
                            self.erase(i);
                        }
                    }
                    _ => {}
                }
            }
            let mut seen = BTreeSet::new();
            for s in self.f.successors(b).into_iter().rev() {
                if seen.insert(s) {
                    work.push((s, Some(b), incoming.clone()));
                }
            }
        }
    }

    /// The new `phi`s first in their blocks.
    fn place_new_phis(&mut self) {
        for (&b, phis) in &self.phis {
            let mut insts = phis.clone();
            insts.extend_from_slice(&self.f.block(b).insts);
            self.f.block_mut(b).insts = insts;
        }
    }

    /// The function as promoted: the erased instructions gone, every operand what it became.
    fn materialize(&mut self) {
        for k in 0..self.f.layout.len() {
            let b = self.f.layout[k];
            let erased = &self.erased;
            self.f.block_mut(b).insts.retain(|&i| !erased[i.0 as usize]);
        }
        let live: Vec<InstId> = self.f.walk().map(|(_, i)| i).collect();
        for i in live {
            let args: Vec<Value> = self.f.inst(i).args.iter().map(|a| self.resolve(a)).collect();
            self.f.inst_mut(i).args = args;
        }
    }

    /// The new `phi`s that merge one value, replaced by it (LLVM's `simplifyPHINode`), until
    /// none is left to.
    fn simplify_phis(&mut self) {
        loop {
            let mut repl: BTreeMap<InstId, Value> = BTreeMap::new();
            {
                let facts = Facts::new(self.f, &self.dt);
                for &phi in &self.made {
                    if self.erased[phi.0 as usize] {
                        continue;
                    }
                    let inst = self.f.inst(phi);
                    let resolve = |v: &Value| -> Value {
                        let mut v = v.clone();
                        while let Value::Inst(i) = &v
                            && let Some(r) = repl.get(i)
                        {
                            v = r.clone();
                        }
                        v
                    };
                    let (mut common, mut undef, mut poison) = (None, false, false);
                    let mut differ = false;
                    for a in &inst.args {
                        let a = resolve(a);
                        if a == Value::Inst(phi) {
                            continue;
                        }
                        match &a {
                            Value::Const(Constant { kind: ConstKind::Poison, .. }) => poison = true,
                            Value::Const(Constant { kind: ConstKind::Undef, .. }) => undef = true,
                            _ => match &common {
                                Some(c) if *c != a => {
                                    differ = true;
                                    break;
                                }
                                _ => common = Some(a),
                            },
                        }
                    }
                    if differ {
                        continue;
                    }
                    let v = match common {
                        None if undef => Value::Const(Constant::undef(inst.ty.clone())),
                        None => Value::Const(Constant::poison(inst.ty.clone())),
                        Some(c) => {
                            if undef || poison {
                                let dominates = match &c {
                                    Value::Inst(i) => facts.inst_dominates(*i, phi),
                                    _ => true,
                                };
                                if !dominates || undef && !facts.not_poison(&c, Some(phi)) {
                                    continue;
                                }
                            }
                            c
                        }
                    };
                    repl.insert(phi, v);
                }
            }
            if repl.is_empty() {
                return;
            }
            for (&phi, v) in &repl {
                let mut v = v.clone();
                while let Value::Inst(i) = &v
                    && let Some(r) = repl.get(i)
                {
                    v = r.clone();
                }
                self.subst.insert(phi, v);
                self.erase(phi);
            }
            for phis in self.phis.values_mut() {
                phis.retain(|p| !repl.contains_key(p));
            }
            self.materialize();
        }
    }

    /// `poison` from each predecessor the walk never came from, in block order (blocks the
    /// entry does not reach).
    fn fill_phis(&mut self) {
        let preds = self.f.predecessors();
        for (&b, phis) in &self.phis {
            let Some(&first) = phis.first() else { continue };
            let have = match &self.f.inst(first).op {
                Op::Phi { blocks, .. } => blocks.clone(),
                _ => continue,
            };
            let mut missing = preds[b.0 as usize].clone();
            missing.sort_unstable();
            for h in have {
                if let Ok(k) = missing.binary_search(&h) {
                    missing.remove(k);
                }
            }
            if missing.is_empty() {
                continue;
            }
            for &phi in phis {
                let inst = self.f.inst_mut(phi);
                for &p in &missing {
                    inst.args.push(Value::Const(Constant::poison(inst.ty.clone())));
                    if let Op::Phi { blocks, .. } = &mut inst.op {
                        blocks.push(p);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn named() {
        check("mem2reg", include_str!("../../tests/opt/mem2reg/named.ll"), include_str!("../../tests/opt/mem2reg/named.expected.ll"));
    }

    #[test]
    fn numbered() {
        check("mem2reg", include_str!("../../tests/opt/mem2reg/numbered.ll"), include_str!("../../tests/opt/mem2reg/numbered.expected.ll"));
    }

    #[test]
    fn fast_paths() {
        check("mem2reg", include_str!("../../tests/opt/mem2reg/fast.ll"), include_str!("../../tests/opt/mem2reg/fast.expected.ll"));
    }

    #[test]
    fn undef() {
        check("mem2reg", include_str!("../../tests/opt/mem2reg/undef.ll"), include_str!("../../tests/opt/mem2reg/undef.expected.ll"));
    }
}
