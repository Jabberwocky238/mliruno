use alloc::vec;
use alloc::vec::Vec;

use crate::patterns;
use mlirformat::arith::{CmpFPredicate, CmpIPredicate, RoundingMode};
use mlirformat::{ApFloat, ApInt, Attribute, Const, FloatKind, NamedAttr, Scalar, ShapedKind, Type};

use crate::{ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{arith, spirv};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy)]
pub struct ArithSpirvOptions {
    pub no_wrap: bool,
    pub emulate_floats: bool,
}

pub struct ArithToSpirv;

/// Building the spirv forms of arith values with a conversion rewriter.
pub trait ArithSpirvBuild<'a> {
    fn spirv_int_like(&mut self, ty: &Type<'a>, v: i64) -> ValueId;
}

impl<'a> ArithSpirvBuild<'a> for ConversionRewriter<'_, 'a, '_> {
    fn spirv_int_like(&mut self, ty: &Type<'a>, v: i64) -> ValueId {
        let attr = ArithToSpirv::splat(ty, |e| match e {
            Type::Float(k) => Scalar::Float(ApFloat::from_f64(*k, v as f64).expect("a float")),
            e => Scalar::Int(ApInt::new(e.bit_width().unwrap_or(32), i128::from(v))),
        });
        self.spirv_const(ty.clone(), attr)
    }
}

impl ArithToSpirv {
    fn is_bool(t: &Type<'_>) -> bool {
        *t == Type::I1 || matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector && *s.elem == Type::I1)
    }

    pub(crate) fn splat<'a>(ty: &Type<'a>, f: impl Fn(&Type<'a>) -> Scalar) -> Attribute<'a> {
        match ty {
            Type::Shaped(s) => {
                let v = f(&s.elem);
                if *s.elem == Type::I1 {
                    return Const::splat(v, ty.clone()).into();
                }
                Const::splat(v, ty.clone()).into()
            }
            t if *t == Type::I1 => Attribute::Bool(matches!(f(t), Scalar::Int(i) if i.bits() != 0)),
            t => Const::scalar(f(t), t.clone()).into(),
        }
    }

    fn const_int<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>, v: u64) -> Option<ValueId> {
        let int_or_vector = match ty {
            Type::Shaped(s) => s.kind == ShapedKind::Vector,
            t => matches!(t, Type::Integer { .. }),
        };
        if !int_or_vector {
            return None;
        }
        let attr = Self::splat(ty, |e| Scalar::Int(ApInt::from_bits(e.bit_width().unwrap_or(32), u128::from(v))));
        Some(cr.spirv_const(ty.clone(), attr))
    }

    fn result_ty<'a>(cr: &Cr<'_, 'a, '_>, op: OpId) -> Option<Type<'a>> {
        let r = cr.rw.body[op].results[0];
        cr.converted(&cr.rw.body[r].ty)
    }

    fn src_ty<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, i: usize) -> Type<'a> {
        let v = cr.rw.body[op].operands()[i];
        cr.rw.body[v].ty.clone()
    }

    fn unsigned_emulated<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, dst: &Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        let src = cr.rw.body[r].ty.clone();
        to.unsigned && *src.element_type() != Type::Index && src != *dst
    }

    /// `op` as the elementwise spirv op `T` of the same operands
    pub(crate) fn elementwise<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        Self::decorated(cr, op, operands, to, false)
    }

    /// [`ArithToSpirv::elementwise`], `op`'s overflow flags as spirv's wrap decorations when the
    /// options keep them
    fn wrapping<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, o: ArithSpirvOptions) -> bool {
        Self::decorated(cr, op, operands, to, o.no_wrap)
    }

    fn decorated<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, no_wrap: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if ops.first().is_some_and(|v| Self::is_bool(&cr.rw.body[*v].ty)) {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        if Self::unsigned_emulated(cr, op, &dst, to) {
            return false;
        }
        let mut decorations = Vec::new();
        if no_wrap {
            if cr.rw.body.arith_overflow_has(op, "nsw") {
                decorations.push(NamedAttr::of("no_signed_wrap", Attribute::Unit));
            }
            if cr.rw.body.arith_overflow_has(op, "nuw") {
                decorations.push(NamedAttr::of("no_unsigned_wrap", Attribute::Unit));
            }
        }
        let new = to.make(&cr.rw.body, &ops, dst);
        let n = cr.rw.emit_box(new);
        for d in decorations {
            cr.rw.body[n].set(&d.name, d.value.unwrap_or(Attribute::Unit));
        }
        let v = cr.rw.body[n].results[0];
        cr.replace_values(op, &[v]);
        true
    }

    fn fastmath_nnan(cr: &Cr<'_, '_, '_>, op: OpId) -> bool {
        cr.rw.body.arith_fastmath_has(op, "nnan")
    }

    fn fit_int(v: ApInt, width: u32) -> Option<ApInt> {
        let s = v.signed();
        let unsigned_fits = v.bits() >> width.min(127) == 0 || width >= v.width;
        let signed_fits = width >= 128 || (s >= -(1i128 << (width - 1)) && s < (1i128 << (width - 1)));
        (unsigned_fits || signed_fits).then(|| ApInt::new(width, s))
    }

    fn fit_f32(f: ApFloat) -> Option<ApFloat> {
        let g = f.convert(FloatKind::F32)?;
        (g.to_f64() == f.to_f64() || f.to_f64().is_nan()).then_some(g)
    }
}

