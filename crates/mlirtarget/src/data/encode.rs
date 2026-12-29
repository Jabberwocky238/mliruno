//! 把常量初值编码成目标机器上的字节

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, FloatKind, Ty, TypeData};
use mlirformat::{Const, Printer, Scalar};

use crate::{Layout, TargetError};

/// 一个标量元素在目标机器上占几个字节；不支持的类型返回 `None`
pub(crate) fn elem_size(ctx: &Context, ty: Ty, layout: &Layout) -> Option<u64> {
    match ctx.ty_data(ty) {
        TypeData::Integer { width, .. } => Some(u64::from(width.div_ceil(8)).max(1)),
        TypeData::Index => Some(u64::from(layout.ptr_bytes)),
        TypeData::Float(FloatKind::F16 | FloatKind::BF16) => Some(2),
        TypeData::Float(FloatKind::F32) => Some(4),
        TypeData::Float(FloatKind::F64) => Some(8),
        _ => None,
    }
}

/// 位型 `bits` 的低 `size` 字节按目标的字节序接在 `out` 后面；`size` 超过 16 为 `None`
pub(crate) fn push_bits(out: &mut Vec<u8>, bits: u128, size: u64, layout: &Layout) -> Option<()> {
    let bytes = bits.to_le_bytes();
    let one = bytes.get(..size as usize)?;
    if layout.big_endian {
        out.extend(one.iter().rev());
    } else {
        out.extend_from_slice(one);
    }
    Some(())
}

/// 稠密常量 `a`（`dense<..>` / `sparse<..>`，自带类型）编码成字节
pub(crate) fn encode_dense(ctx: &Context, a: Attr, layout: &Layout) -> Result<Vec<u8>, TargetError> {
    let bad = || TargetError::new(format!("全局数据：不支持的初值 {}", Printer::attr_text(ctx, a)));
    let ty = ctx.attr_data(a).own_type().ok_or_else(bad)?;
    let elem = ctx.elem(ty);
    let size = elem_size(ctx, elem, layout).ok_or_else(|| TargetError::new(format!("全局数据：不支持的元素类型 {}", Printer::type_text(ctx, elem))))?;
    let count = ctx.element_count(ty).ok_or_else(bad)?;
    // 十六进制块就是按元素小端存放的字节，大的数据表都是这种，不必逐个元素读成 `Scalar`；
    // `index` 在块里总占 8 字节，与目标的指针宽不一定相同，走下面
    if elem != Ty::INDEX
        && let AttrData::Builtin { name, body, .. } = ctx.attr_data(a)
        && ctx.sym_str(*name) == "dense"
        && let Some(hex) = ctx.sym_str(*body).strip_prefix("<\"0x").and_then(|b| b.strip_suffix("\">"))
    {
        let raw = parse_hex(hex).ok_or_else(bad)?;
        let one = size as usize;
        let mut out = match raw.len() {
            n if n == one * count => raw,
            n if n == one => raw.repeat(count),
            n => return Err(TargetError::new(format!("全局数据：十六进制初值 {n} 字节，需要 {}", one * count))),
        };
        if layout.big_endian {
            out.chunks_mut(one).for_each(<[u8]>::reverse);
        }
        return Ok(out);
    }
    let c = Const::elements(ctx, a).filter(|c| c.is_splat() || c.values.len() == count).ok_or_else(bad)?;
    let mut out = Vec::with_capacity(count * size as usize);
    for i in 0..count {
        let bits = match c.at(i) {
            Scalar::Int(x) => x.bits(),
            Scalar::Float(x) => u128::from(x.bits),
            _ => return Err(bad()),
        };
        push_bits(&mut out, bits, size, layout).ok_or_else(bad)?;
    }
    Ok(out)
}

fn parse_hex(h: &str) -> Option<Vec<u8>> {
    let digit = |c: u8| char::from(c).to_digit(16).map(|d| d as u8);
    let (pairs, rest) = h.as_bytes().as_chunks::<2>();
    if !rest.is_empty() {
        return None;
    }
    pairs.iter().map(|&[h, l]| Some(digit(h)? << 4 | digit(l)?)).collect()
}
