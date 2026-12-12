//! arith 方言自己的结构约束（`ArithOps.td` 的谓词、`CastOpInterface`、`ArithOps.cpp` 的手写校验），
//! 写在各 op 的 `traits(..)` 里，如 `IntWider(input, out)`（SPEC 6.4）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Context, IntoStatic, OpId, ShapedKind, Signedness, Type, ValueId};

use crate::{Constraint, OpTypes, SsaCfg};

/// 转换类 op 的输入与输出类型（`CastOpInterface`）
struct Cast<'t> {
    src: &'t Type<'t>,
    dst: &'t Type<'t>,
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
        let encoding = |t: &'t Type<'t>| t.shaped().filter(|s| s.kind == ShapedKind::Tensor && s.shape.is_some()).map(|s| &s.extras);
        let same_encoding = match (encoding(self.src), encoding(self.dst)) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        };
        same_encoding && OpTypes::compatible_shapes([self.src, self.dst].into_iter())
    }

    /// 上游 `getTypeIfLike` / `getTypeIfLikeOrMemRef`：标量或 vector / tensor（`memref` 时也可以是 memref）的元素
    fn elem(ty: &'t Type<'t>, memref: bool) -> Option<(Elem, &'t Type<'t>)> {
        if ty.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef && !memref) {
            return None;
        }
        let e = ty.element_type();
        let kind = match e {
            Type::Integer { .. } => Elem::Int,
            Type::Index => Elem::Index,
            Type::Float(_) => Elem::Float,
            _ => return None,
        };
        Some((kind, e))
    }

    /// 改变宽度的转换（`checkWidthChangeCast`）：元素同为 `kind`，`wider` 时结果更宽，否则更窄
    fn width_change(&self, kind: Elem, wider: bool) -> bool {
        let (Some((ks, s)), Some((kd, d))) = (Self::elem(self.src, false), Self::elem(self.dst, false)) else { return false };
        if !self.valid() || ks != kind || kd != kind {
            return false;
        }
        let (ws, wd) = (s.bit_width().unwrap_or(0), d.bit_width().unwrap_or(0));
        if wider { wd > ws } else { wd < ws }
    }

    /// 整数与浮点之间（`checkIntFloatCast`）
    fn int_float(&self, from: Elem, to: Elem) -> bool {
        self.valid() && Self::elem(self.src, false).is_some_and(|e| e.0 == from) && Self::elem(self.dst, false).is_some_and(|e| e.0 == to)
    }

    /// `CastOpInterface` 的检查：不相容时的报错同上游
    fn compatible(&self, ok: bool) -> Result<(), String> {
        if ok {
            return Ok(());
        }
        Err(format!("operand type '{}' and result type '{}' are cast incompatible", self.src, self.dst))
    }

    /// 上游 `verifyExtOp` / `verifyTruncateOp`
    fn width_order(&self, wider: bool) -> Result<(), String> {
        let (s, d) = (self.src.element_type(), self.dst.element_type());
        let (ws, wd) = (s.bit_width().unwrap_or(0), d.bit_width().unwrap_or(0));
        match wider {
            true if ws >= wd => Err(format!("result type '{d}' must be wider than operand type '{s}'")),
            false if ws <= wd => Err(format!("result type '{d}' must be shorter than operand type '{s}'")),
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
fn i1_same_shape(ty: &Type<'_>) -> Type<'static> {
    match ty.shaped() {
        Some(s) if s.kind != ShapedKind::MemRef => ty.with_element(Type::I1).into_static(),
        _ => Type::I1,
    }
}

/// `extui` / `extsi`：整数变宽
pub struct IntWider;

impl Constraint<(&ValueId, &Type<'static>)> for IntWider {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        Cast { src: ssa.value(*input).ty(), dst: out }.resize(Elem::Int, true)
    }
}

/// `trunci`：整数变窄
pub struct IntNarrower;

impl Constraint<(&ValueId, &Type<'static>)> for IntNarrower {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        Cast { src: ssa.value(*input).ty(), dst: out }.resize(Elem::Int, false)
    }
}

/// `extf`：浮点变宽
pub struct FloatWider;

impl Constraint<(&ValueId, &Type<'static>)> for FloatWider {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        Cast { src: ssa.value(*input).ty(), dst: out }.resize(Elem::Float, true)
    }
}

/// `truncf`：浮点变窄
pub struct FloatNarrower;

impl Constraint<(&ValueId, &Type<'static>)> for FloatNarrower {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        Cast { src: ssa.value(*input).ty(), dst: out }.resize(Elem::Float, false)
    }
}

/// `sitofp` / `uitofp`：整数到浮点
pub struct IntToFloat;

impl Constraint<(&ValueId, &Type<'static>)> for IntToFloat {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let c = Cast { src: ssa.value(*input).ty(), dst: out };
        c.compatible(c.int_float(Elem::Int, Elem::Float))
    }
}

/// `fptosi` / `fptoui`：浮点到整数
pub struct FloatToInt;

impl Constraint<(&ValueId, &Type<'static>)> for FloatToInt {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let c = Cast { src: ssa.value(*input).ty(), dst: out };
        c.compatible(c.int_float(Elem::Float, Elem::Int))
    }
}

