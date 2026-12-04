//! LLVM's `sinkRegion` of one loop: an instruction of the loop used only after it (through the
//! exits' LCSSA `phi`s) is computed in each exit instead (`<name>.le`), its operands from the
//! loop through new LCSSA `phi`s; one that is dead goes. A `getelementptr` the loads and
//! stores of its block fold as an addressing mode (`isFoldableInLoop`) is copied out and kept.
//!
//! Not (yet): exits whose `phi` takes other values too (`splitPredecessorsOfLoopExit`), calls,
//! loads of a loop that writes memory.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::super::dom::DomTree;
use super::super::loops::{Loop, Loops};
use super::super::simplify::removable;
use super::may_write;
use crate::codegen::Layout;
use crate::ir::{BlockId, ConstKind, Constant, Function, Inst, InstId, Module, Op, Type, Value};

/// What `isLegalAddressingMode` of the target is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Target {
    AArch64,
    X86,
    Other,
}

impl Target {
    pub(super) fn of(module: &Module) -> Target {
        let t = module.triple.as_deref().unwrap_or("");
        if t.starts_with("aarch64") || t.starts_with("arm64") {
            Target::AArch64
        } else if t.starts_with("x86_64") || t.starts_with("i686") || t.starts_with("i386") {
            Target::X86
        } else {
            Target::Other
        }
    }
}

/// An address `base global + base register + offset + scale * index` (LLVM's `AddrMode`).
struct AddrMode {
    global: bool,
    base: bool,
    offset: i64,
    scale: i64,
}

/// The target's `isLegalAddressingMode` for an access of `bytes` (0: not a power of two).
fn legal(target: Target, am: &AddrMode, bytes: u64) -> bool {
    match target {
        Target::AArch64 => {
            if am.global || (am.base && am.offset != 0 && am.scale != 0) {
                return false;
            }
            let (mut base, mut scale) = (am.base, am.scale);
            if scale != 0 && !base {
                match scale {
                    1 => (base, scale) = (true, 0),
                    2 => (base, scale) = (true, 1),
                    _ => return false,
                }
            }
            if !base {
                return false;
            }
            let off = am.offset;
            if off != 0 && scale != 0 {
                return false;
            }
            if scale == 0 {
                if (-256..256).contains(&off) {
                    return true;
                }
                let n = bytes as i64;
                return n != 0
                    && off > 0
                    && off / n < (1 << 12)
                    && (off >> n.trailing_zeros()) << n.trailing_zeros() == off;
            }
            scale == 1 || (scale > 0 && scale as u64 == bytes)
        }
        Target::X86 => {
            // the small code model, position independent (as on Darwin): a global with nothing
            // added only
            if i32::try_from(am.offset).is_err() {
                return false;
            }
            if am.global && (am.offset != 0 || am.scale > 1) {
                return false;
            }
            match am.scale {
                0 | 1 | 2 | 4 | 8 => true,
                3 | 5 | 9 => !am.base,
                _ => false,
            }
        }
        Target::Other => !am.global && am.offset == 0 && (am.scale == 0 || am.scale == 1),
    }
}

/// Whether the `getelementptr` `i` costs nothing (LLVM's `getGEPCost` is `TCC_Free`), its one
/// user, a load or store, the access.
fn gep_free(
    f: &Function,
    module: &Module,
    layout: &Layout,
    target: Target,
    i: InstId,
    users: &[InstId],
) -> bool {
    let inst = f.inst(i);
    let Op::Gep { elem, .. } = &inst.op else {
        return false;
    };
    let global = match &inst.args[0] {
        Value::Const(Constant {
            kind: ConstKind::Global(n),
            ..
        }) => {
            // a reference through the GOT is no base
            if target == Target::X86
                && let Some(g) = module.globals.iter().find(|g| g.name == *n)
                && !matches!(g.linkage.as_deref(), Some("private" | "internal"))
                && !g.prefix.iter().any(|p| p == "dso_local")
            {
                return false;
            }
            true
        }
        _ => false,
    };
    if inst.args.len() == 1 {
        return !global;
    }
    let mut am = AddrMode {
        global,
        base: !global,
        offset: 0,
        scale: 0,
    };
    let mut cur = elem.clone();
    for (k, a) in inst.args[1..].iter().enumerate() {
        let (stride, next) = if k == 0 {
            (layout.size(&cur), cur.clone())
        } else {
            match &cur {
                Type::Struct { .. } | Type::Named(_) => {
                    let Some(c) = a.as_const().and_then(|c| c.as_signed()) else {
                        return false;
                    };
                    let Ok((off, t)) = layout.offset(&cur, &[0, c as i64]) else {
                        return false;
                    };
                    am.offset = am.offset.wrapping_add(off);
                    cur = t;
                    continue;
                }
                Type::Array(_, e) => (layout.size(e), (**e).clone()),
                Type::Vector {
                    scalable: false,
                    elem: e,
                    ..
                } => (layout.size(e), (**e).clone()),
                _ => return false,
            }
        };
        let Ok(stride) = stride else { return false };
        match a.as_const().and_then(|c| c.as_signed()) {
            Some(c) => {
                am.offset = am
                    .offset
                    .wrapping_add((c as i64).wrapping_mul(stride as i64))
            }
            None => {
                if am.scale != 0 {
                    return false;
                }
                am.scale = stride as i64;
            }
        }
        cur = next;
    }
    // the access: the one user's, a load's or store's, else the type indexed to
    let distinct: BTreeSet<InstId> = users.iter().copied().collect();
    let access = match distinct.iter().next().map(|&u| f.inst(u)) {
        Some(u) if distinct.len() == 1 => match &u.op {
            Op::Load { .. } => u.ty.clone(),
            Op::Store { .. } => f.value_type(&u.args[0]),
            _ => cur,
        },
        _ => cur,
    };
    let bits = u64::from(layout.bits(&access).unwrap_or(0));
    let bytes = if bits.is_power_of_two() { bits / 8 } else { 0 };
    legal(target, &am, bytes)
}