#[patterns(converter, options = ArithSpirvOptions)]
#[map(arith::AddI => spirv::IAddOp, via = Self::wrapping)]
#[map(arith::SubI => spirv::ISubOp, via = Self::wrapping)]
#[map(arith::MulI => spirv::IMulOp, via = Self::wrapping)]
#[map(arith::ShLI => spirv::ShiftLeftLogicalOp, via = Self::wrapping)]
#[map(arith::DivUI => spirv::UDivOp, via = Self::elementwise)]
#[map(arith::DivSI => spirv::SDivOp, via = Self::elementwise)]
#[map(arith::RemUI => spirv::UModOp, via = Self::elementwise)]
#[map(arith::ShRUI => spirv::ShiftRightLogicalOp, via = Self::elementwise)]
#[map(arith::ShRSI => spirv::ShiftRightArithmeticOp, via = Self::elementwise)]
#[map(arith::NegF => spirv::FNegateOp, via = Self::elementwise)]
#[map(arith::AddF => spirv::FAddOp, via = Self::elementwise)]
#[map(arith::SubF => spirv::FSubOp, via = Self::elementwise)]
#[map(arith::MulF => spirv::FMulOp, via = Self::elementwise)]
#[map(arith::DivF => spirv::FDivOp, via = Self::elementwise)]
#[map(arith::RemF => spirv::FRemOp, via = Self::elementwise)]
#[map(arith::AddI => spirv::LogicalNotEqualOp, via = Self::bool_op, benefit = 2)]
#[map(arith::SubI => spirv::LogicalNotEqualOp, via = Self::bool_op, benefit = 2)]
#[map(arith::MulI => spirv::LogicalAndOp, via = Self::bool_op, benefit = 2)]
#[map(arith::DivUI => spirv::LogicalAndOp, via = Self::bool_op, benefit = 2)]
#[map(arith::DivSI => spirv::LogicalAndOp, via = Self::bool_op, benefit = 2)]
#[map(arith::MaxSI => spirv::LogicalAndOp, via = Self::bool_op, benefit = 2)]
#[map(arith::MaxUI => spirv::LogicalOrOp, via = Self::bool_op, benefit = 2)]
#[map(arith::MinSI => spirv::LogicalOrOp, via = Self::bool_op, benefit = 2)]
#[map(arith::MinUI => spirv::LogicalAndOp, via = Self::bool_op, benefit = 2)]
#[map(arith::MaxSI => spirv::GLSMaxOp, via = Self::elementwise)]
#[map(arith::MaxUI => spirv::GLUMaxOp, via = Self::elementwise)]
#[map(arith::MinSI => spirv::GLSMinOp, via = Self::elementwise)]
#[map(arith::MinUI => spirv::GLUMinOp, via = Self::elementwise)]
#[map(arith::MaxSI => spirv::CLSMaxOp, via = Self::elementwise)]
#[map(arith::MaxUI => spirv::CLUMaxOp, via = Self::elementwise)]
#[map(arith::MinSI => spirv::CLSMinOp, via = Self::elementwise)]
#[map(arith::MinUI => spirv::CLUMinOp, via = Self::elementwise)]
#[map(arith::ShLI => spirv::LogicalAndOp, via = Self::bool_and_not, benefit = 2)]
#[map(arith::ShRUI => spirv::LogicalAndOp, via = Self::bool_and_not, benefit = 2)]
#[map(arith::RemUI => spirv::LogicalAndOp, via = Self::bool_and_not, benefit = 2)]
#[map(arith::RemSI => spirv::LogicalAndOp, via = Self::bool_and_not, benefit = 2)]
#[map(arith::RemSI => spirv::GLSAbsOp, via = Self::remsi)]
#[map(arith::RemSI => spirv::CLSAbsOp, via = Self::remsi)]
#[map(arith::AndI => spirv::LogicalAndOp, via = Self::bitwise(true))]
#[map(arith::OrI => spirv::LogicalOrOp, via = Self::bitwise(true))]
#[map(arith::AndI => spirv::BitwiseAndOp, via = Self::bitwise(false))]
#[map(arith::OrI => spirv::BitwiseOrOp, via = Self::bitwise(false))]
#[map(arith::XOrI => spirv::LogicalNotEqualOp, via = Self::bitwise(true))]
#[map(arith::XOrI => spirv::BitwiseXorOp, via = Self::bitwise(false))]
#[map(arith::UIToFP => spirv::SelectOp, via = Self::from_i1)]
#[map(arith::ExtUI => spirv::SelectOp, via = Self::from_i1)]
#[map(arith::IndexCast => spirv::SelectOp, via = Self::from_i1)]
#[map(arith::ExtUI => spirv::BitwiseAndOp, via = Self::ext_trunc)]
#[map(arith::TruncI => spirv::BitwiseAndOp, via = Self::ext_trunc)]
#[map(arith::ExtF => spirv::FConvertOp, via = Self::cast(None))]
#[map(arith::TruncF => spirv::FConvertOp, via = Self::cast(None))]
#[map(arith::UIToFP => spirv::ConvertUToFOp, via = Self::cast(Some(false)))]
#[map(arith::SIToFP => spirv::ConvertSToFOp, via = Self::cast(Some(true)))]
#[map(arith::FPToUI => spirv::ConvertFToUOp, via = Self::cast(None))]
#[map(arith::FPToSI => spirv::ConvertFToSOp, via = Self::cast(None))]
#[map(arith::IndexCast => spirv::SConvertOp, via = Self::cast(None))]
#[map(arith::IndexCastUI => spirv::UConvertOp, via = Self::cast(None))]
#[map(arith::Bitcast => spirv::BitcastOp, via = Self::cast(None))]
#[map(arith::AddUIExtended => spirv::IAddCarryOp, via = Self::carry)]
#[map(arith::SubUIExtended => spirv::ISubBorrowOp, via = Self::carry)]
#[map(arith::MulSIExtended => spirv::SMulExtendedOp, via = Self::mul_extended)]
#[map(arith::MulUIExtended => spirv::UMulExtendedOp, via = Self::mul_extended)]
#[map(arith::MaximumF => spirv::GLFMaxOp, via = Self::min_max(true))]
#[map(arith::MinimumF => spirv::GLFMinOp, via = Self::min_max(true))]
#[map(arith::MaxNumF => spirv::GLNMaxOp, via = Self::min_max(false))]
#[map(arith::MinNumF => spirv::GLNMinOp, via = Self::min_max(false))]
#[map(arith::MaximumF => spirv::CLFMaxOp, via = Self::min_max(true))]
#[map(arith::MinimumF => spirv::CLFMinOp, via = Self::min_max(true))]
#[map(arith::MaxNumF => spirv::CLFMaxOp, via = Self::min_max(false))]
#[map(arith::MinNumF => spirv::CLFMinOp, via = Self::min_max(false))]
impl ArithToSpirv {
    /// `op` on booleans as the logical op `T`
    fn bool_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::is_bool(&cr.rw.body[ops[0]].ty) {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let v = cr.emit_box(to.make(&cr.rw.body, &ops, dst));
        cr.replace_values(op, &[v]);
        true
    }

