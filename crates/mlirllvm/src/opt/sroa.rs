//! `sroa` (LLVM's `SROAPass`): each alloca of the entry block (the last first) split into the
//! parts its loads and stores touch, each part a new alloca `<name>.sroa.<k>` (`k` the number
//! of accesses before it, by offset) of the type they use, or the alloca itself when that part
//! is all of it in its own type; then the parts promoted to SSA values ([`super::mem2reg`]),
//! all in one go. An alloca nothing uses is removed.
//!
//! Only allocas reached through constant `getelementptr`s by loads and stores (not volatile,
//! not atomic) of a scalar type, each part touched by accesses of the same bytes and type, are
//! split; others are left as they are. Not (yet): `memcpy` / `memset`, lifetime markers, loads
//! and stores of several types or sizes over the same bytes (integer widening, vectors), phis
//! and selects of pointers into an alloca, aggregate loads and stores.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use super::mem2reg::promote_these;
use super::{Context, FunctionPass};
use crate::codegen::Layout;
use crate::ir::{Function, Inst, InstId, Op, Type, Value};

pub struct Sroa;

impl FunctionPass for Sroa {
    fn name(&self) -> &str {
        "sroa"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, &cx.layout)
    }
}

/// A load or store of an alloca: which, at what bytes, of what type.
struct Slice {
    inst: InstId,
    /// The operand that is the pointer.
    operand: usize,
    begin: u64,
    end: u64,
    ty: Type,
}

/// What an alloca is to SROA.
enum Plan {
    Dead,
    Leave,
    /// Its slices, sorted by offset, and the geps into it.
    Split(Vec<Slice>, Vec<InstId>),
}

pub fn run(f: &mut Function, layout: &Layout) -> bool {
    let Some(entry) = f.entry() else { return false };
    let insts = &f.block(entry).insts;
    let mut work: Vec<InstId> = insts[..insts.len().saturating_sub(1)].iter().copied().filter(|&i| matches!(f.inst(i).op, Op::Alloca { .. })).collect();
    let mut users: Vec<Vec<(InstId, usize)>> = vec![Vec::new(); f.insts.len()];
    let mut block = vec![None; f.insts.len()];
    for (b, i) in f.walk() {
        block[i.0 as usize] = Some(b);
        for (k, a) in f.inst(i).args.iter().enumerate() {
            if let Value::Inst(d) = a {
                users[d.0 as usize].push((i, k));
            }
        }
    }
    let mut names = f.names();
    let mut promotable: Vec<InstId> = Vec::new();
    let mut changed = false;
    while let Some(a) = work.pop() {
        match plan(f, layout, &users, a) {
            Plan::Leave => {}
            Plan::Dead => {
                f.remove(entry, a);
                changed = true;
            }
            Plan::Split(slices, geps) => {
                changed = true;
                let Op::Alloca { elem, align, addrspace } = f.inst(a).op.clone() else { unreachable!() };
                let base = f.inst(a).name.clone().unwrap_or_default();
                let mut reused = false;
                let mut k = 0;
                while k < slices.len() {
                    let (begin, ty) = (slices[k].begin, slices[k].ty.clone());
                    let n = slices[k..].iter().take_while(|s| s.begin == begin).count();
                    let part = if ty == elem && begin == 0 {
                        reused = true;
                        a
                    } else {
                        let name = f.unique_name(&format!("{base}.sroa.{k}"), &mut names);
                        // LLVM's `commonAlignment` of the alloca's and the offset
                        let align = align.map(|x| if begin == 0 { x } else { x.min(1 << begin.trailing_zeros()) });
                        let new = f.new_inst(Inst { op: Op::Alloca { elem: ty.clone(), align, addrspace }, ty: Type::Ptr(addrspace), args: Vec::new(), name: Some(name) });
                        let at = f.block(entry).insts.iter().position(|&x| x == a).unwrap_or(0);
                        f.block_mut(entry).insts.insert(at, new);
                        new
                    };
                    for s in &slices[k..k + n] {
                        f.inst_mut(s.inst).args[s.operand] = Value::Inst(part);
                    }
                    promotable.push(part);
                    k += n;
                }
                for g in geps {
                    if let Some(b) = block[g.0 as usize] {
                        f.remove(b, g);
                    }
                }
                if !reused {
                    f.remove(entry, a);
                }
            }
        }
    }
    if !promotable.is_empty() {
        promote_these(f, promotable);
    }
    changed
}

