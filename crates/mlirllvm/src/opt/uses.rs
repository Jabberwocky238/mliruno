//! Each instruction's users, kept as a pass replaces and removes instructions (LLVM's use
//! lists).

use alloc::vec;
use alloc::vec::Vec;

use super::simplify::removable;
use crate::ir::{BlockId, Function, InstId, Value};

pub struct Uses {
    /// Each instruction's users, once per operand; a removed user stays until looked at.
    users: Vec<Vec<InstId>>,
    dead: Vec<bool>,
    /// Each instruction's block when the uses were made (instructions do not move).
    block: Vec<Option<BlockId>>,
}

impl Uses {
    pub fn of(f: &Function) -> Uses {
        let mut users = vec![Vec::new(); f.insts.len()];
        let mut block = vec![None; f.insts.len()];
        for (b, i) in f.walk() {
            block[i.0 as usize] = Some(b);
            for a in &f.inst(i).args {
                if let Value::Inst(d) = a {
                    users[d.0 as usize].push(i);
                }
            }
        }
        Uses { users, dead: vec![false; f.insts.len()], block }
    }

    /// A new instruction `i`, in `b`: its operands gain it as a user.
    pub fn insert(&mut self, f: &Function, i: InstId, b: BlockId) {
        let n = f.insts.len();
        self.users.resize(n, Vec::new());
        self.dead.resize(n, false);
        self.block.resize(n, None);
        self.block[i.0 as usize] = Some(b);
        for a in &f.inst(i).args {
            if let Value::Inst(d) = a {
                self.users[d.0 as usize].push(i);
            }
        }
    }

    /// How many operands (left) are `i`.
    pub fn count(&self, i: InstId) -> usize {
        self.users[i.0 as usize].iter().filter(|u| !self.dead[u.0 as usize]).count()
    }

    pub fn is_dead(&self, i: InstId) -> bool {
        self.dead.get(i.0 as usize).copied().unwrap_or(false)
    }

    pub fn block(&self, i: InstId) -> Option<BlockId> {
        self.block[i.0 as usize]
    }

    /// Whether nothing (left) uses `i`.
    pub fn unused(&self, i: InstId) -> bool {
        self.users[i.0 as usize].iter().all(|u| self.dead[u.0 as usize])
    }

    /// The instructions (left) that use `i`, each once, in no order.
    pub fn users(&self, i: InstId) -> Vec<InstId> {
        let mut out: Vec<InstId> = self.users[i.0 as usize].iter().copied().filter(|u| !self.dead[u.0 as usize]).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Every use of `i` becomes `v` (LLVM's `replaceAllUsesWith`).
    pub fn replace(&mut self, f: &mut Function, i: InstId, v: &Value) -> usize {
        self.replace_if(f, i, v, |_, _| true)
    }

    /// The uses of `i` that `keep` says (the user, the operand's index) become `v`: how many.
    pub fn replace_if(&mut self, f: &mut Function, i: InstId, v: &Value, keep: impl Fn(InstId, usize) -> bool) -> usize {
        let users = core::mem::take(&mut self.users[i.0 as usize]);
        let (mut left, mut moved, mut n) = (Vec::new(), Vec::new(), 0);
        for u in users {
            if self.dead[u.0 as usize] || left.contains(&u) || moved.contains(&u) {
                continue;
            }
            let mut still = 0;
            for (k, a) in f.inst_mut(u).args.iter_mut().enumerate() {
                if *a == Value::Inst(i) {
                    if keep(u, k) {
                        *a = v.clone();
                        n += 1;
                        if let Value::Inst(d) = v {
                            self.users[d.0 as usize].push(u);
                        }
                    } else {
                        still += 1;
                    }
                }
            }
            for _ in 0..still {
                left.push(u);
            }
            moved.push(u);
        }
        self.users[i.0 as usize] = left;
        n
    }

    /// Removes `i` from its block.
    pub fn erase(&mut self, f: &mut Function, i: InstId) {
        if self.dead.len() <= i.0 as usize {
            self.users.resize(f.insts.len(), Vec::new());
            self.dead.resize(f.insts.len(), false);
            self.block.resize(f.insts.len(), None);
        }
        if core::mem::replace(&mut self.dead[i.0 as usize], true) {
            return;
        }
        if let Some(b) = self.block[i.0 as usize] {
            f.remove(b, i);
        }
    }

    /// Removes `dead` and what that leaves unused that could go (LLVM's
    /// `RecursivelyDeleteTriviallyDeadInstructions`).
    pub fn erase_recursively(&mut self, f: &mut Function, dead: Vec<InstId>) {
        let mut work = dead;
        while let Some(i) = work.pop() {
            if self.dead[i.0 as usize] {
                continue;
            }
            self.erase(f, i);
            for a in &f.inst(i).args {
                if let Value::Inst(d) = a
                    && !self.dead[d.0 as usize]
                    && self.unused(*d)
                    && removable(f.inst(*d))
                {
                    work.push(*d);
                }
            }
        }
    }
}