/// `index_cast` / `index_castui`：一边是 index，另一边是无符号性整数（可以是 memref 的元素）
pub struct IndexCastCompatible;

impl Constraint<(&ValueId, &Type<'static>)> for IndexCastCompatible {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let c = Cast { src: ssa.value(*input).ty(), dst: out };
        let signless = |t: &Type<'_>| matches!(t, Type::Integer { signedness: Signedness::Signless, .. });
        let ok = match (Cast::elem(c.src, true), Cast::elem(c.dst, true)) {
            (Some((ks, s)), Some((kd, d))) => c.valid() && ((ks == Elem::Index && signless(d)) || (signless(s) && kd == Elem::Index)),
            _ => false,
        };
        c.compatible(ok)
    }
}

/// `bitcast`：整数或浮点（可以是 memref 的元素），位宽相同
pub struct BitcastCompatible;

impl Constraint<(&ValueId, &Type<'static>)> for BitcastCompatible {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let c = Cast { src: ssa.value(*input).ty(), dst: out };
        let ok = match (Cast::elem(c.src, true), Cast::elem(c.dst, true)) {
            (Some((ks, s)), Some((kd, d))) => c.valid() && ks != Elem::Index && kd != Elem::Index && s.bit_width() == d.bit_width(),
            _ => false,
        };
        c.compatible(ok)
    }
}

/// `convertf`：浮点之间，类型不同、位宽相同
pub struct ConvertFCompatible;

impl Constraint<(&ValueId, &Type<'static>)> for ConvertFCompatible {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let c = Cast { src: ssa.value(*input).ty(), dst: out };
        let ok = match (Cast::elem(c.src, false), Cast::elem(c.dst, false)) {
            (Some((Elem::Float, s)), Some((Elem::Float, d))) => c.valid() && s != d && s.bit_width() == d.bit_width(),
            _ => false,
        };
        c.compatible(ok)?;
        let (s, d) = (c.src.element_type(), c.dst.element_type());
        if s == d {
            return Err(format!("result element type '{d}' must be different from operand element type '{s}'"));
        }
        if s.bit_width() != d.bit_width() {
            return Err(format!("result element type '{d}' must have the same bitwidth as operand element type '{s}'"));
        }
        Ok(())
    }
}

/// 上游 `SameInputOutputTensorDims`：都是 tensor 时维数逐个相同（动态维只与动态维相同）
pub struct SameInputOutputTensorDims;

impl Constraint<(&ValueId, &Type<'static>)> for SameInputOutputTensorDims {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (input, out): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let dims = |t: &Type<'_>| t.shaped().filter(|s| s.kind == ShapedKind::Tensor).and_then(|_| t.dims()).unwrap_or_default();
        if dims(ssa.value(*input).ty()) != dims(out) {
            return Err(String::from("failed to verify that input and output have the same tensor dimensions"));
        }
        Ok(())
    }
}

/// `cmpi` / `cmpf`：结果是与操作数同形状的 i1（ODS `TypesMatchWith`）
pub struct ResultI1SameShape;

impl Constraint<(&ValueId, &Type<'static>)> for ResultI1SameShape {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (lhs, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        if *result != i1_same_shape(ssa.value(*lhs).ty()) {
            return Err(String::from("failed to verify that result type has i1 element type and same shape as operands"));
        }
        Ok(())
    }
}

/// `select` 的条件：i1，或与结果同形状的 i1 vector / tensor（ODS `BooleanConditionOrMatchingShape` 与手写的校验）
pub struct SelectCondition;

impl Constraint<(&ValueId, &Type<'static>)> for SelectCondition {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (condition, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let cond = ssa.value(*condition).ty();
        if *cond == Type::I1 {
            return Ok(());
        }
        let want = i1_same_shape(result);
        if *cond != want {
            return Err(String::from("failed to verify that condition is signless i1 or has matching shape"));
        }
        if !result.shaped().is_some_and(|s| s.kind != ShapedKind::MemRef) {
            return Err(format!("expected condition to be a signless i1, but got '{cond}'"));
        }
        Ok(())
    }
}

/// `constant`：值的类型与结果相同（ODS `AllTypesMatch<["value", "result"]>`），整数结果须无符号性（手写的校验）
pub struct ConstantType;

impl Constraint<(&Attribute<'static>, &Type<'static>)> for ConstantType {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (value, result): (&Attribute<'static>, &Type<'static>)) -> Result<(), String> {
        let ty = match value {
            Attribute::Int { ty, .. } | Attribute::Float { ty, .. } | Attribute::Builtin { ty, .. } | Attribute::Extended { ty, .. } => ty.as_ref(),
            _ => None,
        };
        if ty.is_some_and(|t| t != result) {
            return Err(String::from("failed to verify that all of {value, result} have same type"));
        }
        if matches!(result.element_type(), Type::Integer { signedness, .. } if *signedness != Signedness::Signless) {
            return Err(String::from("integer return type must be signless"));
        }
        Ok(())
    }
}
