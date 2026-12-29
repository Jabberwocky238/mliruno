//! quant 方言的类型（上游 `QuantTypes.h`、`TypeParser.cpp`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, FloatKind, Signedness, Ty, TypeData, TypeTrait};

use crate::{ApFloat, Cursor, ParseError, Printer, mlir};

/// 量化参数的排布
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuantParams {
    /// 每层：一对 scale / zero point
    Layer(String, i64),
    /// 每通道：通道轴，各通道的 scale / zero point
    Axis(usize, Vec<(String, i64)>),
    /// sub-channel：各维的块大小（维, 块大小），scale / zero point 张量的形状与元素
    Sub(Vec<(usize, i64)>, Vec<i64>, Vec<(String, i64)>),
}

/// `!quant.uniform<..>`：每层 `<i8:f32, 2.0:10>`、每通道 `<i8:f32:1, {2.0:10,3.0}>`、
/// sub-channel `<i8:f32:{0:1, 1:2}, {{2.0, 3.0}}>`
#[mlir::ty(
    "quant.uniform",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformQuantized {
    pub signed: bool,
    pub storage: Ty,
    /// 存储值的范围；与存储类型的缺省范围相同的为 `None`
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub expressed: Ty,
    /// 每通道的通道轴
    pub axis: Option<i64>,
    /// sub-channel 的各维与块大小，依次成对
    pub blocks: Option<Vec<i64>>,
    /// sub-channel 参数表的形状
    pub shape: Vec<i64>,
    pub scales: Vec<String>,
    pub zeros: Vec<i64>,
}

/// `!quant.any<i8<-8:7>:f32>`
#[mlir::ty(
    "quant.any",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnyQuantized {
    pub signed: bool,
    pub storage: Ty,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub expressed: Option<Ty>,
}

/// `!quant.calibrated<f32<-0.998:1.2321>>`
#[mlir::ty(
    "quant.calibrated",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibratedQuantized {
    pub expressed: Ty,
    pub min: String,
    pub max: String,
}

/// 按分位数存的类型 `!quant.quantile<ui4:f32, {-1.0,0.0,1.0}, <0:2>>`
#[mlir::ty(
    "quant.quantile",
    format = custom
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quantile {
    pub storage: Ty,
    pub quantile: Ty,
    pub quantiles: Vec<String>,
    pub min: Option<i64>,
    pub max: Option<i64>,
}

/// 存储类型（可带范围）：`i8`、`u8`、`i8<-8:7>`、`f8E4M3FN`、`!quant.quantile<..>`
struct Storage {
    signed: bool,
    ty: Ty,
    bounds: Option<(i64, i64)>,
}

