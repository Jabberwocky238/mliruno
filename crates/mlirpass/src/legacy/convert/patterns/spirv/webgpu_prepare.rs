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
        let low = |rw: &mut Self, v| rw.put(spirv::BitwiseAndOp { operand1: v, operand2: mask, result: ty.clone(), ..Default::default() });
        let high = |rw: &mut Self, v| rw.put(spirv::ShiftRightLogicalOp { operand1: v, operand2: c16, operand2_ty: rw.body[c16].ty.clone(), result: ty.clone(), ..Default::default() });
        let sign = |rw: &mut Self, v| {
            let s = rw.put(spirv::ShiftRightArithmeticOp { operand1: v, operand2: c16, operand2_ty: rw.body[c16].ty.clone(), result: ty.clone(), ..Default::default() });
            rw.put(spirv::ShiftRightLogicalOp { operand1: s, operand2: c16, operand2_ty: rw.body[c16].ty.clone(), result: ty.clone(), ..Default::default() })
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
                let mul = self.put(spirv::IMulOp { operand1: *l, operand2: *r, result: ty.clone(), ..Default::default() });
                let cur = self.emit_or_fold(spirv::IAddOp { operand1: res[i + j], operand2: mul, result: ty.clone(), ..Default::default() })[0];
                res[i + j] = low(self, cur);
                if i + j + 1 != 4 {
                    let h = high(self, cur);
                    res[i + j + 1] = self.emit_or_fold(spirv::IAddOp { operand1: res[i + j + 1], operand2: h, result: ty.clone(), ..Default::default() })[0];
                }
            }
        }
        let combine = |rw: &mut Self, l, h| {
            let hb = rw.put(spirv::ShiftLeftLogicalOp { operand1: h, operand2: c16, operand2_ty: rw.body[c16].ty.clone(), result: ty.clone(), ..Default::default() });
            rw.put(spirv::BitwiseOrOp { operand1: l, operand2: hb, result: ty.clone(), ..Default::default() })
        };
        let (lo, hi) = (combine(self, res[0], res[1]), combine(self, res[2], res[3]));
        let rt = self.body[self.body[op].results[0]].ty.clone();
        let v = self.put(spirv::CompositeConstructOp { constituents: alloc::vec![lo, hi], constituents_ty: alloc::vec![self.body[lo].ty.clone(), self.body[hi].ty.clone()], result: rt.clone(), ..Default::default() });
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
    let out = if sub { rw.put(spirv::ISubOp { operand1: l, operand2: r, result: ty.clone(), ..Default::default() }) } else { rw.put(spirv::IAddOp { operand1: l, operand2: r, result: ty.clone(), ..Default::default() }) };
    let wrapped = if sub { [l, r] } else { [out, l] };
    let cmp = rw.put(spirv::ULessThanOp { operand1: wrapped[0], operand2: wrapped[1], operand1_ty: rw.body[wrapped[0]].ty.clone(), result: ty.with_element(Type::I1).clone(), ..Default::default() });
    let flag = rw.put(spirv::SelectOp { condition: cmp, true_value: one, false_value: zero, condition_ty: rw.body[cmp].ty.clone(), result: ty.clone(), ..Default::default() });
    let rt = rw.body[rw.body[op].results[0]].ty.clone();
    let v = rw.put(spirv::CompositeConstructOp { constituents: alloc::vec![out, flag], constituents_ty: alloc::vec![rw.body[out].ty.clone(), rw.body[flag].ty.clone()], result: rt.clone(), ..Default::default() });
    rw.replace_op(op, &[v]);
    true
}
