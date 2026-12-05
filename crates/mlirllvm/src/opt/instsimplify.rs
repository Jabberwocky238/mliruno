//! `instsimplify` (LLVM's `InstSimplifyPass`): each instruction that simplifies
//! ([`super::simplify`]) is replaced by what it simplifies to, its users simplified again, until
//! none does; what is left unused and could go goes, and the operands that leaves unused.
//!
//! As LLVM: the blocks the entry reaches, depth first; an unused instruction is not simplified.

use alloc::vec;
use alloc::vec::Vec;

use super::dom::DomTree;
use super::simplify::{Query, removable, simplify};
use super::uses::Uses;
use super::{Context, FunctionPass};
use crate::ir::{BlockId, Function};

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

pub fn run(f: &mut Function) -> bool {
    let dt = DomTree::of(f);
    let order = depth_first(f);
    let mut uses = Uses::of(f);
    let mut changed = false;
    let mut todo: Option<Vec<bool>> = None;
    loop {
        let mut next = vec![false; f.insts.len()];
        let mut any = false;
        for &b in &order {
            let mut dead = Vec::new();
            let insts = f.block(b).insts.clone();
            for i in insts {
                if uses.is_dead(i) || todo.as_ref().is_some_and(|t| !t[i.0 as usize]) {
                    continue;
                }
                let unused = uses.unused(i);
                if unused && removable(f.inst(i)) {
                    dead.push(i);
                    changed = true;
                } else if !unused {
                    let q = Query { f, dt: &dt, at: i };
                    if let Some(v) = simplify(&q, i) {
                        for u in uses.users(i) {
                            next[u.0 as usize] = true;
                            any = true;
                        }
                        uses.replace(f, i, &v);
                        changed = true;
                        if removable(f.inst(i)) {
                            dead.push(i);
                        }
                    }
                }
            }
            uses.erase_recursively(f, dead);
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
    fn thread_over_select_and_phi() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/thread.ll"),
            include_str!("../../tests/opt/instsimplify/thread.expected.ll"),
        );
    }

    #[test]
    fn insert_what_is_extracted() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/aggregate.ll"),
            include_str!("../../tests/opt/instsimplify/aggregate.expected.ll"),
        );
    }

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
    fn undef_casts_and_freeze() {
        check("instsimplify", include_str!("../../tests/opt/instsimplify/undef.ll"), include_str!("../../tests/opt/instsimplify/undef.expected.ll"));
    }

    #[test]
    fn phis() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/phi.ll"),
            include_str!("../../tests/opt/instsimplify/phi.expected.ll"),
        );
    }

    #[test]
    fn libm_calls() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/libm.ll"),
            include_str!("../../tests/opt/instsimplify/libm.expected.ll"),
        );
    }

    #[test]
    fn intrinsic_calls() {
        check(
            "instsimplify",
            include_str!("../../tests/opt/instsimplify/intrinsics.ll"),
            include_str!("../../tests/opt/instsimplify/intrinsics.expected.ll"),
        );
    }

    #[test]
    fn compares_by_ranges() {
        check("instsimplify", include_str!("../../tests/opt/instsimplify/ranges.ll"), include_str!("../../tests/opt/instsimplify/ranges.expected.ll"));
    }
}
