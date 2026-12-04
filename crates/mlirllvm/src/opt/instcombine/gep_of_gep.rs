//! LLVM's `visitGEPOfGEP`, of a gep instruction on a gep instruction: `gep T, (gep i8 p, C1),
//! x + C2` as `gep T, (gep i8 p, C1 + C2 * sizeof T), x` (`canonicalizeGEPOfConstGEPI8`);
//! constant offsets on both sides of variable ones brought together
//! (`combineConstantOffsets`); a constant offset and a select of constants as one select; the
//! last index of the inner gep and the first of the outer added when that simplifies, leaving
//! one non-zero index at most.
//!
//! Not (yet): an inner gep that is a constant expression.

use alloc::vec;
use alloc::vec::Vec;

use super::super::simplify::RECURSION;
use super::gep::step;
use super::{Act, Combiner, int_of};
use crate::ir::{BinOp, Constant, Flags, GepFlags, Inst, InstId, Op, Type, Value};

/// The flags as LLVM's bits: inbounds implies nusw.
fn bits(f: GepFlags) -> (bool, bool, bool) {
    (f.inbounds, f.inbounds || f.nusw, f.nuw)
}

fn from_bits((inbounds, nusw, nuw): (bool, bool, bool)) -> GepFlags {
    GepFlags { inbounds, nusw: nusw && !inbounds, nuw }
}

fn and(a: GepFlags, b: GepFlags) -> (bool, bool, bool) {
    let (x, y) = (bits(a), bits(b));
    (x.0 && y.0, x.1 && y.1, x.2 && y.2)
}

/// `GEPNoWrapFlags::intersectForOffsetAdd`.
fn for_offset_add(a: GepFlags, b: GepFlags) -> GepFlags {
    let (ib, nusw, nuw) = and(a, b);
    from_bits((ib, nusw && ib, nuw))
}

/// `GEPNoWrapFlags::intersectForReassociate`.
fn for_reassociate(a: GepFlags, b: GepFlags) -> GepFlags {
    let r = and(a, b);
    if !r.2 { GepFlags::default() } else { from_bits(r) }
}

fn is_zero(v: &Value) -> bool {
    int_of(v).is_some_and(|(_, c)| c == 0)
}

