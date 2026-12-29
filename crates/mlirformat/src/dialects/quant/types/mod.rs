//! quant 方言的类型（上游 `QuantTypes.h`、`TypeParser.cpp`）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, FloatKind, Signedness, Ty, TypeData, TypeTrait};

use crate::{ApFloat, Cursor, ParseError, Printer};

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