/// A type a part may be promoted as (no aggregates or vectors).
fn scalar(t: &Type) -> bool {
    matches!(t, Type::Int(_) | Type::Float(_) | Type::Ptr(_))
}

/// LLVM's `AllocaSlices` of `a`, if every use is one this SROA splits.
fn plan(f: &Function, layout: &Layout, users: &[Vec<(InstId, usize)>], a: InstId) -> Plan {
    let inst = f.inst(a);
    let Op::Alloca { elem, .. } = &inst.op else { return Plan::Leave };
    if users[a.0 as usize].is_empty() {
        return Plan::Dead;
    }
    if let Some(n) = inst.args.first()
        && n.as_const().and_then(super::fold::int).map(|x| x.1) != Some(1)
    {
        return Plan::Leave;
    }
    if matches!(elem, Type::Vector { .. }) {
        return Plan::Leave;
    }
    let Ok(size) = layout.size(elem) else { return Plan::Leave };
    if size == 0 {
        return Plan::Leave;
    }
    let mut slices: Vec<Slice> = Vec::new();
    let mut geps: Vec<InstId> = Vec::new();
    let mut work: Vec<(InstId, u64)> = vec![(a, 0)];
    while let Some((p, off)) = work.pop() {
        for &(u, k) in &users[p.0 as usize] {
            let ui = f.inst(u);
            let ty = match (&ui.op, k) {
                (Op::Load { volatile: false, atomic: None, .. }, 0) => ui.ty.clone(),
                (Op::Store { volatile: false, atomic: None, .. }, 1) => f.value_type(&ui.args[0]),
                (Op::Gep { elem: ge, .. }, 0) => {
                    let idx: Option<Vec<i64>> = ui.args[1..].iter().map(|x| x.as_const().and_then(super::fold::int).map(|(w, v)| crate::ir::sign_extend(v, w) as i64)).collect();
                    let Some(Ok((d, _))) = idx.map(|idx| layout.offset(ge, &idx)) else { return Plan::Leave };
                    let Ok(o) = u64::try_from(off as i64 + d) else { return Plan::Leave };
                    if o >= size || matches!(ui.ty, Type::Vector { .. }) {
                        return Plan::Leave;
                    }
                    geps.push(u);
                    work.push((u, o));
                    continue;
                }
                _ => return Plan::Leave,
            };
            if !scalar(&ty) {
                return Plan::Leave;
            }
            let Ok(n) = layout.store_size(&ty) else { return Plan::Leave };
            if off + n > size {
                return Plan::Leave;
            }
            slices.push(Slice { inst: u, operand: k, begin: off, end: off + n, ty });
        }
    }
    if slices.is_empty() {
        return Plan::Leave;
    }
    slices.sort_by_key(|s| s.begin);
    // the parts: the slices over the same bytes, of the same type, none overlapping another's
    for w in slices.windows(2) {
        let (x, y) = (&w[0], &w[1]);
        if x.begin == y.begin {
            if x.end != y.end || x.ty != y.ty {
                return Plan::Leave;
            }
        } else if y.begin < x.end {
            return Plan::Leave;
        }
    }
    Plan::Split(slices, geps)
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn split() {
        check("sroa", include_str!("../../tests/opt/sroa/split.ll"), include_str!("../../tests/opt/sroa/split.expected.ll"));
    }
}
