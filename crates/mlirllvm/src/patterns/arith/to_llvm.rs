use alloc::vec;
use alloc::vec::Vec;

use crate::{map_to_llvm, MapFlags};
use crate::{ops, patterns};
use mlirformat::arith::CmpIPredicate;
use mlirformat::{arith, Attribute, NamedAttr, Type};

use crate::llvm_fastmath;
use crate::{ConversionRewriter, OpData, OpId, ValueId};
use mlirformat::{ApInt, Const, Scalar};
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;

struct Ar<'c, 'r, 'a, 'p> {
    cr: &'c mut ConversionRewriter<'r, 'a, 'p>,
    ty: Type<'a>,
}

impl Ar<'_, '_, '_, '_> {
    fn int(&mut self, v: i128) -> ValueId {
        let ty = self.ty.clone();
        let e = ty.element_type().clone();
        let w = e.int_width().map_or(64, |w| w.0);
        let value: Attribute = match &ty {
            Type::Shaped(_) => Const::splat(Scalar::Int(ApInt::new(w, v)), ty.clone()).into(),
            _ => Const::int(ApInt::new(w, v), e).into(),
        };
        self.cr.emit(arith::Constant::new(value, ty))
    }

    fn cmp(&mut self, pred: i64, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone().with_element(Type::I1);
        self.cr.build(OpData::build("arith.cmpi").operands(&[l, r]).with("predicate", Attribute::i64(pred)), ty)
    }

    fn arith(&mut self, name: &str, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        self.cr.build(OpData::build(name).operands(&[l, r]), ty)
    }

    fn add(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.arith("arith.addi", l, r)
    }

    fn sub(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.arith("arith.subi", l, r)
    }

    fn mul(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.arith("arith.muli", l, r)
    }

    fn div(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.arith("arith.divsi", l, r)
    }

    fn divui(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.arith("arith.divui", l, r)
    }

    fn and(&mut self, l: ValueId, r: ValueId) -> ValueId {
        self.arith("arith.andi", l, r)
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.ty.clone();
        self.cr.build(OpData::build("arith.select").operands(&[c, a, b]), ty)
    }
}

pub struct ArithToLlvm;

