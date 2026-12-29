//! 命名 op 的函数体构造（MLIR 的 `RegionBuilderHelper`）：文本里不写函数体，读入时按 op 的定义与元素类型造出来。
//!
//! 用 arith 的 op 结构体建 op（`Default` 加字段，`state()` 写回，缺省属性随之带上）。
//! `#[mlir::linalg_named]` 把 `body = ".."` 在编译期翻译成对这里各方法的调用。

use mlircontext::{Attr, BlockId, Context, RegionId, ShapedKind, StaticSingleAssignment, Sym, Ty, TypeData, ValueId};

use super::ElementwiseKind;
use crate::dialects::{arith, complex, math};
use crate::{Cursor, Scalar, Shaped};
use crate::Const;

/// 一个值和它的类型
pub type Typed = (ValueId, Ty);

/// 正在造的函数体：region、它唯一的块、块参数（每个操作数的元素类型）
pub struct RegionBuilder {
    region: RegionId,
    block: BlockId,
    args: Vec<Typed>,
}

/// 操作数的元素类型：memref / tensor 取元素，其余为它本身
fn element(ctx: &Context, t: Ty) -> Ty {
    match Shaped::of(t, ctx) {
        Some(s) if s.kind != ShapedKind::Vector => s.elem,
        _ => t,
    }
}

fn float(t: &TypeData) -> bool {
    matches!(t, TypeData::Float(_))
}

fn complex(t: &TypeData) -> bool {
    matches!(t, TypeData::Complex(_))
}

fn int(t: &TypeData) -> bool {
    matches!(t, TypeData::Integer { .. })
}

fn i1(t: &TypeData) -> bool {
    matches!(t, TypeData::Integer { width: 1, .. })
}

fn width(t: &TypeData) -> u32 {
    match t {
        TypeData::Integer { width, .. } => *width,
        TypeData::Float(k) => match format!("{k}").as_str() {
            "f16" | "bf16" => 16,
            "f32" | "tf32" => 32,
            "f64" => 64,
            "f80" => 80,
            "f128" => 128,
            _ => 8,
        },
        _ => 0,
    }
}

/// 类型为 `ty` 的常量：按类型读出字面量再写回（规范写法，同上游建出的常量）
fn literal(ctx: &Context, lit: &str, ty: Ty) -> Option<Attr> {
    Some(Scalar::parse(ctx, lit, ty)?.into_attr(ctx, ty))
}

