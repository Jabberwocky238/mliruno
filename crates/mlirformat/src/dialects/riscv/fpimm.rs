//! `fli.s` / `fli.d` / `fli.h` 的浮点立即数 [`FliImm`]（Zfa 扩展）：32 个固定值之一，编码是下标。不是 op。
//!
//! - 汇编打印同 llvm-mc：`-1.0`、`min`、`1.52587890625e-05` … `inf`、`nan`。
//! - 汇编读入：`min` / `inf` / `nan`（大小写不论），或数值等于表中某项的浮点数（十进制 `1.25`、`1.250000e+00`，
//!   十六进制 `0x1.4p+0`，可带负号）。整数写法（`1`）不认，同 llvm-mc。
//! - IR 里写下标（`[imm = 16]`）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, AttrData};

use crate::{AsmCursor, AsmValue, Cursor, McBits, ParseError, PrintError, PropValue};
use mlircontext::Slot;

/// 汇编写法，下标即编码
const TEXT: [&str; 32] = [
    "-1.0", "min", "1.52587890625e-05", "3.0517578125e-05", "0.00390625", "0.0078125", "0.0625", "0.125", "0.25", "0.3125", "0.375", "0.4375",
    "0.5", "0.625", "0.75", "0.875", "1.0", "1.25", "1.5", "1.75", "2.0", "2.5", "3.0", "4.0", "8.0", "16.0", "128.0", "256.0", "32768.0",
    "65536.0", "inf", "nan",
];

/// `fli` 的立即数：[`TEXT`] 的下标（0–31）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FliImm(pub u8);

impl FliImm {
    /// 数值 `v` 对应的项（`min`、`nan` 只能写名字）
    fn of_value(v: f64) -> Option<Self> {
        (0..32u8).filter(|&i| i != 1 && i != 31).find(|&i| value(i) == v).map(Self)
    }

    fn checked(v: i128) -> Option<Self> {
        u8::try_from(v).ok().filter(|v| *v < 32).map(Self)
    }
}

/// 第 `i` 项的数值（`min` 为 0、`nan` 为 0：不参与按值匹配）
fn value(i: u8) -> f64 {
    match i {
        30 => f64::INFINITY,
        1 | 31 => 0.0,
        _ => TEXT[usize::from(i)].parse().unwrap_or(0.0),
    }
}

/// 十六进制浮点 `1.4p+0`（`0x` 已去掉）
fn hex_float(s: &str) -> Option<f64> {
    let (mant, exp) = s.split_once(['p', 'P'])?;
    let exp: i32 = exp.parse().ok()?;
    let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
    let mut v = 0f64;
    for c in int.chars() {
        v = v * 16.0 + f64::from(c.to_digit(16)?);
    }
    let mut scale = 1.0 / 16.0;
    for c in frac.chars() {
        v += f64::from(c.to_digit(16)?) * scale;
        scale /= 16.0;
    }
    Some(v * exp2i(exp))
}

/// 2 的整数次幂
fn exp2i(e: i32) -> f64 {
    let mut v = 1.0;
    let (b, n) = if e < 0 { (0.5, -e) } else { (2.0, e) };
    for _ in 0..n {
        v *= b;
    }
    v
}

impl AsmValue for FliImm {
    fn asm_print(&self) -> Result<String, PrintError> {
        TEXT.get(usize::from(self.0)).map(|s| String::from(*s)).ok_or_else(|| PrintError::new(format!("fli 立即数 {} 无效", self.0)))
    }

    fn asm_parse(p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let neg = p.eat("-");
        // 指数的正负号不在 `word` 里：`1.5e-05`、`0x1p+3` 分几段读
        let mut text = String::from(p.word()?);
        if (text.ends_with('e') && !text.starts_with("0x")) || (text.starts_with("0x") && text.ends_with('p')) {
            let s = if p.eat("-") { "-" } else if p.eat("+") { "+" } else { "" };
            text.push_str(s);
            text.push_str(p.word()?);
        }
        let named = match text.to_ascii_lowercase().as_str() {
            "min" => Some(1),
            "inf" => Some(30),
            "nan" => Some(31),
            _ => None,
        };
        if let Some(i) = named {
            return if neg && i != 30 { p.err(format!("fli 立即数 `-{text}` 无效")) } else if neg { p.err("fli 没有 -inf") } else { Ok(Self(i)) };
        }
        // 整数写法不认（同 llvm-mc）
        let v = match text.strip_prefix("0x") {
            Some(h) => hex_float(h),
            None if text.contains(['.', 'e']) => text.parse::<f64>().ok(),
            None => None,
        };
        let Some(v) = v else { return p.err(format!("fli 立即数 `{text}` 无效")) };
        match Self::of_value(if neg { -v } else { v }) {
            Some(x) => Ok(x),
            None => p.err(format!("{}{text} 不是 fli 能表示的值", if neg { "-" } else { "" })),
        }
    }
}

impl McBits for FliImm {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        (self.0 < 32).then_some(i64::from(self.0))
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::checked(i128::from(v))
    }
}

/// IR 里写下标（`[imm = 16]`）
impl PropValue for FliImm {
    fn from_attr(itn: &mlircontext::Interners, a: Option<Attr>, spec: &Slot) -> Result<Self, ()> {
        <u8 as PropValue>::from_attr(itn, a, spec).ok().and_then(|v| Self::checked(i128::from(v))).ok_or(())
    }

    fn to_attr(&self, itn: &mlircontext::Interners, _: &Slot) -> Option<Attr> {
        Some(itn.attr(AttrData::int(i128::from(self.0), None)))
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let v = <u8 as PropValue>::parse(p, spec)?;
        Self::checked(i128::from(v)).map_or_else(|| p.err(format!("fli 立即数下标 {v} 超出 0–31")), Ok)
    }

    fn print(&self, _: &mlircontext::Interners, _: &Slot) -> String {
        format!("{}", self.0)
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self(0)
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        <u8 as PropValue>::ahead(p, spec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 读入的各种写法（取自 llvm 的 test/MC/RISCV/zfa-valid.s）
    #[test]
    fn parse_forms() {
        let parse = |src: &str| {
            let mut cfg = mlircontext::ControlFlowGraph::new(&mlircontext::Context::new());
            let ssa = mlircontext::StaticSingleAssignment::new(&mut cfg);
            let top = ssa.cfg().top();
            FliImm::asm_parse(&mut AsmCursor::new(src, top)).ok()
        };
        for (src, i) in [("0x1.4p+0", 17), ("1.250000e+00", 17), ("-0x1p+0", 0), ("-1.000000e+00", 0), ("0x1p-16", 2), ("INF", 30), ("6.553600e+04", 29), ("0x1.cp-1", 15)] {
            assert_eq!(parse(src), Some(FliImm(i)), "{src}");
        }
        for src in ["1", "0.1", "-inf", "-min", "0x1.4", "2.0e"] {
            assert_eq!(parse(src), None, "{src}");
        }
    }

    #[test]
    fn values() {
        assert_eq!(hex_float("1.4p+0"), Some(1.25));
        assert_eq!(hex_float("1p-16"), Some(1.52587890625e-05));
        for i in (0..32u8).filter(|&i| i != 1 && i != 31) {
            assert_eq!(FliImm::of_value(value(i)), Some(FliImm(i)), "{i}");
        }
    }
}