impl Combiner<'_> {
    /// A gep instruction's element type, flags, pointer and indices.
    fn gep_parts(&self, i: InstId) -> Option<(Type, GepFlags, Value, Vec<Value>)> {
        let inst = self.f.inst(i);
        let Op::Gep { elem, flags } = &inst.op else { return None };
        Some((elem.clone(), *flags, inst.args[0].clone(), inst.args[1..].to_vec()))
    }

    /// The type a gep's indices pick (`getResultElementType`), and whether the last index
    /// steps over an element rather than into a struct (`EndsWithSequential`).
    fn picked(&self, elem: &Type, idx: &[Value]) -> Option<(Type, bool)> {
        let mut t = elem.clone();
        let mut sequential = true;
        for a in &idx[1..] {
            let (next, is_struct) = step(self.layout, &t, a)?;
            sequential = !is_struct;
            t = next;
        }
        Some((t, sequential))
    }

    /// The constant byte offset of a gep's indices (`accumulateConstantOffset`).
    fn const_offset(&self, elem: &Type, idx: &[Value]) -> Option<i64> {
        let ints = idx.iter().map(|a| int_of(a).map(|(w, v)| crate::ir::sign_extend(v, w) as i64)).collect::<Option<Vec<i64>>>()?;
        self.layout.offset(elem, &ints).ok().map(|x| x.0)
    }

    /// LLVM's `visitGEPOfGEP` of `i` (whose index width is `w`) on gep `src`.
    pub(super) fn gep_of_gep(&mut self, i: InstId, src: InstId, w: u32) -> Option<Act> {
        let (elem, flags, _, idx) = self.gep_parts(i)?;
        let (s_elem, s_flags, s_ptr, s_idx) = self.gep_parts(src)?;
        let src_uses = self.users[src.0 as usize].len();
        // shouldMergeGEPs
        if idx.iter().all(is_zero) && !s_idx.iter().all(is_zero) && src_uses != 1 {
            return None;
        }
        self.at = i;
        // canonicalizeGEPOfConstGEPI8
        if idx.len() == 1
            && s_elem == Type::Int(8)
            && let [c1] = &s_idx[..]
            && let Some((w1, c1)) = int_of(c1)
            && let Some((op, fl, d)) = self.bin_of(&idx[0])
            && (op == BinOp::Add || (op == BinOp::Or && fl.int.disjoint))
            && let Some((w2, c2)) = int_of(&self.arg(d, 1))
            && w1 == w
            && w2 == w
            && let Ok(size) = self.layout.size(&elem)
        {
            let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
            let off = (u128::from(size).wrapping_mul(c2)).wrapping_add(c1) & mask;
            if off == 0 || (src_uses == 1 && self.users[d.0 as usize].len() == 1) {
                let nuw_add = op == BinOp::Or || fl.int.nuw;
                let mut nf = GepFlags::default();
                if flags.nuw && s_flags.nuw && nuw_add {
                    nf.nuw = true;
                    nf.inbounds = flags.inbounds && s_flags.inbounds;
                }
                let var = self.arg(d, 0);
                let base = self.build_gep(Type::Int(8), s_ptr.clone(), vec![Value::Const(Constant::int(w, off))], nf, "");
                let ty = self.f.inst(i).ty.clone();
                return Some(Act::New(alloc::boxed::Box::new(Inst { op: Op::Gep { elem, flags: nf }, ty, args: vec![base, var], name: None })));
            }
        }
        // combineConstantOffsets
        if let Some(a) = self.combine_constant_offsets(i) {
            return Some(a);
        }
        let (picked, sequential) = self.picked(&s_elem, &s_idx)?;
        if picked != elem {
            return None;
        }
        // gep (gep p, C), select c, C1, C2: gep p, select c, C + C1, C + C2
        if src_uses == 1 && idx.len() == 1 && s_idx.len() == 1 {
            let pick = |s: &Self, k: &Value, other: &Value| -> Option<(InstId, u32, u128)> {
                let (cw, c) = int_of(k)?;
                let Value::Inst(sel) = other else { return None };
                matches!(s.f.inst(*sel).op, Op::Select(_)).then_some((*sel, cw, c))
            };
            if let Some((sel, cw, c)) = pick(self, &s_idx[0], &idx[0]).or_else(|| pick(self, &idx[0], &s_idx[0])) {
                let (t, e) = (int_of(&self.arg(sel, 1)), int_of(&self.arg(sel, 2)));
                if let (Some((tw, t)), Some((ew, e))) = (t, e) {
                    if self.users[sel.0 as usize].len() != 1 || tw != cw || ew != cw {
                        return None;
                    }
                    let mask = if cw >= 128 { u128::MAX } else { (1u128 << cw) - 1 };
                    let (nt, ne) = (c.wrapping_add(t) & mask, c.wrapping_add(e) & mask);
                    let cond = self.arg(sel, 0);
                    let sty = self.f.inst(sel).ty.clone();
                    let sop = self.f.inst(sel).op.clone();
                    let ns = self.build(sop, sty, vec![cond, Value::Const(Constant::int(cw, nt)), Value::Const(Constant::int(cw, ne))], "");
                    let v = self.build_gep(elem, s_ptr, vec![ns], for_offset_add(s_flags, flags), "");
                    return Some(self.replace(i, v));
                }
            }
        }
        if !sequential {
            return None;
        }
        // gep (gep p, .., B), A, ..: gep p, .., A + B, ..
        let so1 = s_idx.last()?.clone();
        let go1 = idx[0].clone();
        if self.f.value_type(&so1) != self.f.value_type(&go1) {
            return None;
        }
        let sum = self.query(i).bin(BinOp::Add, go1, so1, Flags::default(), RECURSION)?;
        let mut indices: Vec<Value> = s_idx[..s_idx.len() - 1].to_vec();
        indices.push(sum);
        indices.extend(idx[1..].iter().cloned());
        if indices.iter().filter(|a| !is_zero(a)).count() > 1 {
            return None;
        }
        let v = self.build_gep(s_elem, s_ptr, indices, for_offset_add(s_flags, flags), "");
        Some(self.replace(i, v))
    }

    /// LLVM's `combineConstantOffsets`: `gep (gep (gep p, C1), x), C2` as
    /// `gep (gep p, x), C1 + C2`.
    fn combine_constant_offsets(&mut self, i: InstId) -> Option<Act> {
        let (elem, flags, ptr, idx) = self.gep_parts(i)?;
        let outer = self.const_offset(&elem, &idx)?;
        let mut nw = (true, true, true);
        let mut skipped: Vec<InstId> = Vec::new();
        let mut inner = ptr.as_inst()?;
        let inner_off = loop {
            let (ie, if_, ip, ii) = self.gep_parts(inner)?;
            let r = for_reassociate(from_bits(nw), if_);
            nw = bits(r);
            if let Some(off) = self.const_offset(&ie, &ii) {
                break off;
            }
            if self.users[inner.0 as usize].len() != 1 {
                return None;
            }
            skipped.push(inner);
            inner = ip.as_inst()?;
        };
        if skipped.is_empty() || self.users[inner.0 as usize].len() != 1 {
            return None;
        }
        let ty = self.f.inst(i).ty.clone();
        if self.f.inst(inner).ty != ty {
            return None;
        }
        let w = self.layout.bits(&ty).ok()?;
        let base = self.arg(inner, 0);
        let last = *skipped.last()?;
        self.replace_operand(last, 0, base);
        let nwf = from_bits(nw);
        for &s in &skipped {
            if let Op::Gep { flags, .. } = &mut self.f.inst_mut(s).op {
                *flags = nwf;
            }
        }
        let off = outer.wrapping_add(inner_off);
        self.at = i;
        let v = self.build_gep(Type::Int(8), Value::Inst(skipped[0]), vec![Value::Const(Constant::int(w, off as u64 as u128))], for_offset_add(nwf, flags), "");
        Some(self.replace(i, v))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn gep_of_gep() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/gepgep.ll"), include_str!("../../../tests/opt/instcombine/gepgep.expected.ll"));
    }
}