impl Storage {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.ws();
        let at = p.pos();
        // `u8`：存成无符号性的整数
        let unsigned = if p.peek() == Some(b'u') { p.ident()?.strip_prefix('u').and_then(|w| w.parse().ok()) } else { None };
        let (signed, ty) = match unsigned {
            Some(width) => (false, p.ctx().int(width)),
            None => {
                p.seek(at);
                let ty = p.ty()?;
                (Self::signed(p.ctx(), ty), ty)
            }
        };
        let width = Self::width(p.ctx(), ty);
        let Some(width) = width else { return p.err("illegal storage type prefix") };
        if width == 0 || width > 32 {
            return p.err(format!("illegal storage type size: {width}"));
        }
        let mut bounds = None;
        if p.eat("<") {
            bounds = Some(range(p)?);
            let limits = Self::limits(p.ctx(), ty, signed);
            if let (Some((lo, hi)), Some((min, max))) = (bounds, limits) {
                if lo < min {
                    return p.err(format!("illegal storage type minimum: {lo}"));
                }
                if hi > max {
                    return p.err(format!("illegal storage type maximum: {hi}"));
                }
            }
            bounds = bounds.filter(|b| Some(*b) != limits);
        }
        Ok(Self { signed, ty, bounds })
    }

    fn text(ctx: &Context, signed: bool, ty: Ty, bounds: (Option<i64>, Option<i64>)) -> String {
        let mut out = match ctx.ty_data(ty) {
            TypeData::Integer { signedness: Signedness::Signless, width } if !signed => format!("u{width}"),
            _ => Printer::type_text(ctx, ty),
        };
        if let (Some(lo), Some(hi)) = bounds {
            out.push_str(&format!("<{lo}:{hi}>"));
        }
        out
    }

    fn signed(ctx: &Context, ty: Ty) -> bool {
        match Quantile::of(ty, ctx) {
            Some(q) => Self::signed(ctx, q.storage),
            None => !matches!(ctx.ty_data(ty), TypeData::Integer { signedness: Signedness::Unsigned, .. }),
        }
    }

    /// 位宽；不能作存储类型的为 `None`
    fn width(ctx: &Context, ty: Ty) -> Option<u32> {
        match ctx.ty_data(ty) {
            TypeData::Integer { width, .. } => Some(*width),
            TypeData::Float(FloatKind::F8E5M2 | FloatKind::F8E4M3FN) => Some(8),
            TypeData::Float(FloatKind::F4E2M1FN) => Some(4),
            _ => Self::width(ctx, Quantile::of(ty, ctx)?.storage),
        }
    }

    /// 缺省范围
    fn limits(ctx: &Context, ty: Ty, signed: bool) -> Option<(i64, i64)> {
        Some(match ctx.ty_data(ty) {
            TypeData::Integer { width: width @ 1..=32, .. } if signed => (-(1 << (width - 1)), (1 << (width - 1)) - 1),
            TypeData::Integer { width: width @ 1..=32, .. } => (0, (1 << width) - 1),
            TypeData::Float(FloatKind::F8E5M2) => (-57344, 57344),
            TypeData::Float(FloatKind::F8E4M3FN) => (-448, 448),
            TypeData::Float(FloatKind::F4E2M1FN) => (-6, 6),
            _ => {
                let q = Quantile::of(ty, ctx)?;
                q.min.zip(q.max).or_else(|| Self::limits(ctx, q.storage, signed))?
            }
        })
    }
}

/// `下界:上界>`
fn range(p: &mut Cursor<'_, '_>) -> Result<(i64, i64), ParseError> {
    let lo = p.signed()?;
    p.expect(":")?;
    let hi = p.signed()?;
    p.expect(">")?;
    Ok((lo, hi))
}

/// 浮点数，写法同 MLIR 的 `printFloat`
fn float(p: &mut Cursor<'_, '_>) -> Result<String, ParseError> {
    let a = p.attr_bare()?;
    let text = Printer::attr_untyped(p.ctx(), a);
    ApFloat::parse(FloatKind::F64, &text).map_or_else(|| p.err("expected floating point literal"), |f| Ok(f.print()))
}

/// 浮点的表达类型
fn expressed(p: &mut Cursor<'_, '_>) -> Result<Ty, ParseError> {
    let t = p.ty()?;
    if p.ctx().ty_data(t).float().is_none() {
        return p.err("expressed type must be floating point");
    }
    Ok(t)
}