#[patterns(converter, builder = Self::ar)]
#[map(mlirformat::arith::TruncF => "llvm.fptrunc", via = map_to_llvm(MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::AddF => "llvm.fadd", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::AddI => "llvm.add", via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::AndI => "llvm.and", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::Bitcast => "llvm.bitcast", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::DivF => "llvm.fdiv", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::DivSI => "llvm.sdiv", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::DivUI => "llvm.udiv", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::ExtF => "llvm.fpext", via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::arith::ExtSI => "llvm.sext", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::FPToSI => "llvm.fptosi", via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::arith::FPToUI => "llvm.fptoui", via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::arith::MaximumF => "llvm.intr.maximum", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MaxNumF => "llvm.intr.maxnum", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MaxSI => "llvm.intr.smax", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MaxUI => "llvm.intr.umax", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MinimumF => "llvm.intr.minimum", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MinNumF => "llvm.intr.minnum", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MinSI => "llvm.intr.smin", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MinUI => "llvm.intr.umin", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MulF => "llvm.fmul", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::MulI => "llvm.mul", via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::NegF => "llvm.fneg", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::OrI => "llvm.or", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::RemF => "llvm.frem", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::RemSI => "llvm.srem", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::RemUI => "llvm.urem", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::Select => "llvm.select", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::ShLI => "llvm.shl", via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::ShRSI => "llvm.ashr", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::ShRUI => "llvm.lshr", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::SIToFP => "llvm.sitofp", via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::SubF => "llvm.fsub", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::SubI => "llvm.sub", via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::TruncI => "llvm.trunc", via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::XOrI => "llvm.xor", via = map_to_llvm(MapFlags::NONE))]
impl ArithToLlvm {
    #[convert("arith.bitcast", benefit = 10)]
    fn identity_bitcast(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some([src]) = ConversionRewriter::one_to_one(operands).as_deref().map(|s| <[ValueId; 1]>::try_from(s).ok()).flatten() else { return false };
        let res = cr.type_converter().and_then(|tc| tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty));
        if res.as_ref() != Some(&cr.rw.body[src].ty) {
            return false;
        }
        cr.replace_values(op, &[src]);
        true
    }

    #[convert("arith.constant")]
    fn constant(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(operands) = ConversionRewriter::one_to_one(operands) else { return false };
        let attrs = cr.all_attrs(op);
        cr.one_to_one_rewrite(op, "llvm.mlir.constant", &operands, &attrs)
    }

    fn nneg_cast(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], to: &str) -> bool {
        if to == "llvm.uitofp" && cr.unsupported_fp_op(op) {
            return false;
        }
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let attrs = cr.all_attrs(op);
        cr.vector_one_to_one(op, to, &ops, &attrs)
    }

    #[convert("arith.extui")]
    fn extui(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::nneg_cast(cr, op, operands, "llvm.zext")
    }

    #[convert("arith.uitofp")]
    fn uitofp(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::nneg_cast(cr, op, operands, "llvm.uitofp")
    }

    fn index_cast(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], ext: &str) -> bool {
        let Some([src]) = ConversionRewriter::one_to_one(operands).and_then(|s| <[ValueId; 1]>::try_from(s).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let b = &*cr.rw.body;
        let res_ty = b[b[op].results[0]].ty.clone();
        let in_ty = b[b[op].operands()[0]].ty.clone();
        if matches!(&in_ty, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::MemRef) {
            cr.replace_values(op, &[src]);
            return true;
        }
        let nneg = ext == "llvm.zext" && b[op].get("nonNeg").is_some();
        let (Some(t), Some(s)) = (tc.convert(res_ty.element_type()), tc.convert(in_ty.element_type())) else { return false };
        let (tb, sb) = (t.bit_width(), s.bit_width());
        if tb == sb {
            cr.replace_values(op, &[src]);
            return true;
        }
        let name = if tb < sb { "llvm.trunc" } else { ext };
        let data = |p: &[ValueId]| {
            let d = OpData::build(name).operands(p);
            if nneg && tb > sb { d.flag("nonNeg") } else { d }
        };
        if !matches!(LlvmType::try_from(&cr.rw.body[src].ty), Ok(LlvmType::Array(..))) {
            let Some(target) = tc.convert(&res_ty) else { return false };
            cr.replace_new(op, data(&[src]), &[target]);
            return true;
        }
        if !matches!(res_ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &[src], |cr, ty, p| cr.build(data(p), ty))
    }

    #[convert("arith.index_cast")]
    fn index_cast_si(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::index_cast(cr, op, operands, "llvm.sext")
    }

    #[convert("arith.index_castui")]
    fn index_cast_ui(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::index_cast(cr, op, operands, "llvm.zext")
    }

    #[convert("arith.subui_extended")]
    fn subui_extended(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::with_overflow(cr, op, operands, "llvm.intr.usub.with.overflow")
    }

    #[convert("arith.convertf")]
    fn convertf(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        if cr.unsupported_fp_op(op) {
            return false;
        }
        let Some([src]) = ConversionRewriter::one_to_one(operands).and_then(|s| <[ValueId; 1]>::try_from(s).ok()) else { return false };
        let Some(target) = cr.converted_result(op) else { return false };
        if !matches!(LlvmType::try_from(&cr.rw.body[src].ty), Ok(LlvmType::Array(..))) {
            let r = Self::via_f32(cr, target, src);
            cr.replace_values(op, &[r]);
            return true;
        }
        let res_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        if !matches!(res_ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &[src], |cr, ty, p| Self::via_f32(cr, ty, p[0]))
    }

    fn via_f32<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, ty: Type<'a>, v: ValueId) -> ValueId {
        let f32_ty = ty.with_element(Type::Float(mlirformat::FloatKind::F32));
        let ext = cr.build(OpData::build("llvm.fpext").operands(&[v]), f32_ty);
        cr.build(OpData::build("llvm.fptrunc").operands(&[ext]), ty)
    }

    #[convert("arith.addui_extended")]
    fn addui_extended(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::with_overflow(cr, op, operands, "llvm.intr.uadd.with.overflow")
    }

    fn with_overflow(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], intr: &str) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        if !LlvmType::compatible(&ty) || matches!(LlvmType::try_from(&ty), Ok(LlvmType::Array(..))) {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let b = &*cr.rw.body;
        let (sum_ty, ovf_ty) = (b[b[op].results[0]].ty.clone(), b[b[op].results[1]].ty.clone());
        let Some(ovf) = tc.convert(&ovf_ty) else { return false };
        let st = LlvmType::literal(vec![sum_ty, ovf]);
        let r = cr.build(OpData::build(intr).operands(&ops), st);
        let (s, o) = (cr.extract(r, &[0]), cr.extract(r, &[1]));
        cr.replace_values(op, &[s, o]);
        true
    }

    fn mul_extended(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], signed: bool) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        if !LlvmType::compatible(&ty) || matches!(LlvmType::try_from(&ty), Ok(LlvmType::Array(..))) {
            return false;
        }
        let Some(w) = ty.bit_width() else { return false };
        let (wide, shift): (Type, Attribute) = match &ty {
            Type::Integer { .. } => (Type::int(2 * w), Const::int(ApInt::new(2 * w, w as i128), Type::int(2 * w)).into()),
            _ => {
                let wt = ty.with_element(Type::int(2 * w));
                (wt.clone(), Const::splat(Scalar::Int(ApInt::new(2 * w, w as i128)), wt).into())
            }
        };
        let ext = if signed { "llvm.sext" } else { "llvm.zext" };
        let l = cr.build(OpData::build(ext).operands(&[ops[0]]), wide.clone());
        let r = cr.build(OpData::build(ext).operands(&[ops[1]]), wide.clone());
        let m = cr.build(OpData::build("llvm.mul").operands(&[l, r]), wide.clone());
        let low = cr.build(OpData::build("llvm.trunc").operands(&[m]), ty.clone());
        let s = cr.llvm_constant(shift, wide.clone());
        let h = cr.build(OpData::build("llvm.lshr").operands(&[m, s]), wide);
        let high = cr.build(OpData::build("llvm.trunc").operands(&[h]), ty);
        cr.replace_values(op, &[low, high]);
        true
    }

    #[convert("arith.mulsi_extended")]
    fn mulsi_extended(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::mul_extended(cr, op, operands, true)
    }

    #[convert("arith.mului_extended")]
    fn mului_extended(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::mul_extended(cr, op, operands, false)
    }

    fn cmp(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], float: bool) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        if float && cr.unsupported_float(&cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone()) {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let b = &*cr.rw.body;
        let res_ty = b[b[op].results[0]].ty.clone();
        let pred = b[op].get("predicate").unwrap_or(Attribute::i64(0));
        let fmf = float.then(|| llvm_fastmath(b[op].get("fastmath").as_ref()));
        let name = if float { "llvm.fcmp" } else { "llvm.icmp" };
        let data = |operands: &[ValueId]| {
            let mut d = OpData::build(name).operands(operands).with("predicate", pred.clone());
            if let Some(f) = &fmf {
                d = d.with("fastmathFlags", f.clone());
            }
            d
        };
        if !matches!(LlvmType::try_from(&cr.rw.body[ops[0]].ty), Ok(LlvmType::Array(..))) {
            let Some(t) = tc.convert(&res_ty) else { return false };
            cr.replace_new(op, data(&ops), &[t]);
            return true;
        }
        if !matches!(res_ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &ops, |cr, ty, p| cr.build(data(p), ty))
    }

    #[convert("arith.cmpi")]
    fn cmpi(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::cmp(cr, op, operands, false)
    }

    #[convert("arith.cmpf")]
    fn cmpf(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::cmp(cr, op, operands, true)
    }

    fn ar<'c, 'r, 'a, 'p>(cr: &'c mut ConversionRewriter<'r, 'a, 'p>, op: OpId) -> Ar<'c, 'r, 'a, 'p> {
        let ty = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        Ar { cr, ty }
    }

    #[convert("arith.ceildivui", untyped)]
    #[ops(b)]
    fn ceildivui(b: &mut Ar<'_, '_, '_, '_>, x: ValueId, y: ValueId) -> ValueId {
        let zero = b.int(0);
        let is_zero = b.cmp(CmpIPredicate::eq as i64, x, zero);
        let one = b.int(1);
        let q = b.divui(x - one, y);
        b.select(is_zero, zero, q + one)
    }

    #[convert("arith.ceildivsi", untyped)]
    #[ops(b)]
    fn ceildivsi(b: &mut Ar<'_, '_, '_, '_>, x: ValueId, y: ValueId) -> ValueId {
        let zero = b.int(0);
        let one = b.int(1);
        let q = x / y;
        let inexact = b.cmp(CmpIPredicate::ne as i64, x, q * y);
        let same_sign = b.cmp(CmpIPredicate::eq as i64, b.cmp(CmpIPredicate::slt as i64, x, zero), b.cmp(CmpIPredicate::slt as i64, y, zero));
        let cond = inexact & same_sign;
        b.select(cond, q + one, q)
    }

    #[convert("arith.floordivsi", untyped)]
    #[ops(b)]
    fn floordivsi(b: &mut Ar<'_, '_, '_, '_>, x: ValueId, y: ValueId) -> ValueId {
        let q = x / y;
        let inexact = b.cmp(CmpIPredicate::ne as i64, x, q * y);
        let zero = b.int(0);
        let opposite = b.cmp(CmpIPredicate::ne as i64, b.cmp(CmpIPredicate::slt as i64, x, zero), b.cmp(CmpIPredicate::slt as i64, y, zero));
        let cond = inexact & opposite;
        let minus_one = b.int(-1);
        b.select(cond, q + minus_one, q)
    }

    #[convert("arith.truncf")]
    fn truncf(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::constrained(cr, op, operands, "llvm.intr.experimental.constrained.fptrunc")
    }

    #[convert("arith.addf")]
    fn constrained_addf(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::constrained(cr, op, operands, "llvm.intr.experimental.constrained.fadd")
    }

    #[convert("arith.subf")]
    fn constrained_subf(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::constrained(cr, op, operands, "llvm.intr.experimental.constrained.fsub")
    }

    #[convert("arith.mulf")]
    fn constrained_mulf(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::constrained(cr, op, operands, "llvm.intr.experimental.constrained.fmul")
    }

    #[convert("arith.divf")]
    fn constrained_divf(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::constrained(cr, op, operands, "llvm.intr.experimental.constrained.fdiv")
    }

    pub(crate) fn constrained(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], intr: &str) -> bool {
        let Some(mode) = cr.rw.body[op].get("roundingmode") else { return false };
        if cr.unsupported_fp_op(op) {
            return false;
        }
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let llvm_mode = match mode {
            Attribute::Int { lit, .. } => match &*lit {
                "1" => 3,
                "2" => 2,
                "3" => 0,
                "4" => 4,
                _ => 1,
            },
            _ => 1,
        };
        let mut attrs: Vec<NamedAttr> = cr.all_attrs(op).into_iter().filter(|a| a.name != "roundingmode" && a.name != "fastmath").collect();
        attrs.push(NamedAttr { name: "roundingmode".into(), value: Some(Attribute::i64(llvm_mode)) });
        attrs.push(NamedAttr { name: "fpExceptionBehavior".into(), value: Some(Attribute::i64(0)) });
        cr.vector_one_to_one(op, intr, &ops, &attrs)
    }
}
