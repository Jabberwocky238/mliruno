use mlirformat::{Attribute, Const, Scalar, Type};

use crate::{OpId, Rewriter, ValueId};
use mlirformat::spirv;

fn scalar_or_splat<'a>(ty: &Type<'a>, v: i128) -> Attribute<'a> {
    let w = ty.element_type().bit_width().unwrap_or(32);
    match ty {
        Type::Shaped(_) => Const::splat(Scalar::Int(mlirformat::ApInt::new(w, v)), ty.clone()).into(),
        t => Attribute::integer(v, t.clone()),
    }
}

fn i32_operands(rw: &Rewriter<'_, '_>, op: OpId) -> Option<(ValueId, ValueId, Type<'static>)> {
    let [l, r] = rw.body[op].operands()[..] else { return None };
    let ty = rw.body[l].ty.owned();
    (matches!(ty.element_type(), Type::Integer { width: 32, .. })).then_some((l, r, ty))
}

/// spirv ops spirv-webgpu-prepare builds with a rewriter.
pub trait WebgpuBuild<'a> {
    fn spirv_constant(&mut self, ty: &Type<'a>, v: i128) -> ValueId;
    fn extended_mul(&mut self, op: OpId, lhs: ValueId, rhs: ValueId, ty: &Type<'a>, signed: bool);
}

impl<'a> WebgpuBuild<'a> for Rewriter<'_, 'a> {
    fn spirv_constant(&mut self, ty: &Type<'a>, v: i128) -> ValueId {
        self.put(spirv::ConstantOp::new(scalar_or_splat(ty, v), ty.clone()))
    }

    fn extended_mul(&mut self, op: OpId, lhs: ValueId, rhs: ValueId, ty: &Type<'a>, signed: bool) {
        let mask = self.spirv_constant(ty, (1 << 16) - 1);
        let c16 = self.spirv_constant(ty, 16);
        let c0 = self.spirv_constant(ty, 0);
        let low = |rw: &mut Self, v| rw.put(spirv::BitwiseAndOp::new(v, mask, ty.clone()));
        let high = |rw: &mut Self, v| rw.put(spirv::ShiftRightLogicalOp::new(v, c16, rw.body[c16].ty.clone(), ty.clone()));
        let sign = |rw: &mut Self, v| {
            let s = rw.put(spirv::ShiftRightArithmeticOp::new(v, c16, rw.body[c16].ty.clone(), ty.clone()));
            rw.put(spirv::ShiftRightLogicalOp::new(s, c16, rw.body[c16].ty.clone(), ty.clone()))
        };
        let (ll, lh) = (low(self, lhs), high(self, lhs));
        let le = if signed { sign(self, lhs) } else { c0 };
        let (rl, rh) = (low(self, rhs), high(self, rhs));
        let re = if signed { sign(self, rhs) } else { c0 };
        let (ld, rd) = ([ll, lh, le, le], [rl, rh, re, re]);
        let mut res = [c0; 4];
        for (i, l) in ld.iter().enumerate() {
            for (j, r) in rd.iter().enumerate() {
                if i + j >= 4 || *l == c0 || *r == c0 {
                    continue;
                }
                let mul = self.put(spirv::IMulOp::new(*l, *r, ty.clone()));
                let cur = self.emit_or_fold(spirv::IAddOp::new(res[i + j], mul, ty.clone()))[0];
                res[i + j] = low(self, cur);
                if i + j + 1 != 4 {
                    let h = high(self, cur);
                    res[i + j + 1] = self.emit_or_fold(spirv::IAddOp::new(res[i + j + 1], h, ty.clone()))[0];
                }
            }
        }
        let combine = |rw: &mut Self, l, h| {
            let hb = rw.put(spirv::ShiftLeftLogicalOp::new(h, c16, rw.body[c16].ty.clone(), ty.clone()));
            rw.put(spirv::BitwiseOrOp::new(l, hb, ty.clone()))
        };
        let (lo, hi) = (combine(self, res[0], res[1]), combine(self, res[2], res[3]));
        let rt = self.body[self.body[op].results[0]].ty.clone();
        let v = self.put(spirv::CompositeConstructOp::new(alloc::vec![lo, hi], alloc::vec![self.body[lo].ty.clone(), self.body[hi].ty.clone()], rt.clone()));
        self.replace_op(op, &[v]);
    }
}

pub struct WebgpuPrepare;

#[crate::patterns]
impl WebgpuPrepare {
    #[rewrite(spirv::SMulExtendedOp)]
    fn expand_s_mul_extended_pattern<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::SMulExtendedOp<'a>) -> bool {
        let Some((l, r, ty)) = i32_operands(rw, op) else { return false };
        rw.set_before(op);
        rw.extended_mul(op, l, r, &ty, true);
        true
    }

    #[rewrite(spirv::UMulExtendedOp)]
    fn expand_u_mul_extended_pattern<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::UMulExtendedOp<'a>) -> bool {
        let Some((l, r, ty)) = i32_operands(rw, op) else { return false };
        rw.set_before(op);
        rw.extended_mul(op, l, r, &ty, false);
        true
    }

    #[rewrite(spirv::IAddCarryOp)]
    fn expand_add_carry_pattern<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::IAddCarryOp<'a>) -> bool {
        expand_carry_borrow(rw, op, false)
    }

    #[rewrite(spirv::ISubBorrowOp)]
    fn expand_sub_borrow_pattern<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::ISubBorrowOp<'a>) -> bool {
        expand_carry_borrow(rw, op, true)
    }

    #[rewrite(spirv::IsInfOp)]
    fn expand_is_inf_pattern<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::IsInfOp<'a>) -> bool {
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        rw.replace_by(op, spirv::ConstantOp::new(scalar_or_splat(&ty, 0), ty));
        true
    }

    #[rewrite(spirv::IsNanOp)]
    fn expand_is_nan_pattern<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: spirv::IsNanOp<'a>) -> bool {
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        rw.replace_by(op, spirv::ConstantOp::new(scalar_or_splat(&ty, 0), ty));
        true
    }
}

fn expand_carry_borrow(rw: &mut crate::Rewriter<'_, '_>, op: crate::OpId, sub: bool) -> bool {
    let Some((l, r, ty)) = i32_operands(rw, op) else { return false };
    rw.set_before(op);
    let one = rw.spirv_constant(&ty, 1);
    let zero = rw.spirv_constant(&ty, 0);
    let out = if sub { rw.put(spirv::ISubOp::new(l, r, ty.clone())) } else { rw.put(spirv::IAddOp::new(l, r, ty.clone())) };
    let wrapped = if sub { [l, r] } else { [out, l] };
    let cmp = rw.put(spirv::ULessThanOp::new(wrapped[0], wrapped[1], rw.body[wrapped[0]].ty.clone(), ty.with_element(Type::I1).clone()));
    let flag = rw.put(spirv::SelectOp::new(cmp, one, zero, rw.body[cmp].ty.clone(), ty.clone()));
    let rt = rw.body[rw.body[op].results[0]].ty.clone();
    let v = rw.put(spirv::CompositeConstructOp::new(alloc::vec![out, flag], alloc::vec![rw.body[out].ty.clone(), rw.body[flag].ty.clone()], rt.clone()));
    rw.replace_op(op, &[v]);
    true
}