impl UniformQuantized {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let s = Storage::parse(p)?;
        p.expect(":")?;
        let expressed = expressed(p)?;
        let mut q = Self { signed: s.signed, storage: s.ty, min: s.bounds.map(|b| b.0), max: s.bounds.map(|b| b.1), expressed, axis: None, blocks: None, shape: Vec::new(), scales: Vec::new(), zeros: Vec::new() };
        if p.eat(":") {
            if p.eat("{") {
                let pairs = p.list("}", |p| {
                    let dim = p.signed()?;
                    p.expect(":")?;
                    Ok([dim, p.signed()?])
                })?;
                q.blocks = Some(pairs.concat());
            } else {
                q.axis = Some(p.signed()?);
            }
        }
        p.expect(",")?;
        if q.axis.is_none() && q.blocks.is_none() {
            q.param(p)?;
        } else {
            p.expect("{")?;
            let mut shape = Vec::new();
            q.nested(p, 0, &mut shape)?;
            if q.blocks.is_some() {
                q.shape = shape;
            } else if shape.len() != 1 {
                return p.err("expected floating point literal");
            }
        }
        p.expect(">")?;
        Ok(q)
    }

    /// `scale[:zero_point]`
    fn param(&mut self, p: &mut Cursor<'_, '_>) -> Result<(), ParseError> {
        self.scales.push(float(p)?);
        self.zeros.push(if p.eat(":") { p.signed()? } else { 0 });
        Ok(())
    }

    /// `{` 之后嵌套的参数表：每层一维，各维等长
    fn nested(&mut self, p: &mut Cursor<'_, '_>, depth: usize, shape: &mut Vec<i64>) -> Result<(), ParseError> {
        if shape.len() == depth {
            shape.push(0);
        }
        let mut n = 0;
        loop {
            if p.eat("{") {
                self.nested(p, depth + 1, shape)?;
            } else {
                self.param(p)?;
            }
            n += 1;
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
        if shape[depth] != 0 && shape[depth] != n {
            return p.err("tensor literal is invalid; ranks are not consistent between elements");
        }
        shape[depth] = n;
        Ok(())
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}:{}", Storage::text(ctx, self.signed, self.storage, (self.min, self.max)), Printer::type_text(ctx, self.expressed)));
        let params: Vec<String> = self.scales.iter().zip(&self.zeros).map(|(s, z)| if *z == 0 { s.clone() } else { format!("{s}:{z}") }).collect();
        if let Some(b) = &self.blocks {
            let blocks: Vec<String> = b.chunks(2).map(|b| format!("{}:{}", b[0], b[b.len() - 1])).collect();
            out.push_str(&format!(":{{{}}}, ", blocks.join(", ")));
            Self::print_nested(&params, &self.shape, out);
        } else if let Some(a) = self.axis {
            out.push_str(&format!(":{a}, {{{}}}", params.join(",")));
        } else {
            out.push_str(&format!(", {}", params.join(",")));
        }
        out.push('>');
    }

    fn print_nested(params: &[String], shape: &[i64], out: &mut String) {
        let Some((&n, inner)) = shape.split_first() else { return out.push_str(&params.concat()) };
        let step = params.len() / usize::try_from(n).unwrap_or(1).max(1);
        out.push('{');
        for (i, part) in params.chunks(step.max(1)).enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            Self::print_nested(part, inner, out);
        }
        out.push('}');
    }

    /// 量化参数的排布
    pub fn params(&self) -> QuantParams {
        let index = |n: i64| usize::try_from(n).unwrap_or(usize::MAX);
        let mut ps: Vec<(String, i64)> = self.scales.iter().cloned().zip(self.zeros.iter().copied()).collect();
        if let Some(b) = &self.blocks {
            return QuantParams::Sub(b.chunks_exact(2).map(|b| (index(b[0]), b[1])).collect(), self.shape.clone(), ps);
        }
        if let Some(a) = self.axis {
            return QuantParams::Axis(index(a), ps);
        }
        let (s, z) = ps.pop().unwrap_or_default();
        QuantParams::Layer(s, z)
    }

    /// 存储类型的位宽
    pub fn width(&self, ctx: &Context) -> u32 {
        Storage::width(ctx, self.storage).unwrap_or(0)
    }
}

impl AnyQuantized {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let s = Storage::parse(p)?;
        let expressed = if p.eat(":") { Some(expressed(p)?) } else { None };
        p.expect(">")?;
        Ok(Self { signed: s.signed, storage: s.ty, min: s.bounds.map(|b| b.0), max: s.bounds.map(|b| b.1), expressed })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}", Storage::text(ctx, self.signed, self.storage, (self.min, self.max))));
        if let Some(t) = self.expressed {
            out.push_str(&format!(":{}", Printer::type_text(ctx, t)));
        }
        out.push('>');
    }
}

impl CalibratedQuantized {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let expressed = expressed(p)?;
        p.expect("<")?;
        let min = float(p)?;
        p.expect(":")?;
        let max = float(p)?;
        p.expect(">")?;
        p.expect(">")?;
        Ok(Self { expressed, min, max })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}<{}:{}>>", Printer::type_text(ctx, self.expressed), self.min, self.max));
    }
}

impl Quantile {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let storage = p.ty()?;
        p.expect(":")?;
        let quantile = p.ty()?;
        p.expect(",")?;
        p.expect("{")?;
        let quantiles = p.list("}", float)?;
        let mut bounds = None;
        if p.eat(",") {
            p.expect("<")?;
            bounds = Some(range(p)?);
        }
        p.expect(">")?;
        Ok(Self { storage, quantile, quantiles, min: bounds.map(|b| b.0), max: bounds.map(|b| b.1) })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}:{}, {{{}}}", Printer::type_text(ctx, self.storage), Printer::type_text(ctx, self.quantile), self.quantiles.join(",")));
        if let (Some(lo), Some(hi)) = (self.min, self.max) {
            out.push_str(&format!(", <{lo}:{hi}>"));
        }
        out.push('>');
    }
}
