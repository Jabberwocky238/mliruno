//! `instsimplify` (LLVM's `InstSimplifyPass`): each instruction that simplifies
//! ([`super::simplify`]) is replaced by what it simplifies to, its users simplified again, until
//! none does; what is left unused and could go goes, and the operands that leaves unused.
//!
//! As LLVM: the blocks the entry reaches, depth first; an unused instruction is not simplified.

use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use super::simplify::{Query, removable, simplify, uses};
use super::{Context, FunctionPass};
use crate::ir::{BlockId, Function, InstId, Value};

pub struct InstSimplify;

impl FunctionPass for InstSimplify {
    fn name(&self) -> &str {
        "instsimplify"
    }

    fn run(&self, f: &mut Function, _: &Context<'_>) -> bool {
        run(f)
    }
}

/// The blocks the entry reaches, depth first in successor order (LLVM's `depth_first`).
fn depth_first(f: &Function) -> Vec<BlockId> {
    let mut out = Vec::new();
    let Some(entry) = f.entry() else { return out };
    let mut seen = vec![false; f.blocks.len()];
    let mut stack: Vec<(BlockId, Vec<BlockId>)> = vec![(entry, f.successors(entry))];
    seen[entry.0 as usize] = true;
    out.push(entry);
    while let Some((_, succs)) = stack.last_mut() {
        if succs.is_empty() {
            stack.pop();
            continue;
        }
        let s = succs.remove(0);
        if !seen[s.0 as usize] {
            seen[s.0 as usize] = true;
            out.push(s);
            let next = f.successors(s);
            stack.push((s, next));
        }
    }
    out
}

/// A function's instructions' users, kept as instructions are replaced and removed.
struct Uses {
    users: Vec<Vec<InstId>>,
    dead: Vec<bool>,
}

impl Uses {
    fn unused(&self, i: InstId) -> bool {
        self.users[i.0 as usize]
            .iter()
            .all(|u| self.dead[u.0 as usize])
    }

    /// Every use of `i` becomes `v`.
    fn replace(&mut self, f: &mut Function, i: InstId, v: &Value) {
        let users = core::mem::take(&mut self.users[i.0 as usize]);
        for &u in &users {
            for a in &mut f.inst_mut(u).args {
                if *a == Value::Inst(i) {
                    *a = v.clone();
                }
            }
        }
        if let Value::Inst(d) = v {
            self.users[d.0 as usize].extend(users);
        }
    }

    /// Removes `dead` and what that leaves unused that could go (LLVM's
    /// `RecursivelyDeleteTriviallyDeadInstructions`).
    fn remove(&mut self, f: &mut Function, block: &[Option<BlockId>], dead: Vec<InstId>) {
        let mut work = dead;
        while let Some(i) = work.pop() {
            if self.dead[i.0 as usize] {
                continue;
            }
            self.dead[i.0 as usize] = true;
            if let Some(b) = block[i.0 as usize] {
                f.remove(b, i);
            }
            let args = core::mem::take(&mut f.inst_mut(i).args);
            for a in &args {
                if let Value::Inst(d) = a
                    && !self.dead[d.0 as usize]
                    && self.unused(*d)
                    && removable(f.inst(*d))
                {
                    work.push(*d);
                }
            }
            f.inst_mut(i).args = args;
        }
    }
}

pub fn run(f: &mut Function) -> bool {
    let dt = DomTree::of(f);
    let order = depth_first(f);
    let mut block = vec![None; f.insts.len()];
    for (b, i) in f.walk() {
        block[i.0 as usize] = Some(b);
    }
    let mut uses = Uses {
        users: uses(f),
        dead: vec![false; f.insts.len()],
    };
    let mut changed = false;
    let mut todo: Option<Vec<bool>> = None;
    loop {
        let mut next = vec![false; f.insts.len()];
        let mut any = false;
        for &b in &order {
            let mut dead = Vec::new();
            let insts = f.block(b).insts.clone();
            for i in insts {
                if uses.dead[i.0 as usize] || todo.as_ref().is_some_and(|t| !t[i.0 as usize]) {
                    continue;
                }
                let unused = uses.unused(i);
                if unused && removable(f.inst(i)) {
                    dead.push(i);
                    changed = true;
                } else if !unused {
                    let q = Query { f, dt: &dt, at: i };
                    if let Some(v) = simplify(&q, i) {
                        for &u in &uses.users[i.0 as usize] {
                            if !uses.dead[u.0 as usize] {
                                next[u.0 as usize] = true;
                                any = true;
                            }
                        }
                        uses.replace(f, i, &v);
                        changed = true;
                        if removable(f.inst(i)) {
                            dead.push(i);
                        }
                    }
                }
            }
            uses.remove(f, &block, dead);
        }
        if !any {
            return changed;
        }
        todo = Some(next);
    }
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn arithmetic() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/arith.ll"),
            include_str!("../../tests/opt/instsimplify/arith.expected.ll"),
        );
    }

    #[test]
    fn compares_selects_casts() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/cmp.ll"),
            include_str!("../../tests/opt/instsimplify/cmp.expected.ll"),
        );
    }

    #[test]
    fn constants() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/fold.ll"),
            include_str!("../../tests/opt/instsimplify/fold.expected.ll"),
        );
    }

    #[test]
    fn phis() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/phi.ll"),
            include_str!("../../tests/opt/instsimplify/phi.expected.ll"),
        );
    }
}
