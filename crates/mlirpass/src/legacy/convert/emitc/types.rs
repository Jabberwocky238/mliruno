use alloc::vec;

use mlirformat::emitc::{self, CmpPredicate};
use mlirformat::{Attribute, Shaped, ShapedKind, Signedness, Type};
use mlirformat::emitc_types::EmitcType;

use crate::{ConversionRewriter, MemrefLayout, Rewriter, TypeConverter, ValueId};
use mlirformat::builtin;

pub struct Emitc;

impl Emitc {
    pub fn memref_legal(s: &Shaped<'_>) -> bool {
        let dims = s.dims().unwrap_or_default();
        s.kind == ShapedKind::MemRef && s.shape.is_some() && dims.iter().all(|d| *d > 0) && s.identity_layout()
    }

    pub fn memref_conversions(tc: &mut TypeConverter<'_>, size_t: bool) {
        tc.conversion_with(move |convert, t| match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && Self::memref_legal(s) => {
                let elem = match &*s.elem {
                    Type::Index if size_t => EmitcType::size_t(),
                    e => match convert(e) {
                        Some(c) => c,
                        None => return Some(None),
                    },
                };
                let dims = s.dims().unwrap_or_default();
                Some(Some(vec![if dims.is_empty() { EmitcType::ptr(&elem) } else { EmitcType::array(&dims, &elem) }]))
            }
            _ => None,
        });
        tc.source(|rw, ty, inputs| Self::cast(rw, ty, inputs));
        tc.target(|rw, tys, inputs, _| match tys {
            [ty] => Self::cast(rw, ty, inputs).map(|v| vec![v]),
            _ => None,
        });
    }

    pub fn i1(t: &Type<'_>) -> bool {
        matches!(t, Type::Integer { width: 1, .. })
    }

    pub fn signedness<'a>(t: &Type<'a>, unsigned: bool) -> Type<'a> {
        match t {
            Type::Integer { signedness, width } if (*signedness == Signedness::Unsigned) != unsigned => {
                Type::Integer { signedness: if unsigned { Signedness::Unsigned } else { Signedness::Signed }, width: *width }
            }
            t if EmitcType::pointer_wide(t) && (EmitcType::kind(t) == Some("size_t")) != unsigned => {
                if unsigned { EmitcType::size_t() } else { EmitcType::ptrdiff_t() }
            }
            t => t.clone(),
        }
    }

    pub fn unsigned<'a>(width: u32) -> Type<'a> {
        Type::Integer { signedness: Signedness::Unsigned, width }
    }

    pub fn width(t: &Type<'_>) -> u32 {
        match t {
            Type::Integer { width, .. } => *width,
            _ => 0,
        }
    }

    pub fn int<'a>(v: i64, ty: Type<'a>) -> Attribute<'a> {
        Attribute::Int { lit: mlirformat::Str::Owned(alloc::format!("{v}")), ty: Some(ty) }
    }

    fn cast<'a>(rw: &mut Rewriter<'_, 'a>, ty: &Type<'a>, inputs: &[ValueId]) -> Option<ValueId> {
        let [_] = inputs else { return None };
        let c = { let o_: &[ValueId] = inputs; rw.emit(builtin::UnrealizedConversionCast { inputs: o_[0..].to_vec(), input_types: rw.body.types(&o_[0..]), outputs: (core::slice::from_ref(ty)).to_vec(), ..Default::default() }) };
        Some(rw.body[c].results[0])
    }

    pub fn converter<'c>(supported_only: bool) -> TypeConverter<'c> {
        let mut tc = TypeConverter::default();
        if supported_only {
            tc.conversion(|t| Some(EmitcType::supported(t).then(|| vec![t.clone()])));
        } else {
            tc.conversion(|t| Some(Some(vec![t.clone()])));
        }
        tc
    }

    pub fn type_converter<'c>(size_t: bool) -> TypeConverter<'c> {
        let mut tc = Self::converter(true);
        Self::memref_conversions(&mut tc, size_t);
        tc
    }

    pub fn size_t_conversions(tc: &mut TypeConverter<'_>) {
        tc.conversion(|t| matches!(t, Type::Index).then(|| Some(vec![EmitcType::size_t()])));
        tc.source(|rw, ty, inputs| Self::cast(rw, ty, inputs));
        tc.target(|rw, tys, inputs, _| match tys {
            [ty] => Self::cast(rw, ty, inputs).map(|v| vec![v]),
            _ => None,
        });
    }
}

/// emitc ops built with a conversion rewriter.
pub trait EmitcBuild<'a> {
    /// The result of a `T` of `operands` and result type `ty`
    fn emitc(&mut self, operands: &[ValueId], ty: Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId;
    fn emitc_constant(&mut self, value: Attribute<'a>, ty: Type<'a>) -> ValueId;
    fn emitc_cmp(&mut self, pred: CmpPredicate, l: ValueId, r: ValueId) -> ValueId;
    fn emitc_cast(&mut self, v: ValueId, ty: Type<'a>) -> ValueId;
}

impl<'a> EmitcBuild<'a> for ConversionRewriter<'_, 'a, '_> {
    fn emitc(&mut self, operands: &[ValueId], ty: Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId {
        let op = to.make(&self.rw.body, operands, ty);
        self.emit_box(op)
    }

    fn emitc_constant(&mut self, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
        self.emit(emitc::ConstantOp { value, result: ty, ..Default::default() })
    }

    fn emitc_cmp(&mut self, pred: CmpPredicate, l: ValueId, r: ValueId) -> ValueId {
        let (lt, rt) = (self.ty(l), self.ty(r));
        self.emit(emitc::CmpOp { lhs: l, rhs: r, predicate: pred, lhs_ty: lt, rhs_ty: rt, result: Type::int(1), ..Default::default() })
    }

    fn emitc_cast(&mut self, v: ValueId, ty: Type<'a>) -> ValueId {
        let from = self.ty(v);
        self.rw.emit_or_fold(emitc::CastOp { source: v, source_ty: from, dest: ty, ..Default::default() })[0]
    }
}
