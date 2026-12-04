use alloc::format;
use crate::{LlvmAttrs, LlvmTarget};
use alloc::vec::Vec;
use mlirformat::index;

use crate::{map_to_llvm, MapFlags};
use crate::{ops, patterns};
use mlirformat::{Attribute, Type};

use crate::{ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

const EQ: i64 = 0;
const NE: i64 = 1;
const SLT: i64 = 2;
const SGT: i64 = 4;

struct Ll<'c, 'r, 'a, 'p> {
    cr: &'c mut ConversionRewriter<'r, 'a, 'p>,
    ty: Type<'a>,
}

impl<'a> Ll<'_, '_, 'a, '_> {
    fn int(&mut self, v: i64) -> ValueId {
        let ty = self.ty.clone();
        self.cr.llvm_constant(Attribute::Int { lit: mlirformat::Str::Owned(format!("{v}")), ty: Some(ty.clone()) }, ty)
    }

    /// `to` of `l` and `r`, of `l`'s type
    fn bin(&mut self, to: LlvmTarget<'a>, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        let op = to.make(&self.cr.rw.body, &[l, r], ty, &LlvmAttrs::default());
        self.cr.emit_box(op)
    }

    fn add(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.bin(crate::map_target!(mlirformat::llvm::AddOp), l, r)
    }

    fn sub(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.bin(crate::map_target!(mlirformat::llvm::SubOp), l, r)
    }

    fn div(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.bin(crate::map_target!(mlirformat::llvm::SDivOp), l, r)
    }

    fn udiv(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.bin(crate::map_target!(mlirformat::llvm::UDivOp), l, r)
    }

    fn and(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.bin(crate::map_target!(mlirformat::llvm::AndOp), l, r)
    }

    fn icmp(&mut self, pred: i64, l: ValueId, r: ValueId) -> ValueId {
        self.cr.emit(llvm::ICmpOp { lhs: l, rhs: r, predicate: llvm::ICmpPredicate::try_from((pred) as i64).expect("case"), lhs_ty: self.cr.ty(l), res: Type::I1, ..Default::default() })
    }

    fn select(&mut self, c: ValueId, t: ValueId, f: ValueId) -> ValueId {
        let ty = self.cr.rw.body[t].ty.clone();
        self.cr.emit(llvm::SelectOp { condition: c, true_value: t, false_value: f, condition_ty: self.cr.ty(c), res: ty, ..Default::default() })
    }
}

pub struct IndexToLlvm;

#[patterns(converter, builder = Self::ll)]
#[map(mlirformat::index::AddOp => mlirformat::llvm::AddOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::SubOp => mlirformat::llvm::SubOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::MulOp => mlirformat::llvm::MulOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::DivSOp => mlirformat::llvm::SDivOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::DivUOp => mlirformat::llvm::UDivOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::RemSOp => mlirformat::llvm::SRemOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::RemUOp => mlirformat::llvm::URemOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::MaxSOp => mlirformat::llvm::SMaxOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::MaxUOp => mlirformat::llvm::UMaxOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::MinSOp => mlirformat::llvm::SMinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::MinUOp => mlirformat::llvm::UMinOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::ShlOp => mlirformat::llvm::ShlOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::ShrSOp => mlirformat::llvm::AShrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::ShrUOp => mlirformat::llvm::LShrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::AndOp => mlirformat::llvm::AndOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::OrOp => mlirformat::llvm::OrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::XOrOp => mlirformat::llvm::XOrOp, via = map_to_llvm(MapFlags::SCALAR))]
#[map(mlirformat::index::BoolConstantOp => mlirformat::llvm::ConstantOp, via = map_to_llvm(MapFlags::SCALAR))]
impl IndexToLlvm {
    fn ll<'c, 'r, 'a, 'p>(cr: &'c mut ConversionRewriter<'r, 'a, 'p>, op: OpId) -> Ll<'c, 'r, 'a, 'p> {
        let t = cr.rw.body[op].operands().first().map_or(Type::Index, |v| cr.rw.body[*v].ty.clone());
        let ty = cr.type_converter().and_then(|tc| tc.convert(&t)).unwrap_or(t);
        Ll { cr, ty }
    }