impl RegionBuilder {
    /// 为正在读的 op 建函数体的 region 与块：块参数是各操作数（`ins` 再 `outs`）的元素类型
    pub fn new<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, operands: &[Ty]) -> Self {
        let region = p.empty_region(ssa);
        let block = ssa.region_mut(region).add_block();
        let args = operands
            .iter()
            .map(|&t| {
                let e = element(ssa.ctx(), t);
                (ssa.block_mut(block).add_arg(e, None), e)
            })
            .collect();
        RegionBuilder { region, block, args }
    }

    pub fn region(&self) -> RegionId {
        self.region
    }

    /// 第 `i` 个块参数
    pub fn arg(&self, i: usize) -> Typed {
        self.args[i]
    }

    /// 把 `v` 转成第 `to` 个块参数的类型（MLIR 的 `buildTypeFn(cast_signed / cast_unsigned)`）
    pub fn cast<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, v: Typed, to: usize, unsigned: bool) -> Typed {
        let to = self.args[to].1;
        let (input, from) = v;
        if from == to {
            return (input, from);
        }
        let b = self.block;
        let (out, ctx) = (to, ssa.ctx().clone());
        let made = match (ctx.ty_data(from), ctx.ty_data(to)) {
            (f, TypeData::Integer { .. }) if float(f) && unsigned => p.emit(ssa, b, &arith::FPToUI { input, out, ..Default::default() }),
            (f, TypeData::Integer { .. }) if float(f) => p.emit(ssa, b, &arith::FPToSI { input, out, ..Default::default() }),
            (TypeData::Index, TypeData::Integer { .. }) | (TypeData::Integer { .. }, TypeData::Index) => p.emit(ssa, b, &arith::IndexCast { input, out, ..Default::default() }),
            (f, t) if int(f) && int(t) && width(t) > width(f) && unsigned => p.emit(ssa, b, &arith::ExtUI { input, out, ..Default::default() }),
            (f, t) if int(f) && int(t) && width(t) > width(f) => p.emit(ssa, b, &arith::ExtSI { input, out, ..Default::default() }),
            (f, t) if int(f) && int(t) && width(t) < width(f) => p.emit(ssa, b, &arith::TruncI { input, out, ..Default::default() }),
            (f, t) if int(f) && float(t) && unsigned => p.emit(ssa, b, &arith::UIToFP { input, out, ..Default::default() }),
            (f, t) if int(f) && float(t) => p.emit(ssa, b, &arith::SIToFP { input, out, ..Default::default() }),
            (f, t) if float(f) && float(t) && width(t) > width(f) => p.emit(ssa, b, &arith::ExtF { input, out, ..Default::default() }),
            (f, t) if float(f) && float(t) && width(t) < width(f) => p.emit(ssa, b, &arith::TruncF { input, out, ..Default::default() }),
            _ => return (input, from),
        };
        (made.unwrap_or(input), to)
    }

    /// 二元运算 `name`（MLIR opdsl 的 `BinaryFn`），按元素类型选 op；`i1` 的加 / 乘为 `ori` / `andi`，
    /// 复数的加减乘除用 complex 方言
    pub fn binary<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, kind: ElementwiseKind, l: Typed, r: Typed) -> Typed {
        let (lhs, rhs, result) = (l.0, r.0, l.1);
        let b = self.block;
        let data = ssa.ctx().ty_data(result);
        let (f, c, is_i1) = (float(data), complex(data), i1(data));
        let rh = result;
        let made = match kind {
            ElementwiseKind::add if c => p.emit(ssa, b, &complex::AddOp { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::sub if c => p.emit(ssa, b, &complex::SubOp { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::mul if c => p.emit(ssa, b, &complex::MulOp { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::div if c => p.emit(ssa, b, &complex::DivOp { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::add if is_i1 => p.emit(ssa, b, &arith::OrI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::add if f => p.emit(ssa, b, &arith::AddF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::add => p.emit(ssa, b, &arith::AddI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::sub if f => p.emit(ssa, b, &arith::SubF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::sub => p.emit(ssa, b, &arith::SubI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::mul if is_i1 => p.emit(ssa, b, &arith::AndI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::mul if f => p.emit(ssa, b, &arith::MulF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::mul => p.emit(ssa, b, &arith::MulI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::div if f => p.emit(ssa, b, &arith::DivF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::div => p.emit(ssa, b, &arith::DivSI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::div_unsigned => p.emit(ssa, b, &arith::DivUI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::max_signed if f => p.emit(ssa, b, &arith::MaximumF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::max_signed => p.emit(ssa, b, &arith::MaxSI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::max_unsigned if f => p.emit(ssa, b, &arith::MaximumF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::max_unsigned => p.emit(ssa, b, &arith::MaxUI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::min_signed if f => p.emit(ssa, b, &arith::MinimumF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::min_signed => p.emit(ssa, b, &arith::MinSI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::min_unsigned if f => p.emit(ssa, b, &arith::MinimumF { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::min_unsigned => p.emit(ssa, b, &arith::MinUI { lhs, rhs, result: rh, ..Default::default() }),
            ElementwiseKind::powf if f => p.emit(ssa, b, &math::PowFOp { lhs, rhs, result: rh, ..Default::default() }),
            _ => None,
        };
        (made.unwrap_or(lhs), result)
    }

    /// 一元运算 `name`（MLIR opdsl 的 `UnaryFn`）：多数是 math 的同名 op；`negf` 用 arith，
    /// `reciprocal` 是 `1.0 / x`，`square` 是 `x * x`
    pub fn unary<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, kind: ElementwiseKind, x: Typed) -> Typed {
        let (operand, result) = (x.0, x.1);
        let b = self.block;
        let rh = result;
        let made = match kind {
            ElementwiseKind::exp => p.emit(ssa, b, &math::ExpOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::log => p.emit(ssa, b, &math::LogOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::abs => p.emit(ssa, b, &math::AbsF { operand, result: rh, ..Default::default() }),
            ElementwiseKind::ceil => p.emit(ssa, b, &math::CeilOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::floor => p.emit(ssa, b, &math::FloorOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::round => p.emit(ssa, b, &math::RoundOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::sqrt => p.emit(ssa, b, &math::SqrtOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::rsqrt => p.emit(ssa, b, &math::RsqrtOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::tanh => p.emit(ssa, b, &math::TanhOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::erf => p.emit(ssa, b, &math::ErfOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::sin => p.emit(ssa, b, &math::SinOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::cos => p.emit(ssa, b, &math::CosOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::tan => p.emit(ssa, b, &math::TanOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::acos => p.emit(ssa, b, &math::AcosOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::acosh => p.emit(ssa, b, &math::AcoshOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::asin => p.emit(ssa, b, &math::AsinOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::asinh => p.emit(ssa, b, &math::AsinhOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::atan => p.emit(ssa, b, &math::AtanOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::atanh => p.emit(ssa, b, &math::AtanhOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::log10 => p.emit(ssa, b, &math::Log10Op { operand, result: rh, ..Default::default() }),
            ElementwiseKind::log1p => p.emit(ssa, b, &math::Log1pOp { operand, result: rh, ..Default::default() }),
            ElementwiseKind::log2 => p.emit(ssa, b, &math::Log2Op { operand, result: rh, ..Default::default() }),
            ElementwiseKind::negf => p.emit(ssa, b, &arith::NegF { operand, result: rh, ..Default::default() }),
            ElementwiseKind::square => return self.binary(p, ssa, ElementwiseKind::mul, x, x),
            ElementwiseKind::reciprocal => {
                let Some(value) = literal(ssa.ctx(), "1.000000e+00", result) else { return x };
                let Some(c) = p.emit(ssa, b, &arith::Constant { value, result: rh, ..Default::default() }) else { return x };
                return self.binary(p, ssa, ElementwiseKind::div, (c, result), x);
            }
            _ => None,
        };
        (made.unwrap_or(operand), result)
    }

    /// `select(c, a, b)`：`arith.select`
    pub fn select<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, c: Typed, t: Typed, f: Typed) -> Typed {
        let result = t.1;
        let op = arith::Select { condition: c.0, true_value: t.0, false_value: f.0, result, ..Default::default() };
        (p.emit(ssa, self.block, &op).unwrap_or(t.0), result)
    }

    /// 短形式的函数体：按 op 名 `name` 对块参数 `operands`（下标）建一个 op，结果类型为最后一个块参数的类型
    pub fn payload<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, name: &str, attrs: Vec<(Sym, Attr)>, operands: &[usize]) -> Option<Typed> {
        let ty = self.args.last()?.1;
        let vs: Vec<ValueId> = operands.iter().map(|i| self.args[*i].0).collect();
        let v = p.emit_by_name(ssa, self.block, name, &vs, &[ty], attrs)?;
        Some((v, ty))
    }

    /// `linalg.index dim`（MLIR opdsl 的 `index(D.x)`）
    pub fn index<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, dim: i64) -> Typed {
        let dim = Const::int_attr(ssa.ctx(), dim, Ty::I64);
        let v = p.emit(ssa, self.block, &super::IndexOp { dim, result: Ty::INDEX, ..Default::default() });
        (v.unwrap_or_else(|| self.args[0].0), Ty::INDEX)
    }

    /// 常量（MLIR opdsl 的 `const(..)`）：`lit` 是属性的数字文本，类型为 `ty`
    pub fn constant<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, lit: &str, ty: Ty) -> Typed {
        let Some(value) = literal(ssa.ctx(), lit, ty) else { return (self.args[0].0, ty) };
        let v = p.emit(ssa, self.block, &arith::Constant { value, result: ty, ..Default::default() });
        (v.unwrap_or_else(|| self.args[0].0), ty)
    }

    /// 以 `linalg.yield` 结束函数体
    pub fn finish<'a>(self, p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, values: &[Typed]) -> RegionId {
        let y = super::Yield { values: values.iter().map(|v| v.0).collect(), ..Default::default() };
        p.emit(ssa, self.block, &y);
        self.region
    }
}
