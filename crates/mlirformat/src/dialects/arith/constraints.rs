//! arith 方言自己的结构约束（`ArithOps.td` 的谓词、`CastOpInterface`、`ArithOps.cpp` 的手写校验），
//! 写在各 op 的 `traits(..)` 里，如 `IntWider(input, out)`（SPEC 6.4）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Interners, ShapedKind, Signedness, Ty, TypeData};

use crate::shaped::Shaped;
use crate::{Constraint, OpTypes, Printer};

/// 转换类 op 的输入与输出类型（`CastOpInterface`）
struct Cast<'t> {
    itn: &'t Interners,
    src: Ty,
    dst: Ty,
}

/// 元素类型的大类
#[derive(Clone, Copy, PartialEq, Eq)]
enum Elem {
    Int,
    Index,
    Float,
}

impl<'t> Cast<'t> {
    /// 上游 `areValidCastInputsAndOutputs`：有秩 tensor 的编码相同，形状相容
    fn valid(&self) -> bool {
        let encoding = |t| Shaped::of(t, self.itn).filter(|s| s.kind == ShapedKind::Tensor && s.shape.is_some()).map(|s| s.extras);
        let same_encoding = match (encoding(self.src), encoding(self.dst)) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        };
        same_encoding && OpTypes::compatible_shapes(self.itn, [self.src, self.dst].into_iter())
    }

    /// 上游 `getTypeIfLike` / `getTypeIfLikeOrMemRef`：标量或 vector / tensor（`memref` 时也可以是 memref）的元素
    fn elem(&self, ty: Ty, memref: bool) -> Option<(Elem, Ty)> {
        if Shaped::of(ty, self.itn).is_some_and(|s| s.kind == ShapedKind::MemRef && !memref) {
            return None;
        }
        let e = Shaped::elem_of(ty, self.itn);
        let kind = match self.itn.ty_data(e) {
            TypeData::Integer { .. } => Elem::Int,
            TypeData::Index => Elem::Index,
            TypeData::Float(_) => Elem::Float,
            _ => return None,
        };
        Some((kind, e))
    }

    fn bits(&self, t: Ty) -> u32 {
        Shaped::bit_width_of(t, self.itn).unwrap_or(0)
    }

    /// 改变宽度的转换（`checkWidthChangeCast`）：元素同为 `kind`，`wider` 时结果更宽，否则更窄
    fn width_change(&self, kind: Elem, wider: bool) -> bool {
        let (Some((ks, s)), Some((kd, d))) = (self.elem(self.src, false), self.elem(self.dst, false)) else { return false };
        if !self.valid() || ks != kind || kd != kind {
            return false;
        }
        let (ws, wd) = (self.bits(s), self.bits(d));
        if wider { wd > ws } else { wd < ws }
    }

    /// 整数与浮点之间（`checkIntFloatCast`）
    fn int_float(&self, from: Elem, to: Elem) -> bool {
        self.valid() && self.elem(self.src, false).is_some_and(|e| e.0 == from) && self.elem(self.dst, false).is_some_and(|e| e.0 == to)
    }

    /// `CastOpInterface` 的检查：不相容时的报错同上游
    fn compatible(&self, ok: bool) -> Result<(), String> {
        if ok {
            return Ok(());
        }
        Err(format!("operand type '{}' and result type '{}' are cast incompatible", Printer::type_text(self.itn, self.src), Printer::type_text(self.itn, self.dst)))
    }

    /// 上游 `verifyExtOp` / `verifyTruncateOp`
    fn width_order(&self, wider: bool) -> Result<(), String> {
        let (s, d) = (Shaped::elem_of(self.src, self.itn), Shaped::elem_of(self.dst, self.itn));
        let (ws, wd) = (self.bits(s), self.bits(d));
        let text = |t| Printer::type_text(self.itn, t);
        match wider {
            true if ws >= wd => Err(format!("result type '{}' must be wider than operand type '{}'", text(d), text(s))),
            false if ws <= wd => Err(format!("result type '{}' must be shorter than operand type '{}'", text(d), text(s))),
            _ => Ok(()),
        }
    }

    /// 按 `kind` 改变宽度：先 `CastOpInterface`，再上游手写的宽度检查
    fn resize(&self, kind: Elem, wider: bool) -> Result<(), String> {
        self.compatible(self.width_change(kind, wider))?;
        self.width_order(wider)
    }
}

/// `getI1SameShape`：vector / tensor 换成 i1 元素，其余为 i1
fn i1_same_shape(itn: &Interners, ty: Ty) -> Ty {
    match Shaped::of(ty, itn) {
        Some(s) if s.kind != ShapedKind::MemRef => Shaped::with_elem(ty, Ty::I1, itn),
        _ => Ty::I1,
    }
}

/// `extui` / `extsi`：整数变宽
pub struct IntWider;

impl Constraint<(Ty, Ty)> for IntWider {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        Cast { itn, src: input, dst: out }.resize(Elem::Int, true)
    }
}

/// `trunci`：整数变窄
pub struct IntNarrower;

impl Constraint<(Ty, Ty)> for IntNarrower {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        Cast { itn, src: input, dst: out }.resize(Elem::Int, false)
    }
}

/// `extf`：浮点变宽
pub struct FloatWider;

impl Constraint<(Ty, Ty)> for FloatWider {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        Cast { itn, src: input, dst: out }.resize(Elem::Float, true)
    }
}

/// `truncf`：浮点变窄
pub struct FloatNarrower;

impl Constraint<(Ty, Ty)> for FloatNarrower {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        Cast { itn, src: input, dst: out }.resize(Elem::Float, false)
    }
}

/// `sitofp` / `uitofp`：整数到浮点
pub struct IntToFloat;

