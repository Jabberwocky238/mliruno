//! quant 方言的类型（上游 `QuantTypes.h`、`TypeParser.cpp`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, FloatKind, Signedness, Ty, TypeData, TypeTrait};

use crate::{Cursor, ParseError, Printer};

mod any_quantized;
mod calibrated_quantized;
mod quant_params;
mod quantile;
mod uniform_quantized;

pub use any_quantized::AnyQuantized;
pub use calibrated_quantized::CalibratedQuantized;
pub use quant_params::QuantParams;
pub use quantile::Quantile;
pub use uniform_quantized::UniformQuantized;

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
        if p.at(b'<') {
            let (lo, hi) = p.range()?;
            bounds = lo.zip(hi);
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

/// 类型的 `format` 里 quant 自己的指令
impl Cursor<'_, '_> {
    /// 有没有符号、存储类型、范围，见 [`Storage`]
    pub(crate) fn quant_storage(&mut self) -> Result<(bool, Ty, Option<i64>, Option<i64>), ParseError> {
        let s = Storage::parse(self)?;
        Ok((s.signed, s.ty, s.bounds.map(|b| b.0), s.bounds.map(|b| b.1)))
    }

    /// `{维:块大小, ..}`，依次成对
    pub(crate) fn quant_blocks(&mut self) -> Result<Option<Vec<i64>>, ParseError> {
        self.expect("{")?;
        let pairs = self.list("}", |p| {
            let dim = p.signed()?;
            p.expect(":")?;
            Ok([dim, p.signed()?])
        })?;
        Ok(Some(pairs.concat()))
    }

    /// 参数表：每层一个 `scale[:zero_point]`；每通道 `{..}`；sub-channel 嵌套的 `{..}`，第一项是它的形状
    pub(crate) fn quant_params(&mut self, axis: &Option<i64>, blocks: &Option<Vec<i64>>) -> Result<(Vec<i64>, Vec<String>, Vec<i64>), ParseError> {
        let mut t = Params::default();
        if axis.is_none() && blocks.is_none() {
            t.leaf(self)?;
            return Ok((Vec::new(), t.scales, t.zeros));
        }
        self.expect("{")?;
        t.nested(self, 0)?;
        if blocks.is_none() {
            if t.shape.len() != 1 {
                return self.err("expected floating point literal");
            }
            t.shape.clear();
        }
        Ok((t.shape, t.scales, t.zeros))
    }
}

impl Printer<'_> {
    pub(crate) fn quant_storage(ctx: &Context, signed: &bool, ty: &Ty, min: &Option<i64>, max: &Option<i64>) -> String {
        Storage::text(ctx, *signed, *ty, (*min, *max))
    }

    pub(crate) fn quant_blocks(_: &Context, blocks: &Option<Vec<i64>>) -> String {
        let pairs: Vec<String> = blocks.iter().flat_map(|b| b.chunks_exact(2)).map(|b| format!("{}:{}", b[0], b[1])).collect();
        format!("{{{}}}", pairs.join(", "))
    }

    pub(crate) fn quant_params(_: &Context, shape: &[i64], scales: &[String], zeros: &[i64], axis: &Option<i64>, blocks: &Option<Vec<i64>>) -> String {
        let leaves: Vec<String> = scales.iter().zip(zeros).map(|(s, z)| if *z == 0 { s.clone() } else { format!("{s}:{z}") }).collect();
        if blocks.is_some() {
            return Params::text(&leaves, shape);
        }
        let list = leaves.join(",");
        if axis.is_some() { format!("{{{list}}}") } else { list }
    }
}

/// 读到的参数表
#[derive(Default)]
struct Params {
    shape: Vec<i64>,
    scales: Vec<String>,
    zeros: Vec<i64>,
}

impl Params {
    /// `scale[:zero_point]`
    fn leaf(&mut self, p: &mut Cursor<'_, '_>) -> Result<(), ParseError> {
        self.scales.push(p.float()?);
        self.zeros.push(if p.eat(":") { p.signed()? } else { 0 });
        Ok(())
    }

    /// `{` 之后嵌套的参数表：每层一维，各维等长
    fn nested(&mut self, p: &mut Cursor<'_, '_>, depth: usize) -> Result<(), ParseError> {
        if self.shape.len() == depth {
            self.shape.push(0);
        }
        let mut n = 0;
        loop {
            if p.eat("{") {
                self.nested(p, depth + 1)?;
            } else {
                self.leaf(p)?;
            }
            n += 1;
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
        if self.shape[depth] != 0 && self.shape[depth] != n {
            return p.err("tensor literal is invalid; ranks are not consistent between elements");
        }
        self.shape[depth] = n;
        Ok(())
    }

    fn text(leaves: &[String], shape: &[i64]) -> String {
        let Some((&n, inner)) = shape.split_first() else { return leaves.concat() };
        let step = leaves.len() / usize::try_from(n).unwrap_or(1).max(1);
        let parts: Vec<String> = leaves.chunks(step.max(1)).map(|part| Self::text(part, inner)).collect();
        format!("{{{}}}", parts.join(", "))
    }
}
