//! 把 `dense<..>` 初值编码成目标机器上的字节

use alloc::format;
use alloc::vec::Vec;

use mlircontext::{Attribute, FloatKind, Type};
use crate::{Layout, TargetError};

/// 一个标量元素在目标机器上占几个字节；不支持的类型返回 `None`
pub(crate) fn elem_size(ty: &Type<'_>, layout: &Layout) -> Option<u64> {
    match ty {
        Type::Integer { width, .. } => Some(u64::from(width.div_ceil(8)).max(1)),
        Type::Index => Some(u64::from(layout.ptr_bytes)),
        Type::Float(FloatKind::F16 | FloatKind::BF16) => Some(2),
        Type::Float(FloatKind::F32) => Some(4),
        Type::Float(FloatKind::F64) => Some(8),
        _ => None,
    }
}

/// `dense<..>` 初值（`count` 个 `elem` 元素）编码成字节；单个标量是 splat
pub(crate) fn encode_dense(a: &Attribute<'_>, elem: &Type<'_>, count: u64, layout: &Layout) -> Result<Vec<u8>, TargetError> {
    let size = elem_size(elem, layout).ok_or_else(|| TargetError::new(format!("全局数据：不支持的元素类型 {elem}")))?;
    let Attribute::Builtin { name, body, .. } = a else {
        return Err(TargetError::new(format!("全局数据：不支持的初值 {a:?}")));
    };
    if &**name != "dense" {
        return Err(TargetError::new(format!("全局数据：不支持的初值 {name}<..>")));
    }
    let body = body.trim();
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body).trim();
    let total = (count * size) as usize;
    // 十六进制块：按元素小端存放的原始字节（MLIR 的 `dense<"0x..">`）
    if let Some(hex) = body.strip_prefix("\"0x").and_then(|h| h.strip_suffix('"')) {
        if matches!(elem, Type::Integer { width: 1, .. }) {
            return Err(TargetError::new("全局数据：i1 的十六进制初值（按位打包）暂不支持"));
        }
        let raw = parse_hex(hex)?;
        let mut out = if raw.len() == total {
            raw
        } else if raw.len() == size as usize {
            raw.repeat(count as usize)
        } else {
            return Err(TargetError::new(format!("全局数据：十六进制初值 {} 字节，需要 {total}", raw.len())));
        };
        if layout.big_endian {
            out.chunks_mut(size as usize).for_each(<[u8]>::reverse);
        }
        return Ok(out);
    }
    let items: Vec<&str> = body.split(|c: char| matches!(c, '[' | ']' | ',') || c.is_whitespace()).filter(|s| !s.is_empty()).collect();
    let items = match items.len() as u64 {
        n if n == count => items,
        1 => items.repeat(count as usize),
        n => return Err(TargetError::new(format!("全局数据：初值有 {n} 个元素，需要 {count}"))),
    };
    let mut out = Vec::with_capacity(total);
    for s in items {
        let bits = scalar_bits(s, elem)?;
        let bytes = bits.to_le_bytes();
        let one = &bytes[..size as usize];
        if layout.big_endian {
            out.extend(one.iter().rev());
        } else {
            out.extend_from_slice(one);
        }
    }
    Ok(out)
}

fn parse_hex(h: &str) -> Result<Vec<u8>, TargetError> {
    if h.len() % 2 != 0 {
        return Err(TargetError::new("全局数据：十六进制初值长度不是偶数"));
    }
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).map_err(|_| TargetError::new(format!("全局数据：坏的十六进制 {h}"))))
        .collect()
}

fn bad(s: &str, ty: &Type<'_>) -> TargetError {
    TargetError::new(format!("全局数据：{s} 不是 {ty} 的值"))
}