/// Whether LLVM's `canSinkOrHoistInst` takes it, the part of it there is.
fn kind_ok(inst: &Inst, writes: bool) -> bool {
    match &inst.op {
        Op::Bin(..)
        | Op::FNeg(_)
        | Op::Cast(..)
        | Op::Select(_)
        | Op::Gep { .. }
        | Op::ICmp(..)
        | Op::FCmp(..)
        | Op::InsertElement
        | Op::ExtractElement
        | Op::ShuffleVector(_)
        | Op::ExtractValue(_)
        | Op::InsertValue(_)
        | Op::Freeze => true,
        Op::Load {
            volatile: false,
            atomic: None,
            ..
        } => !writes,
        _ => false,
    }
}

/// The loop's blocks in the order of a walk of the dominator tree, parents first (LLVM's
/// `collectChildrenInLoop`), children in the blocks' order.
fn dom_order(dt: &DomTree, l: &Loop) -> Vec<BlockId> {
    let mut out = vec![l.header];
    let mut k = 0;
    while k < out.len() {
        let b = out[k];
        k += 1;
        let children: Vec<BlockId> = l
            .blocks
            .iter()
            .copied()
            .filter(|&c| c != l.header && dt.idom(c) == Some(b))
            .collect();
        // depth first: the children right after their parent
        for (n, c) in children.into_iter().enumerate() {
            out.insert(k + n, c);
        }
    }
    out
}

pub(super) struct Sinker<'a> {
    pub(super) module: &'a Module,
    pub(super) layout: &'a Layout,
    pub(super) target: Target,
}

