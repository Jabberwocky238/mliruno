//! 命名 op 的函数体构造（MLIR 的 `RegionBuilderHelper`）：文本里不写函数体，读入时按 op 的定义与元素类型造出来。
//!
//! 用 arith 的 op 结构体建 op（`Default` 加字段，`state()` 写回，缺省属性随之带上）。
//! `#[mlir::linalg_named]` 把 `body = ".."` 在编译期翻译成对这里各方法的调用。

use mlircontext::{BlockId, RegionId, ShapedKind, Type, ValueId};

use crate::dialects::{arith, complex, math};
use crate::{Cursor, SsaCfg};

/// 一个值和它的类型
pub type Typed = (ValueId, Type<'static>);

/// 正在造的函数体：region、它唯一的块、块参数（每个操作数的元素类型）
pub struct RegionBuilder {
    region: RegionId,
    block: BlockId,
    args: Vec<Typed>,
}

/// 操作数的元素类型：memref / tensor 取元素，其余为它本身
fn element(t: &Type<'static>) -> Type<'static> {
    match t {
        Type::Shaped(s) if matches!(s.kind, ShapedKind::MemRef | ShapedKind::Tensor) => (*s.elem).clone(),
        t => t.clone(),
    }
}

fn float(t: &Type<'_>) -> bool {
    matches!(t, Type::Float(_))
}

fn complex(t: &Type<'_>) -> bool {
    matches!(t, Type::Complex(_))
}

fn int(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { .. })
}

fn i1(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { width: 1, .. })
}