    #[convert(index::CeilDivSOp)]
    #[ops(b)]
    fn ceildivs(b: &mut Ll<'_, '_, '_, '_>, n: ValueId, m: ValueId) -> ValueId {
        let zero = b.int(0);
        let pos_one = b.int(1);
        let neg_one = b.int(-1);
        let m_pos = b.icmp(SGT, m, zero);
        let x = b.select(m_pos, neg_one, pos_one);
        let pos_res = (n + x) / m + pos_one;
        let neg_res = zero - (zero - n) / m;
        let same = b.icmp(EQ, b.icmp(SGT, n, zero), m_pos);
        let cmp = same & b.icmp(NE, n, zero);
        b.select(cmp, pos_res, neg_res)
    }

    #[convert(index::CeilDivUOp)]
    #[ops(b)]
    fn ceildivu(b: &mut Ll<'_, '_, '_, '_>, n: ValueId, m: ValueId) -> ValueId {
        let zero = b.int(0);
        let one = b.int(1);
        let plus = b.udiv(n - one, m) + one;
        let cmp = b.icmp(EQ, n, zero);
        b.select(cmp, zero, plus)
    }

    #[convert(index::FloorDivSOp)]
    #[ops(b)]
    fn floordivs(b: &mut Ll<'_, '_, '_, '_>, n: ValueId, m: ValueId) -> ValueId {
        let zero = b.int(0);
        let pos_one = b.int(1);
        let neg_one = b.int(-1);
        let m_neg = b.icmp(SLT, m, zero);
        let x = b.select(m_neg, pos_one, neg_one);
        let neg_res = neg_one - (x - n) / m;
        let pos_res = n / m;
        let cmp = b.icmp(NE, b.icmp(SLT, n, zero), m_neg) & b.icmp(NE, n, zero);
        b.select(cmp, neg_res, pos_res)
    }

    /// `ext` widens
    fn cast<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], ext: crate::LlvmTarget<'a>) -> bool {
        let Some([input]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let Some(out) = tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty.clone()) else { return false };
        let in_ty = cr.rw.body[input].ty.clone();
        if in_ty == out {
            cr.replace_values(op, &[input]);
        } else {
            let to = if in_ty.bit_width() > out.bit_width() { crate::map_target!(llvm::TruncOp) } else { ext };
            let new = to.make(cr.rw.body, &[input], out, &crate::LlvmAttrs::default());
            cr.replace_box(op, new);
        }
        true
    }

    #[convert(index::CastSOp)]
    fn casts<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: index::CastSOp<'a>) -> bool {
        Self::cast(cr, op, operands, crate::map_target!(llvm::SExtOp))
    }

    #[convert(index::CastUOp)]
    fn castu<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: index::CastUOp<'a>) -> bool {
        Self::cast(cr, op, operands, crate::map_target!(llvm::ZExtOp))
    }

    #[convert(index::CmpOp)]
    fn cmp<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], cmp: index::CmpOp<'a>) -> bool {
        let Some([l, r]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 2]>::try_from(v).ok()) else { return false };
        let pred = match &cmp.pred {
            Attribute::Extended { ext, .. } => {
                let body = ext.inner().unwrap_or("");
                let name = body.rsplit(' ').next().unwrap_or(body);
                ["eq", "ne", "slt", "sle", "sgt", "sge", "ult", "ule", "ugt", "uge"].iter().position(|p| *p == name).unwrap_or(0) as i64
            }
            _ => return false,
        };
        cr.replace_by(op, llvm::ICmpOp { lhs: l, rhs: r, predicate: llvm::ICmpPredicate::try_from((pred) as i64).expect("case"), lhs_ty: cr.ty(l), res: Type::I1, ..Default::default() });
        true
    }

    #[convert(index::SizeOfOp)]
    fn sizeof(b: &mut Ll<'_, '_, '_, '_>) -> ValueId {
        let bits = b.ty.bit_width().unwrap_or(64) as i64;
        b.int(bits)
    }

    #[convert(index::ConstantOp)]
    fn constant<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], constant: index::ConstantOp<'a>) -> bool {
        let Some(tc) = cr.type_converter() else { return false };
        let Some(ty) = tc.convert(&Type::Index) else { return false };
        let w = ty.bit_width().unwrap_or(64);
        let v = mlirformat::ApInt::new(64, i128::from(constant.value));
        let value: Attribute = mlirformat::Const::int(v.trunc(w), ty.clone()).into();
        cr.replace_by(op, llvm::ConstantOp { value, res: ty, ..Default::default() });
        true
    }
}