/// 一个元素的位模式（低位起；最宽 16 字节，`i128` 的稠密数组常量）
fn scalar_bits(s: &str, ty: &Type<'_>) -> Result<u128, TargetError> {
    let hex = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"));
    match ty {
        Type::Integer { .. } | Type::Index => {
            // 十进制超过 i128 正数范围的（u128 的大值）按无符号读
            let v: u128 = match (s, hex) {
                ("true", _) => 1,
                ("false", _) => 0,
                (_, Some(h)) => u128::from_str_radix(h, 16).map_err(|_| bad(s, ty))?,
                _ => match s.parse::<i128>() {
                    Ok(v) => v as u128,
                    Err(_) => s.parse::<u128>().map_err(|_| bad(s, ty))?,
                },
            };
            Ok(v)
        }
        Type::Float(k) => {
            if let Some(h) = hex {
                return u128::from_str_radix(h, 16).map_err(|_| bad(s, ty));
            }
            let v: f64 = match s {
                "inf" => f64::INFINITY,
                "-inf" => f64::NEG_INFINITY,
                "nan" => f64::NAN,
                _ => s.parse().map_err(|_| bad(s, ty))?,
            };
            Ok(u128::from(match k {
                FloatKind::F64 => v.to_bits(),
                FloatKind::F32 => narrow(v, 8, 23),
                FloatKind::F16 => narrow(v, 5, 10),
                FloatKind::BF16 => narrow(v, 8, 7),
                _ => return Err(bad(s, ty)),
            }))
        }
        _ => Err(bad(s, ty)),
    }
}

/// f64 一次舍入（就近取偶）到 `eb` 位指数、`mb` 位尾数的二进制浮点，返回位模式
fn narrow(v: f64, eb: u32, mb: u32) -> u64 {
    let bits = v.to_bits();
    let sign = (bits >> 63) << (eb + mb);
    let exp = ((bits >> 52) & 0x7FF) as i64;
    let frac = bits & ((1 << 52) - 1);
    let max_exp = (1u64 << eb) - 1;
    if exp == 0x7FF {
        // 无穷 / NaN（NaN 取静默 NaN）
        return sign | max_exp << mb | if frac == 0 { 0 } else { 1 << (mb - 1) };
    }
    if exp == 0 {
        // f64 的次正规数对这些格式都太小
        return sign;
    }
    let bias = (1i64 << (eb - 1)) - 1;
    let m = frac | 1 << 52;
    let mut te = exp - 1023 + bias;
    let shift = if te >= 1 { 52 - i64::from(mb) } else { 52 - i64::from(mb) + 1 - te };
    if shift > 63 {
        return sign;
    }
    let shift = shift as u32;
    let half = 1u64 << (shift - 1);
    let rest = m & ((1 << shift) - 1);
    let mut r = m >> shift;
    if rest > half || (rest == half && r & 1 == 1) {
        r += 1;
    }
    if te < 1 {
        // 次正规（进位到 1 << mb 时恰好成为最小正规数）
        return sign | r;
    }
    if r == 1 << (mb + 1) {
        r >>= 1;
        te += 1;
    }
    if te as u64 >= max_exp {
        return sign | max_exp << mb;
    }
    sign | (te as u64) << mb | (r & ((1 << mb) - 1))
}

#[cfg(test)]
mod tests {
    use super::narrow;

    #[test]
    fn narrow_matches_native() {
        for v in [0.0, -0.0, 1.0, -2.5, 0.1, 3.4e38, 1e-40, 65504.0, 65520.0, 1e-7, 6e-8, f64::INFINITY, 1.0 + 2f64.powi(-11)] {
            assert_eq!(narrow(v, 8, 23), u64::from((v as f32).to_bits()), "f32 {v}");
        }
        // f16：最大值、溢出到无穷、最小次正规、就近取偶
        assert_eq!(narrow(65504.0, 5, 10), 0x7BFF);
        assert_eq!(narrow(65520.0, 5, 10), 0x7C00);
        assert_eq!(narrow(2f64.powi(-24), 5, 10), 0x0001);
        assert_eq!(narrow(1.0 + 2f64.powi(-11), 5, 10), 0x3C00);
        assert_eq!(narrow(1.0 + 3.0 * 2f64.powi(-11), 5, 10), 0x3C02);
        assert_eq!(narrow(-2.0, 5, 10), 0xC000);
        assert_eq!(narrow(f64::NAN, 5, 10), 0x7E00);
        // bf16
        assert_eq!(narrow(1.0, 8, 7), 0x3F80);
        assert_eq!(narrow(3.140625, 8, 7), 0x4049);
    }
}