fn width(t: &Type<'_>) -> u32 {
    match t {
        Type::Integer { width, .. } => *width,
        Type::Float(k) => match format!("{k}").as_str() {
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

impl RegionBuilder {
    /// 为正在读的 op 建函数体的 region 与块：块参数是各操作数（`ins` 再 `outs`）的元素类型
    pub fn new<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, operands: &[Type<'static>]) -> Self {
        let region = p.empty_region(ssa);
        let block = ssa.region_mut(region).add_block();
        let args = operands
            .iter()
            .map(|t| {
                let e = element(t);
                (ssa.block_mut(block).add_arg(e.clone(), None), e)
            })
            .collect();
        RegionBuilder { region, block, args }
    }

    pub fn region(&self) -> RegionId {
        self.region
    }

    /// 第 `i` 个块参数
    pub fn arg(&self, i: usize) -> Typed {
        self.args[i].clone()
    }

    /// 把 `v` 转成第 `to` 个块参数的类型（MLIR 的 `buildTypeFn(cast_signed / cast_unsigned)`）
    pub fn cast<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, v: Typed, to: usize, unsigned: bool) -> Typed {
        let to = self.args[to].1.clone();
        let (input, from) = v;
        if from == to {
            return (input, from);
        }
        let b = self.block;
        let out = to.clone();
        let made = match (&from, &to) {
            (f, Type::Integer { .. }) if float(f) && unsigned => p.emit(ssa, b, &arith::FPToUI { input, out, ..Default::default() }),
            (f, Type::Integer { .. }) if float(f) => p.emit(ssa, b, &arith::FPToSI { input, out, ..Default::default() }),
            (Type::Index, Type::Integer { .. }) | (Type::Integer { .. }, Type::Index) => p.emit(ssa, b, &arith::IndexCast { input, out, ..Default::default() }),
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
    pub fn binary<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, name: &str, l: Typed, r: Typed) -> Typed {
        let (lhs, rhs, result) = (l.0, r.0, l.1.clone());
        let b = self.block;
        let f = float(&result);
        let c = complex(&result);
        let made = match name {
            "add" if c => p.emit(ssa, b, &complex::AddOp { lhs, rhs, result: result.clone(), ..Default::default() }),
            "sub" if c => p.emit(ssa, b, &complex::SubOp { lhs, rhs, result: result.clone(), ..Default::default() }),
            "mul" if c => p.emit(ssa, b, &complex::MulOp { lhs, rhs, result: result.clone(), ..Default::default() }),
            "div" if c => p.emit(ssa, b, &complex::DivOp { lhs, rhs, result: result.clone(), ..Default::default() }),
            "add" if i1(&result) => p.emit(ssa, b, &arith::OrI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "add" if f => p.emit(ssa, b, &arith::AddF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "add" => p.emit(ssa, b, &arith::AddI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "sub" if f => p.emit(ssa, b, &arith::SubF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "sub" => p.emit(ssa, b, &arith::SubI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "mul" if i1(&result) => p.emit(ssa, b, &arith::AndI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "mul" if f => p.emit(ssa, b, &arith::MulF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "mul" => p.emit(ssa, b, &arith::MulI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "div" if f => p.emit(ssa, b, &arith::DivF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "div" => p.emit(ssa, b, &arith::DivSI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "div_unsigned" => p.emit(ssa, b, &arith::DivUI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "max_signed" if f => p.emit(ssa, b, &arith::MaximumF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "max_signed" => p.emit(ssa, b, &arith::MaxSI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "max_unsigned" if f => p.emit(ssa, b, &arith::MaximumF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "max_unsigned" => p.emit(ssa, b, &arith::MaxUI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "min_signed" if f => p.emit(ssa, b, &arith::MinimumF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "min_signed" => p.emit(ssa, b, &arith::MinSI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "min_unsigned" if f => p.emit(ssa, b, &arith::MinimumF { lhs, rhs, result: result.clone(), ..Default::default() }),
            "min_unsigned" => p.emit(ssa, b, &arith::MinUI { lhs, rhs, result: result.clone(), ..Default::default() }),
            "powf" if f => p.emit(ssa, b, &math::PowFOp { lhs, rhs, result: result.clone(), ..Default::default() }),
            _ => None,
        };
        (made.unwrap_or(lhs), result)
    }

    /// 一元运算 `name`（MLIR opdsl 的 `UnaryFn`）：多数是 math 的同名 op；`negf` 用 arith，
    /// `reciprocal` 是 `1.0 / x`，`square` 是 `x * x`
    pub fn unary<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, name: &str, x: Typed) -> Typed {
        let (operand, result) = (x.0, x.1.clone());
        let b = self.block;
        let r = result.clone();
        let made = match name {
            "exp" => p.emit(ssa, b, &math::ExpOp { operand, result: r, ..Default::default() }),
            "log" => p.emit(ssa, b, &math::LogOp { operand, result: r, ..Default::default() }),
            "abs" => p.emit(ssa, b, &math::AbsF { operand, result: r, ..Default::default() }),
            "ceil" => p.emit(ssa, b, &math::CeilOp { operand, result: r, ..Default::default() }),
            "floor" => p.emit(ssa, b, &math::FloorOp { operand, result: r, ..Default::default() }),
            "round" => p.emit(ssa, b, &math::RoundOp { operand, result: r, ..Default::default() }),
            "sqrt" => p.emit(ssa, b, &math::SqrtOp { operand, result: r, ..Default::default() }),
            "rsqrt" => p.emit(ssa, b, &math::RsqrtOp { operand, result: r, ..Default::default() }),
            "tanh" => p.emit(ssa, b, &math::TanhOp { operand, result: r, ..Default::default() }),
            "erf" => p.emit(ssa, b, &math::ErfOp { operand, result: r, ..Default::default() }),
            "sin" => p.emit(ssa, b, &math::SinOp { operand, result: r, ..Default::default() }),
            "cos" => p.emit(ssa, b, &math::CosOp { operand, result: r, ..Default::default() }),
            "tan" => p.emit(ssa, b, &math::TanOp { operand, result: r, ..Default::default() }),
            "acos" => p.emit(ssa, b, &math::AcosOp { operand, result: r, ..Default::default() }),
            "acosh" => p.emit(ssa, b, &math::AcoshOp { operand, result: r, ..Default::default() }),
            "asin" => p.emit(ssa, b, &math::AsinOp { operand, result: r, ..Default::default() }),
            "asinh" => p.emit(ssa, b, &math::AsinhOp { operand, result: r, ..Default::default() }),
            "atan" => p.emit(ssa, b, &math::AtanOp { operand, result: r, ..Default::default() }),
            "atanh" => p.emit(ssa, b, &math::AtanhOp { operand, result: r, ..Default::default() }),
            "log10" => p.emit(ssa, b, &math::Log10Op { operand, result: r, ..Default::default() }),
            "log1p" => p.emit(ssa, b, &math::Log1pOp { operand, result: r, ..Default::default() }),
            "log2" => p.emit(ssa, b, &math::Log2Op { operand, result: r, ..Default::default() }),
            "negf" => p.emit(ssa, b, &arith::NegF { operand, result: r, ..Default::default() }),
            "square" => return self.binary(p, ssa, "mul", x.clone(), x),
            "reciprocal" => {
                let one = mlircontext::Attribute::Float { lit: "1.000000e+00".into(), ty: Some(result.clone()) };
                let Some(c) = p.emit(ssa, b, &arith::Constant { value: one, result: r, ..Default::default() }) else { return x };
                return self.binary(p, ssa, "div", (c, result), x);
            }
            _ => None,
        };
        (made.unwrap_or(operand), result)
    }

    /// `select(c, a, b)`：`arith.select`
    pub fn select<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, c: Typed, t: Typed, f: Typed) -> Typed {
        let result = t.1.clone();
        let op = arith::Select { condition: c.0, true_value: t.0, false_value: f.0, result: result.clone(), ..Default::default() };
        (p.emit(ssa, self.block, &op).unwrap_or(t.0), result)
    }

    /// 短形式的函数体：按 op 名 `name` 对块参数 `operands`（下标）建一个 op，结果类型为最后一个块参数的类型
    pub fn payload<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, name: &str, attrs: Vec<mlircontext::NamedAttr<'a>>, operands: &[usize]) -> Option<Typed> {
        let ty = self.args.last()?.1.clone();
        let vs: Vec<ValueId> = operands.iter().map(|i| self.args[*i].0).collect();
        let v = p.emit_by_name(ssa, self.block, name, &vs, &[ty.clone()], attrs)?;
        Some((v, ty))
    }

    /// `linalg.index dim`（MLIR opdsl 的 `index(D.x)`）
    pub fn index<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, dim: i64) -> Typed {
        let attr = mlircontext::Attribute::Int { lit: mlircontext::Str::from(format!("{dim}")), ty: Some(Type::int(64)) };
        let v = p.emit(ssa, self.block, &super::IndexOp { dim: attr, result: Type::Index, ..Default::default() });
        (v.unwrap_or_else(|| self.args[0].0), Type::Index)
    }

    /// 常量（MLIR opdsl 的 `const(..)`）：`lit` 是属性的数字文本，类型为 `ty`
    pub fn constant<'a>(&mut self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, lit: &str, ty: Type<'static>) -> Typed {
        let value = if float(&ty) {
            mlircontext::Attribute::Float { lit: mlircontext::Str::from(String::from(lit)), ty: Some(ty.clone()) }
        } else {
            mlircontext::Attribute::Int { lit: mlircontext::Str::from(String::from(lit)), ty: Some(ty.clone()) }
        };
        let v = p.emit(ssa, self.block, &arith::Constant { value, result: ty.clone(), ..Default::default() });
        (v.unwrap_or_else(|| self.args[0].0), ty)
    }

    /// 以 `linalg.yield` 结束函数体
    pub fn finish<'a>(self, p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, values: &[Typed]) -> RegionId {
        let y = super::Yield { values: values.iter().map(|v| v.0).collect(), ..Default::default() };
        p.emit(ssa, self.block, &y);
        self.region
    }
}