    /// `op` on booleans as `l && !r`
    fn bool_and_not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::is_bool(&cr.rw.body[ops[0]].ty) {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let not = cr.emit(spirv::LogicalNotOp { operand: ops[1], operand_ty: cr.ty(ops[1]), result: dst.clone(), ..Default::default() });
        let v = cr.emit_box(to.make(&cr.rw.body, &[ops[0], not], dst));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::ShRSI, benefit = 2)]
    fn bool_shrsi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, _: arith::ShRSI<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::is_bool(&cr.rw.body[ops[0]].ty) {
            return false;
        }
        cr.replace_values(op, &[ops[0]]);
        true
    }

    #[convert(arith::Constant)]
    fn constant_composite<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: ArithSpirvOptions, k: arith::Constant<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        let src = cr.rw.body[r].ty.clone();
        let Type::Shaped(s) = &src else { return false };
        if src.element_count() == Some(1) || s.kind == ShapedKind::MemRef {
            return false;
        }
        let Some(dst) = cr.converted(&src) else { return false };
        let value = k.value;
        let Some(c) = Const::try_from(&value).ok().or_else(|| cr.rw.body.resource_const(&value)) else { return false };
        let n = src.element_count().unwrap_or(0) as i64;
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        let mut attr_ty = src.clone();
        if rank > 1 {
            if s.kind != ShapedKind::Tensor {
                return false;
            }
            attr_ty = Type::tensor(&[n], (*s.elem).clone());
        }
        let src_elem = (*s.elem).clone();
        let dst_elem = match mlirformat::spirv_types::SpirvType::try_from(&dst) {
            Ok(st) => st.element().cloned().unwrap_or(Type::NoneType),
            Err(()) => dst.element_type().clone(),
        };
        let mut values = c.values.clone();
        if src_elem != dst_elem {
            if src_elem == Type::I1 {
                return false;
            }
            let mut out = Vec::new();
            for i in 0..n as usize {
                out.push(match c.at(i) {
                    Scalar::Float(f) if o.emulate_floats && src_elem.bit_width() == Some(8) && matches!(dst_elem, Type::Integer { .. }) => Scalar::Int(ApInt::from_bits(8, u128::from(f.bits))),
                    Scalar::Float(f) if dst_elem == Type::Float(FloatKind::F32) => match Self::fit_f32(f) {
                        Some(g) => Scalar::Float(g),
                        None => return false,
                    },
                    Scalar::Float(_) => return false,
                    Scalar::Int(i) => match Self::fit_int(i, dst_elem.bit_width().unwrap_or(32)) {
                        Some(j) => Scalar::Int(j),
                        None => return false,
                    },
                    Scalar::Complex(..) | Scalar::ComplexFloat(..) | Scalar::Wide(_) => return false,
                });
            }
            values = out;
            attr_ty = match &attr_ty {
                Type::Shaped(a) => Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { elem: dst_elem.clone().into(), ..*a.clone() })),
                t => t.clone(),
            };
        } else if c.is_splat() {
            values = vec![c.values[0]];
        }
        let attr: Attribute<'a> = Const { ty: attr_ty, values, elements: true }.into();
        let v = cr.spirv_const(dst, attr);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::Constant)]
    fn constant_scalar<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: ArithSpirvOptions, k: arith::Constant<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        let mut src = cr.rw.body[r].ty.clone();
        let mut value = k.value;
        if let Type::Shaped(s) = &src {
            if src.element_count() != Some(1) {
                return false;
            }
            src = (*s.elem).clone();
            let Ok(c) = Const::try_from(&value) else { return false };
            value = Const::scalar(c.at(0), src.clone()).into();
        }
        if !matches!(src, Type::Integer { .. } | Type::Index | Type::Float(_)) {
            return false;
        }
        let Some(dst) = cr.converted(&src) else { return false };
        let attr: Attribute<'a> = match (&src, Const::try_from(&value).ok().map(|c| c.at(0))) {
            (Type::Float(_), Some(Scalar::Float(f))) => {
                if o.emulate_floats && src.bit_width() == Some(8) && dst.bit_width() == Some(8) && matches!(dst, Type::Integer { .. }) {
                    Attribute::integer(i128::from(f.bits as i8), dst.clone())
                } else if src != dst {
                    if dst != Type::Float(FloatKind::F32) {
                        return false;
                    }
                    let Some(g) = Self::fit_f32(f) else { return false };
                    Const::scalar(Scalar::Float(g), dst.clone()).into()
                } else {
                    value
                }
            }
            (t, Some(Scalar::Int(i))) if *t == Type::I1 => Attribute::Bool(i.bits() != 0),
            (_, Some(Scalar::Int(i))) => match Self::fit_int(i, dst.bit_width().unwrap_or(32)) {
                Some(j) => Attribute::integer(j.signed(), dst.clone()),
                None => return false,
            },
            _ => return false,
        };
        let v = cr.spirv_const(dst, attr);
        cr.replace_values(op, &[v]);
        true
    }

    /// `lhs % rhs` signed, through the absolute value op `T`
    fn remsi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let (lhs, rhs) = (ops[0], ops[1]);
        let ty = cr.rw.body[lhs].ty.clone();
        if Self::is_bool(&ty) {
            return false;
        }
        let la = cr.emit_box(to.make(&cr.rw.body, &[lhs], ty.clone()));
        let ra = cr.emit_box(to.make(&cr.rw.body, &[rhs], ty.clone()));
        let m = cr.emit(spirv::UModOp { operand1: la, operand2: ra, result: ty.clone(), ..Default::default() });
        let bty = Self::bool_like(&ty);
        let pos = cr.emit(spirv::IEqualOp { operand1: lhs, operand2: la, operand1_ty: cr.ty(lhs), result: bty, ..Default::default() });
        let neg = cr.emit(spirv::SNegateOp { operand: m, result: ty.clone(), ..Default::default() });
        let v = cr.emit(spirv::SelectOp { condition: pos, true_value: m, false_value: neg, condition_ty: cr.ty(pos), result: ty, ..Default::default() });
        cr.replace_values(op, &[v]);
        true
    }

    fn bool_like<'a>(t: &Type<'a>) -> Type<'a> {
        match t {
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { elem: Type::I1.into(), ..*s.clone() })),
            _ => Type::I1,
        }
    }

    /// `and`, `or`, `xor` as the spirv op `T`, `logical` on booleans, bitwise otherwise
    fn bitwise<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions, logical: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if Self::is_bool(&cr.rw.body[ops[0]].ty) != logical {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let v = cr.emit_box(to.make(&cr.rw.body, &ops, dst));
        cr.replace_values(op, &[v]);
        true
    }

    /// A boolean extended or cast to an integer: a select of 1 and 0
    fn from_i1<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::is_bool(&cr.rw.body[ops[0]].ty) {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let zero = cr.spirv_int_like(&dst, 0);
        let one = cr.spirv_int_like(&dst, 1);
        let v = cr.emit_box(to.make(&cr.rw.body, &[ops[0], one, zero], dst));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::IndexCast)]
    fn index_to_i1<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, c: arith::IndexCast<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::is_bool(&c.out) {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let in_t = cr.rw.body[ops[0]].ty.clone();
        let zero = cr.spirv_int_like(&in_t, 0);
        let v = cr.emit(spirv::INotEqualOp { operand1: zero, operand2: ops[0], operand1_ty: cr.ty(zero), result: dst, ..Default::default() });
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::ExtSI)]
    fn extsi_i1<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, _: arith::ExtSI<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::is_bool(&cr.rw.body[ops[0]].ty) {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let Some(ones) = Self::const_int(cr, &dst, u64::MAX) else { return false };
        let zero = cr.spirv_int_like(&dst, 0);
        let v = cr.emit(spirv::SelectOp { condition: ops[0], true_value: ones, false_value: zero, condition_ty: cr.ty(ops[0]), result: dst, ..Default::default() });
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::ExtSI)]
    fn extsi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, e: arith::ExtSI<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let src = cr.rw.body[ops[0]].ty.clone();
        if Self::is_bool(&src) {
            return false;
        }
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let v = if dst == src {
            let src_bw = e.in_ty.element_type().bit_width().unwrap_or(32);
            let dst_bw = e.out.element_type().bit_width().unwrap_or(32);
            let Some(shift) = Self::const_int(cr, &dst, u64::from(dst_bw - src_bw)) else { return false };
            let l = cr.emit(spirv::ShiftLeftLogicalOp { operand1: ops[0], operand2: shift, operand2_ty: cr.ty(shift), result: dst.clone(), ..Default::default() });
            cr.emit(spirv::ShiftRightArithmeticOp { operand1: l, operand2: shift, operand2_ty: cr.ty(shift), result: dst, ..Default::default() })
        } else {
            cr.emit(spirv::SConvertOp { operand: ops[0], operand_ty: cr.ty(ops[0]), result: dst, ..Default::default() })
        };
        cr.replace_values(op, &[v]);
        true
    }

    /// `extui` and `trunci`: a mask (`T`) when the converted types are the same, a conversion
    /// otherwise
    fn ext_trunc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let src = cr.rw.body[ops[0]].ty.clone();
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let ext = cr.rw.body[op].typed::<arith::ExtUI>().is_some();
        if (ext && Self::is_bool(&src)) || (!ext && Self::is_bool(&dst)) {
            return false;
        }
        let v = if dst == src {
            let bw = if ext { Self::src_ty(cr, op, 0) } else { cr.rw.body[cr.rw.body[op].results[0]].ty.clone() }.element_type().bit_width().unwrap_or(32);
            let Some(mask) = Self::const_int(cr, &dst, if bw >= 64 { u64::MAX } else { (1u64 << bw) - 1 }) else { return false };
            cr.emit_box(to.make(&cr.rw.body, &[ops[0], mask], dst))
        } else if ext {
            cr.emit(spirv::UConvertOp { operand: ops[0], operand_ty: cr.ty(ops[0]), result: dst, ..Default::default() })
        } else {
            cr.emit(spirv::SConvertOp { operand: ops[0], operand_ty: cr.ty(ops[0]), result: dst, ..Default::default() })
        };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::TruncI)]
    fn trunci_i1<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, _: arith::TruncI<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        if !Self::is_bool(&dst) {
            return false;
        }
        let src = cr.rw.body[ops[0]].ty.clone();
        let mask = cr.spirv_int_like(&src, 1);
        let masked = cr.emit(spirv::BitwiseAndOp { operand1: ops[0], operand2: mask, result: src, ..Default::default() });
        let is_one = cr.emit(spirv::IEqualOp { operand1: masked, operand2: mask, operand1_ty: cr.ty(masked), result: dst.clone(), ..Default::default() });
        let zero = cr.spirv_int_like(&dst, 0);
        let one = cr.spirv_int_like(&dst, 1);
        let v = cr.emit(spirv::SelectOp { condition: is_one, true_value: one, false_value: zero, condition_ty: cr.ty(is_one), result: dst, ..Default::default() });
        cr.replace_values(op, &[v]);
        true
    }

    /// Casts as the spirv conversion `T`; `int_to_float` says whether one of a signed (`true`) or
    /// unsigned integer
    fn cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions, int_to_float: Option<bool>) -> bool {
        let Some(mut ops) = Cr::one_to_one(operands) else { return false };
        let src = cr.rw.body[ops[0]].ty.clone();
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        if Self::is_bool(&src) || Self::is_bool(&dst) {
            return false;
        }
        if dst == src {
            cr.replace_values(op, &[ops[0]]);
            return true;
        }
        if let Some(signed) = int_to_float {
            let orig = cr.rw.body[cr.rw.body[op].operands()[0]].ty.element_type().bit_width().unwrap_or(0);
            let conv = src.element_type().bit_width().unwrap_or(0);
            if orig < conv {
                ops[0] = if signed {
                    let amount = cr.spirv_int_like(&src, i64::from(conv - orig));
                    let shl = cr.emit(spirv::ShiftLeftLogicalOp { operand1: ops[0], operand2: amount, operand2_ty: cr.ty(amount), result: src.clone(), ..Default::default() });
                    cr.emit(spirv::ShiftRightArithmeticOp { operand1: shl, operand2: amount, operand2_ty: cr.ty(amount), result: src.clone(), ..Default::default() })
                } else {
                    let mask = cr.spirv_int_like(&src, (1i64 << orig) - 1);
                    cr.emit(spirv::BitwiseAndOp { operand1: ops[0], operand2: mask, result: src.clone(), ..Default::default() })
                };
            }
        }
        let mut decorations = Vec::new();
        if let Some(m) = cr.rw.body.arith_rounding(op) {
            let mode = match m {
                RoundingMode::to_nearest_even => "RTE",
                RoundingMode::downward => "RTN",
                RoundingMode::upward => "RTP",
                RoundingMode::toward_zero => "RTZ",
                RoundingMode::to_nearest_away => return false,
            };
            decorations.push(NamedAttr::of("fp_rounding_mode", Cr::spirv_enum("fp_rounding_mode", mode)));
        }
        let new = to.make(&cr.rw.body, &ops, dst);
        let n = cr.rw.emit_box(new);
        for d in decorations {
            cr.rw.body[n].set(&d.name, d.value.unwrap_or(Attribute::Unit));
        }
        let v = cr.rw.body[n].results[0];
        cr.replace_values(op, &[v]);
        true
    }

    /// The comparison `T` of `ops`, replacing `op`
    fn compare<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, ops: &[ValueId], ty: Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> bool {
        let v = cr.emit_box(to.make(&cr.rw.body, &ops, ty));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::CmpI)]
    fn cmpi_bool<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, c: arith::CmpI<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !Self::is_bool(&c.ty) {
            return false;
        }
        let Some(dst) = cr.converted(&c.ty) else { return false };
        let b = Self::bool_like(&dst);
        match c.predicate {
            CmpIPredicate::eq => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::LogicalEqualOp)),
            CmpIPredicate::ne => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::LogicalNotEqualOp)),
            CmpIPredicate::uge | CmpIPredicate::ugt | CmpIPredicate::ule | CmpIPredicate::ult => {
                let ty = match &dst {
                    Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { elem: Type::int(32).into(), ..*s.clone() })),
                    _ => Type::int(32),
                };
                let l = cr.emit(arith::ExtUI { input: ops[0], in_ty: cr.ty(ops[0]), out: ty.clone(), ..Default::default() });
                let r = cr.emit(arith::ExtUI { input: ops[1], in_ty: cr.ty(ops[1]), out: ty.clone(), ..Default::default() });
                let v = cr.emit(arith::CmpI { predicate: c.predicate, lhs: l, rhs: r, ty, result: b, ..Default::default() });
                cr.replace_values(op, &[v]);
                true
            }
            _ => false,
        }
    }

    #[convert(arith::CmpI)]
    fn cmpi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, c: arith::CmpI<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let src = c.ty.clone();
        if Self::is_bool(&src) {
            return false;
        }
        let Some(dst) = cr.converted(&src) else { return false };
        let same_bw = src.bit_width().zip(dst.bit_width()).is_some_and(|(a, b)| a == b) || (src.element_count().is_some() && src.element_type().bit_width() == dst.element_type().bit_width());
        let unsigned = matches!(c.predicate, CmpIPredicate::ult | CmpIPredicate::ule | CmpIPredicate::ugt | CmpIPredicate::uge);
        if unsigned && *src.element_type() != Type::Index && src != dst && !same_bw {
            return false;
        }
        let b = Self::bool_like(&dst);
        match c.predicate {
            CmpIPredicate::eq => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::IEqualOp)),
            CmpIPredicate::ne => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::INotEqualOp)),
            CmpIPredicate::slt => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::SLessThanOp)),
            CmpIPredicate::sle => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::SLessThanEqualOp)),
            CmpIPredicate::sgt => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::SGreaterThanOp)),
            CmpIPredicate::sge => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::SGreaterThanEqualOp)),
            CmpIPredicate::ult => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::ULessThanOp)),
            CmpIPredicate::ule => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::ULessThanEqualOp)),
            CmpIPredicate::ugt => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::UGreaterThanOp)),
            CmpIPredicate::uge => Self::compare(cr, op, &ops, b, crate::map_target!(spirv::UGreaterThanEqualOp)),
        }
    }

    #[convert(arith::CmpF)]
    fn cmpf_kernel<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, c: arith::CmpF<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = Self::bool_like(&cr.rw.body[ops[0]].ty);
        match c.predicate {
            CmpFPredicate::ord => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::OrderedOp)),
            CmpFPredicate::uno => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::UnorderedOp)),
            _ => false,
        }
    }

    #[convert(arith::CmpF)]
    fn cmpf_nan<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, c: arith::CmpF<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ord = match c.predicate {
            CmpFPredicate::ord => true,
            CmpFPredicate::uno => false,
            _ => return false,
        };
        let ty = Self::bool_like(&cr.rw.body[ops[0]].ty);
        let v = if Self::fastmath_nnan(cr, op) {
            cr.spirv_int_like(&ty, i64::from(ord))
        } else {
            let l = cr.emit(spirv::IsNanOp { operand: ops[0], operand_ty: cr.ty(ops[0]), result: ty.clone(), ..Default::default() });
            let rr = cr.emit(spirv::IsNanOp { operand: ops[1], operand_ty: cr.ty(ops[1]), result: ty.clone(), ..Default::default() });
            let any = cr.emit(spirv::LogicalOrOp { operand1: l, operand2: rr, operand1_ty: cr.ty(l), result: ty.clone(), ..Default::default() });
            if ord { cr.emit(spirv::LogicalNotOp { operand: any, operand_ty: cr.ty(any), result: ty, ..Default::default() }) } else { any }
        };
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(arith::CmpF)]
    fn cmpf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, c: arith::CmpF<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = Self::bool_like(&cr.rw.body[ops[0]].ty);
        match c.predicate {
            CmpFPredicate::oeq => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FOrdEqualOp)),
            CmpFPredicate::ogt => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FOrdGreaterThanOp)),
            CmpFPredicate::oge => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FOrdGreaterThanEqualOp)),
            CmpFPredicate::olt => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FOrdLessThanOp)),
            CmpFPredicate::ole => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FOrdLessThanEqualOp)),
            CmpFPredicate::one => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FOrdNotEqualOp)),
            CmpFPredicate::ueq => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FUnordEqualOp)),
            CmpFPredicate::ugt => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FUnordGreaterThanOp)),
            CmpFPredicate::uge => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FUnordGreaterThanEqualOp)),
            CmpFPredicate::ult => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FUnordLessThanOp)),
            CmpFPredicate::ule => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FUnordLessThanEqualOp)),
            CmpFPredicate::une => Self::compare(cr, op, &ops, ty, crate::map_target!(spirv::FUnordNotEqualOp)),
            _ => false,
        }
    }

    /// `addui_extended`, `subui_extended` through the spirv op `T` of a pair result
    fn carry<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        let res = cr.emit_box(to.make(&cr.rw.body, &ops, Self::pair_struct(&ty)));
        let sum = Self::extract(cr, res, 0, ty.clone());
        let carry = Self::extract(cr, res, 1, ty.clone());
        let one = cr.spirv_int_like(&ty, 1);
        let c = cr.emit(spirv::IEqualOp { operand1: carry, operand2: one, operand1_ty: cr.ty(carry), result: Self::bool_like(&ty), ..Default::default() });
        cr.replace_values(op, &[sum, c]);
        true
    }

    fn pair_struct<'a>(t: &Type<'a>) -> Type<'a> {
        let m = |ty: &Type<'a>| mlirformat::spirv_types::SpirvMember { ty: ty.clone(), offset: None, decorations: Vec::new() };
        mlirformat::spirv_types::SpirvType::Struct { name: None, members: Some(vec![m(t), m(t)]), decorations: Vec::new() }.into()
    }

    fn extract<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, i: i64, ty: Type<'a>) -> ValueId {
        let vt = cr.ty(v);
        cr.emit(spirv::CompositeExtractOp::new(v, Attribute::int_array_of(32, &[i]), vt, ty))
    }

    /// `mulsi_extended`, `mului_extended` through the spirv op `T` of a pair result
    fn mul_extended<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        let res = cr.emit_box(to.make(&cr.rw.body, &ops, Self::pair_struct(&ty)));
        let lo = Self::extract(cr, res, 0, ty.clone());
        let hi = Self::extract(cr, res, 1, ty);
        cr.replace_values(op, &[lo, hi]);
        true
    }

    #[convert(arith::Select)]
    fn select<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: ArithSpirvOptions, _: arith::Select<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[1]].ty.clone();
        let v = cr.emit(spirv::SelectOp { condition: ops[0], true_value: ops[1], false_value: ops[2], condition_ty: cr.ty(ops[0]), result: ty, ..Default::default() });
        cr.replace_values(op, &[v]);
        true
    }

    /// Float min and max as the spirv op `T`; with `guard`, NaN operands propagated
    fn min_max<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], to: crate::convert::from_operands::MapTarget<'a>, _: ArithSpirvOptions, guard: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(dst) = Self::result_ty(cr, op) else { return false };
        let v = cr.emit_box(to.make(&cr.rw.body, &ops, dst.clone()));
        if !guard || Self::fastmath_nnan(cr, op) {
            cr.replace_values(op, &[v]);
            return true;
        }
        let bty = Self::bool_like(&dst);
        let ln = cr.emit(spirv::IsNanOp { operand: ops[0], operand_ty: cr.ty(ops[0]), result: bty.clone(), ..Default::default() });
        let rn = cr.emit(spirv::IsNanOp { operand: ops[1], operand_ty: cr.ty(ops[1]), result: bty, ..Default::default() });
        let s1 = cr.emit(spirv::SelectOp { condition: ln, true_value: ops[0], false_value: v, condition_ty: cr.ty(ln), result: dst.clone(), ..Default::default() });
        let s2 = cr.emit(spirv::SelectOp { condition: rn, true_value: ops[1], false_value: s1, condition_ty: cr.ty(rn), result: dst, ..Default::default() });
        cr.replace_values(op, &[s2]);
        true
    }
}