impl Constraint<(Ty, Ty)> for IntToFloat {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        let c = Cast { itn, src: input, dst: out };
        c.compatible(c.int_float(Elem::Int, Elem::Float))
    }
}

/// `fptosi` / `fptoui`：浮点到整数
pub struct FloatToInt;

impl Constraint<(Ty, Ty)> for FloatToInt {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        let c = Cast { itn, src: input, dst: out };
        c.compatible(c.int_float(Elem::Float, Elem::Int))
    }
}

/// `index_cast` / `index_castui`：一边是 index，另一边是无符号性整数（可以是 memref 的元素）
pub struct IndexCastCompatible;

impl Constraint<(Ty, Ty)> for IndexCastCompatible {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        let c = Cast { itn, src: input, dst: out };
        let signless = |t| matches!(itn.ty_data(t), TypeData::Integer { signedness: Signedness::Signless, .. });
        let ok = match (c.elem(c.src, true), c.elem(c.dst, true)) {
            (Some((ks, s)), Some((kd, d))) => c.valid() && ((ks == Elem::Index && signless(d)) || (signless(s) && kd == Elem::Index)),
            _ => false,
        };
        c.compatible(ok)
    }
}

/// `bitcast`：整数或浮点（可以是 memref 的元素），位宽相同
pub struct BitcastCompatible;

impl Constraint<(Ty, Ty)> for BitcastCompatible {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        let c = Cast { itn, src: input, dst: out };
        let ok = match (c.elem(c.src, true), c.elem(c.dst, true)) {
            (Some((ks, s)), Some((kd, d))) => c.valid() && ks != Elem::Index && kd != Elem::Index && c.bits(s) == c.bits(d),
            _ => false,
        };
        c.compatible(ok)
    }
}

/// `convertf`：浮点之间，类型不同、位宽相同
pub struct ConvertFCompatible;

impl Constraint<(Ty, Ty)> for ConvertFCompatible {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        let c = Cast { itn, src: input, dst: out };
        let ok = match (c.elem(c.src, false), c.elem(c.dst, false)) {
            (Some((Elem::Float, s)), Some((Elem::Float, d))) => c.valid() && s != d && c.bits(s) == c.bits(d),
            _ => false,
        };
        c.compatible(ok)?;
        let (s, d) = (Shaped::elem_of(c.src, itn), Shaped::elem_of(c.dst, itn));
        if s == d {
            return Err(format!("result element type '{}' must be different from operand element type '{}'", Printer::type_text(itn, d), Printer::type_text(itn, s)));
        }
        if c.bits(s) != c.bits(d) {
            return Err(format!("result element type '{}' must have the same bitwidth as operand element type '{}'", Printer::type_text(itn, d), Printer::type_text(itn, s)));
        }
        Ok(())
    }
}

/// 上游 `SameInputOutputTensorDims`：都是 tensor 时维数逐个相同（动态维只与动态维相同）
pub struct SameInputOutputTensorDims;

impl Constraint<(Ty, Ty)> for SameInputOutputTensorDims {
    fn check(itn: &Interners, (input, out): (Ty, Ty)) -> Result<(), String> {
        let dims = |t| Shaped::of(t, itn).filter(|s| s.kind == ShapedKind::Tensor).and_then(|s| s.dims()).unwrap_or_default();
        if dims(input) != dims(out) {
            return Err(String::from("failed to verify that input and output have the same tensor dimensions"));
        }
        Ok(())
    }
}

/// `cmpi` / `cmpf`：结果是与操作数同形状的 i1（ODS `TypesMatchWith`）
pub struct ResultI1SameShape;

impl Constraint<(Ty, Ty)> for ResultI1SameShape {
    fn check(itn: &Interners, (lhs, result): (Ty, Ty)) -> Result<(), String> {
        if result != i1_same_shape(itn, lhs) {
            return Err(String::from("failed to verify that result type has i1 element type and same shape as operands"));
        }
        Ok(())
    }
}

/// `select` 的条件：i1，或与结果同形状的 i1 vector / tensor（ODS `BooleanConditionOrMatchingShape` 与手写的校验）
pub struct SelectCondition;

impl Constraint<(Ty, Ty)> for SelectCondition {
    fn check(itn: &Interners, (condition, result): (Ty, Ty)) -> Result<(), String> {
        if condition == Ty::I1 {
            return Ok(());
        }
        if condition != i1_same_shape(itn, result) {
            return Err(String::from("failed to verify that condition is signless i1 or has matching shape"));
        }
        if !Shaped::of(result, itn).is_some_and(|s| s.kind != ShapedKind::MemRef) {
            return Err(format!("expected condition to be a signless i1, but got '{}'", Printer::type_text(itn, condition)));
        }
        Ok(())
    }
}

/// `constant`：值的类型与结果相同（ODS `AllTypesMatch<["value", "result"]>`），整数结果须无符号性（手写的校验）
pub struct ConstantType;

impl Constraint<(&Attribute<'static>, Ty)> for ConstantType {
    fn check(itn: &Interners, (value, result): (&Attribute<'static>, Ty)) -> Result<(), String> {
        let ty = match value {
            Attribute::Int { ty, .. } | Attribute::Float { ty, .. } | Attribute::Builtin { ty, .. } | Attribute::Extended { ty, .. } => ty.as_ref(),
            _ => None,
        };
        if ty.is_some_and(|t| itn.legacy_ty(t) != result) {
            return Err(String::from("failed to verify that all of {value, result} have same type"));
        }
        if matches!(itn.ty_data(Shaped::elem_of(result, itn)), TypeData::Integer { signedness, .. } if *signedness != Signedness::Signless) {
            return Err(String::from("integer return type must be signless"));
        }
        Ok(())
    }
}
