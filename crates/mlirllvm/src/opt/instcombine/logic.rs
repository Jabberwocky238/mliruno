//! The bitwise logic in `instcombine` of LLVM's `visitAnd` / `visitOr` / `visitXor` that
//! moves a constant mask across a logic operation, and `foldCastedBitwiseLogic`: a logic
//! operation of casts done before the casts.
//!
//! Not (yet): `FoldBitwiseICmpZeroWithICmp`, the extensions of sources of different widths.

use alloc::boxed::Box;
use alloc::vec;

use super::{Act, Combiner, int_of, int_width, konst_of, splat_of};
use crate::ir::{BinOp, CastOp, Constant, Flags, Inst, InstId, Op, Type, Value, sign_extend, truncate};

/// LLVM's `isEliminableCastPair`, of the pairs of casts between integers it folds into one.
fn eliminable(first: CastOp, second: CastOp) -> bool {
    matches!(
        (first, second),
        (CastOp::ZExt, CastOp::ZExt | CastOp::SExt)
            | (CastOp::SExt, CastOp::SExt)
            | (CastOp::Trunc, CastOp::Trunc)
            | (CastOp::ZExt | CastOp::SExt, CastOp::Trunc)
            | (CastOp::BitCast, CastOp::BitCast)
    )
}

impl Combiner<'_> {
    /// `visitAnd` of a constant mask `c` of `w` bits: `(X ^ C1) & C2` as `(X & C2) ^ (C1 & C2)`,
    /// `(X | C1) & C2` as `(X & (C2 ^ (C1 & C2))) | (C1 & C2)`, when the inner one has one use.
    pub(super) fn and_through_constant(&mut self, i: InstId, c: u128, w: u32) -> Option<Act> {
        let x = self.arg(i, 0);
        let (op, _, d) = self.bin_of(&x)?;
        if !matches!(op, BinOp::Xor | BinOp::Or) || self.users[d.0 as usize].len() != 1 {
            return None;
        }
        let (_, c1) = splat_of(&self.arg(d, 1))?;
        let together = c & c1;
        let mask = if op == BinOp::Xor { c } else { together ^ c };
        self.at = i;
        let a = self.arg(d, 0);
        let ty = self.f.inst(i).ty.clone();
        debug_assert_eq!(int_width(&ty), Some(w));
        let and = self.build(Op::Bin(BinOp::And, Flags::default()), ty.clone(), vec![a, konst_of(&ty, mask)], "");
        if let Value::Inst(n) = and {
            self.f.inst_mut(n).name = self.f.inst_mut(d).name.take();
        }
        Some(Act::New(Box::new(Inst {
            op: Op::Bin(op, Flags::default()),
            ty: ty.clone(),
            args: vec![and, konst_of(&ty, together)],
            name: None,
        })))
    }

    /// LLVM's `shouldOptimizeCast`.
    fn worth_moving(&self, d: InstId) -> bool {
        let Op::Cast(op, _) = self.f.inst(d).op else {
            return false;
        };
        let src = self.arg(d, 0);
        if self.f.value_type(&src) == self.f.inst(d).ty || src.as_const().is_some() {
            return false;
        }
        !matches!(src.as_inst().map(|s| &self.f.inst(s).op), Some(Op::Cast(first, _)) if eliminable(*first, op))
    }

    /// LLVM's `foldCastedBitwiseLogic` of `and` / `or` / `xor` `i`: `logic (ext X), C` as
    /// `ext (logic X, C')` when the constant fits; `logic (cast A), (cast B)` as
    /// `cast (logic A, B)` for casts alike from one type.
    pub(super) fn casted_logic(&mut self, i: InstId) -> Option<Act> {
        let Op::Bin(op, flags) = self.f.inst(i).op else {
            return None;
        };
        let ty = self.f.inst(i).ty.clone();
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        let c0 = x.as_inst()?;
        let Op::Cast(cop, cflags) = self.f.inst(c0).op else {
            return None;
        };
        let a = self.arg(c0, 0);
        let src_ty = self.f.value_type(&a);
        let Type::Int(sw) = src_ty else {
            return None;
        };
        // foldLogicCastConstant
        if let Some((w, c)) = int_of(&y)
            && self.users[c0.0 as usize].len() == 1
        {
            let narrow = truncate(c, sw);
            let new = |s: &mut Self, ext: CastOp, nneg: bool| {
                s.at = i;
                let n = s.build(Op::Bin(op, Flags::default()), src_ty.clone(), vec![a.clone(), Value::Const(Constant::int(sw, narrow))], "");
                Some(Act::New(Box::new(Inst {
                    op: Op::Cast(ext, Flags { nneg, ..Flags::default() }),
                    ty: ty.clone(),
                    args: vec![n],
                    name: None,
                })))
            };
            let sext_back = truncate(sign_extend(narrow, sw) as u128, w);
            if cop == CastOp::ZExt && narrow == c {
                let nneg = sext_back == c && cflags.nneg;
                return new(self, CastOp::ZExt, nneg);
            }
            if (cop == CastOp::SExt || (cop == CastOp::ZExt && cflags.nneg)) && sext_back == c {
                return new(self, CastOp::SExt, false);
            }
        }
        let c1 = y.as_inst()?;
        let Op::Cast(cop1, _) = self.f.inst(c1).op else {
            return None;
        };
        if cop1 != cop || (self.users[c0.0 as usize].len() != 1 && self.users[c1.0 as usize].len() != 1) {
            return None;
        }
        let b = self.arg(c1, 0);
        if self.f.value_type(&b) != src_ty {
            // TODO: matching extensions of different widths
            return None;
        }
        let ext = matches!(cop, CastOp::ZExt | CastOp::SExt);
        if !ext && !(self.worth_moving(c0) && self.worth_moving(c1)) {
            return None;
        }
        self.at = i;
        let name = self.f.inst(i).name.clone().unwrap_or_default();
        let mut nf = Flags::default();
        if ext && op == BinOp::Or {
            nf.int.disjoint = flags.int.disjoint;
        }
        let n = self.build(Op::Bin(op, nf), src_ty, vec![a, b], &name);
        Some(Act::New(Box::new(Inst { op: Op::Cast(cop, Flags::default()), ty, args: vec![n], name: None })))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn logic_of_casts_and_constants() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/logiccast.ll"), include_str!("../../../tests/opt/instcombine/logiccast.expected.ll"));
    }
}