impl Sinker<'_> {
    /// LLVM's `sinkRegion` of loop `k`.
    pub(super) fn run(&self, f: &mut Function, dt: &DomTree, loops: &Loops, k: usize) -> bool {
        let l = &loops.all[k];
        let mut at: Vec<Option<BlockId>> = vec![None; f.insts.len()];
        let mut users: Vec<Vec<InstId>> = vec![Vec::new(); f.insts.len()];
        for (b, u) in f.walk().collect::<Vec<_>>() {
            at[u.0 as usize] = Some(b);
            for a in &f.inst(u).args {
                if let Value::Inst(d) = a {
                    users[d.0 as usize].push(u);
                }
            }
        }
        let writes = l
            .blocks
            .iter()
            .any(|&b| f.block(b).insts.iter().any(|&i| may_write(self.module, f, i)));
        let inside =
            |at: &[Option<BlockId>], u: InstId| at[u.0 as usize].is_some_and(|b| l.contains(b));
        let mut names: Option<BTreeSet<String>> = None;
        let mut changed = false;
        for b in dom_order(dt, l).into_iter().rev() {
            if loops.loop_of(b) != Some(k) {
                continue;
            }
            for i in f.block(b).insts.clone().into_iter().rev() {
                let inst = f.inst(i);
                if users[i.0 as usize].is_empty() && !inst.op.is_terminator() && removable(inst) {
                    self.erase(f, &mut users, &mut at, &mut names, b, i);
                    changed = true;
                    continue;
                }
                if !kind_ok(inst, writes) {
                    continue;
                }
                // isNotUsedOrFoldableInLoop
                let us = &users[i.0 as usize];
                let in_loop: Vec<InstId> = us.iter().copied().filter(|&u| inside(&at, u)).collect();
                let foldable = !in_loop.is_empty()
                    && matches!(inst.op, Op::Gep { .. })
                    && in_loop.iter().all(|&u| {
                        at[u.0 as usize] == Some(b)
                            && matches!(f.inst(u).op, Op::Load { .. } | Op::Store { .. })
                    })
                    && gep_free(f, self.module, self.layout, self.target, i, us);
                if !in_loop.is_empty() && !foldable {
                    continue;
                }
                // the exits' phis, each trivially replaceable
                let mut outside: Vec<InstId> = Vec::new();
                for &u in us {
                    if !inside(&at, u) && !outside.contains(&u) {
                        outside.push(u);
                    }
                }
                if outside.is_empty()
                    || !outside.iter().all(|&u| {
                        f.is_phi(u) && f.inst(u).args.iter().all(|a| *a == Value::Inst(i))
                    })
                {
                    continue;
                }
                let mut copies: Vec<(BlockId, InstId)> = Vec::new();
                for pn in outside {
                    let x = at[pn.0 as usize].expect("in a block");
                    let new = match copies.iter().find(|(e, _)| *e == x) {
                        Some(&(_, n)) => n,
                        None => {
                            let n = self.copy(f, loops, &mut users, &mut at, &mut names, i, x, pn);
                            copies.push((x, n));
                            n
                        }
                    };
                    // the phi's uses take the copy
                    f.replace_all_uses(&Value::Inst(pn), &Value::Inst(new));
                    let moved = core::mem::take(&mut users[pn.0 as usize]);
                    users[new.0 as usize].extend(moved);
                    self.erase(f, &mut users, &mut at, &mut names, x, pn);
                }
                if in_loop.is_empty() {
                    self.erase(f, &mut users, &mut at, &mut names, b, i);
                }
                changed = true;
            }
        }
        changed
    }

    /// `cloneInstructionInExitBlock`: `i` copied to the start of the exit `x` (after its phis),
    /// its operands from a loop through new phis there, of the predecessors of `pn`.
    #[allow(clippy::too_many_arguments)]
    fn copy(
        &self,
        f: &mut Function,
        loops: &Loops,
        users: &mut Vec<Vec<InstId>>,
        at: &mut Vec<Option<BlockId>>,
        names: &mut Option<BTreeSet<String>>,
        i: InstId,
        x: BlockId,
        pn: InstId,
    ) -> InstId {
        let mut inst = f.inst(i).clone();
        inst.name = inst.name.map(|n| {
            let names = names.get_or_insert_with(|| f.names());
            f.unique_name(&format!("{n}.le"), names)
        });
        let first = f
            .block(x)
            .insts
            .iter()
            .position(|&y| !f.is_phi(y))
            .unwrap_or(f.block(x).insts.len());
        let new = f.new_inst(inst);
        f.block_mut(x).insts.insert(first, new);
        grow(users, at, f.insts.len());
        at[new.0 as usize] = Some(x);
        let Op::Phi { blocks, .. } = f.inst(pn).op.clone() else {
            unreachable!("a phi")
        };
        for n in 0..f.inst(new).args.len() {
            let Value::Inst(d) = f.inst(new).args[n] else {
                continue;
            };
            // wouldBeOutOfLoopUseRequiringLCSSA
            let needs = at[d.0 as usize]
                .and_then(|db| loops.loop_of(db))
                .is_some_and(|dl| !loops.all[dl].contains(x));
            if needs {
                let base = format!("{}.lcssa", f.inst(d).name.as_deref().unwrap_or(""));
                let names = names.get_or_insert_with(|| f.names());
                let name = f.unique_name(&base, names);
                let ty = f.inst(d).ty.clone();
                let phi = f.new_inst(Inst {
                    op: Op::Phi {
                        blocks: blocks.clone(),
                        fmf: Default::default(),
                    },
                    ty,
                    args: vec![Value::Inst(d); blocks.len()],
                    name: Some(name),
                });
                f.block_mut(x).insts.insert(0, phi);
                grow(users, at, f.insts.len());
                at[phi.0 as usize] = Some(x);
                users[d.0 as usize].extend(vec![phi; blocks.len()]);
                f.inst_mut(new).args[n] = Value::Inst(phi);
                users[phi.0 as usize].push(new);
            } else {
                users[d.0 as usize].push(new);
            }
        }
        new
    }

    fn erase(
        &self,
        f: &mut Function,
        users: &mut [Vec<InstId>],
        at: &mut [Option<BlockId>],
        names: &mut Option<BTreeSet<String>>,
        b: BlockId,
        i: InstId,
    ) {
        f.remove(b, i);
        at[i.0 as usize] = None;
        for a in f.inst(i).args.clone() {
            if let Value::Inst(d) = a
                && let Some(p) = users[d.0 as usize].iter().position(|&u| u == i)
            {
                users[d.0 as usize].remove(p);
            }
        }
        if let (Some(names), Some(n)) = (names, f.inst_mut(i).name.take()) {
            names.remove(&n);
        }
    }
}

fn grow(users: &mut Vec<Vec<InstId>>, at: &mut Vec<Option<BlockId>>, n: usize) {
    users.resize(n, Vec::new());
    at.resize(n, None);
}
