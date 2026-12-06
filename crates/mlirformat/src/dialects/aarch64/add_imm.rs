//! `aarch64.add_imm`：ADD (immediate)。
//!
//! ```text
//! 31 30 29 28    23 22 21      10 9   5 4   0
//! sf  0  0 100010  sh   imm12     Rn    Rd
//! ```
//!
//! - 操作数：`rn`（编号 31 为 SP），寄存器在操作数值的类型上；结果：`rd`（编号 31 为 SP），即结果类型。
//!   位宽（`sf`）取自寄存器类型。
//! - 属性：`imm`（0..=4095），`lsl12`（有则立即数左移 12 位）。
//! - IR 文字（custom 形式）：`%d = aarch64.add_imm %n, 16[, lsl 12] : !aarch64.x<1> -> !aarch64.x<0>`
//! - 汇编：`add <Xd|SP>, <Xn|SP>, #<imm>{, lsl #12}`；`imm == 0`、未移位且 Rd 或 Rn 为 SP 时首选别名
//!   `mov <Xd|SP>, <Xn|SP>`（GNU / LLVM 规则）。

use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{Attribute, Context, NamedAttr, Op, Operation, OperationState, Str, Type, ValueId};

use super::error::EncodeError;
use super::reg::{Gpr, R31};
use crate::{Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

/// ADD (immediate)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AddImm {
    /// 操作数 Rn 的值（寄存器在它的类型上）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器类型
    pub rd: Gpr,
    /// 12 位无符号立即数
    pub imm12: u16,
    /// 立即数左移 12 位（`sh` 位）
    pub lsl12: bool,
}

/// 固定位：bits[30:23] = `0 0 100010`
const FIXED: u32 = 0x1100_0000;
const FIXED_MASK: u32 = 0x7F80_0000;

impl<'a> Op<'a> for AddImm {
    const NAME: &str = "add_imm";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        let mut attrs = vec![NamedAttr {
            name: Str::from("imm"),
            value: Some(Attribute::Int { lit: Str::from(format!("{}", self.imm12)), ty: None }),
        }];
        if self.lsl12 {
            attrs.push(NamedAttr { name: Str::from("lsl12"), value: None });
        }
        OperationState { attrs, ..OperationState::default() }.operand(self.rn).result(self.rd.into())
    }
}

impl<'a> TryFrom<&Operation<'a>> for AddImm {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        let (&[rn], [rd]) = (op.operands(), op.result_types()) else { return Err(()) };
        let rd = Gpr::try_from(rd)?;
        if &**op.name() != "aarch64.add_imm" {
            return Err(());
        }
        let imm12 = match op.attr("imm").and_then(|a| a.value.as_ref()) {
            Some(Attribute::Int { lit, .. }) => lit.parse::<u16>().map_err(|_| ())?,
            _ => return Err(()),
        };
        if imm12 > 0xFFF {
            return Err(());
        }
        let lsl12 = match op.attr("lsl12").map(|a| a.value.as_ref()) {
            None | Some(Some(Attribute::Bool(false))) => false,
            Some(None | Some(Attribute::Unit | Attribute::Bool(true))) => true,
            Some(Some(_)) => return Err(()),
        };
        Ok(Self { rn, rd, imm12, lsl12 })
    }
}

impl<'a> IRParse<'a> for AddImm {
    /// ` %n, 16[, lsl 12] : <rn 类型> -> <rd 类型>`
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let rn = p.value(ssa)?;
        p.expect(",")?;
        let imm12: u16 = p.number()?;
        if imm12 > 0xFFF {
            return p.err("imm 超出 0..=4095");
        }
        let lsl12 = if p.eat(",") {
            if !p.eat_kw("lsl") || p.number::<u32>()? != 12 {
                return p.err("移位只能是 lsl 12");
            }
            true
        } else {
            false
        };
        p.expect(":")?;
        let rn_ty = p.ty()?;
        if Gpr::try_from(&rn_ty).is_err() {
            return p.err("rn 必须是 !aarch64.x / !aarch64.w");
        }
        p.typed(ssa, rn, rn_ty);
        p.expect("->")?;
        let rd_ty = p.ty()?;
        let Ok(rd) = Gpr::try_from(&rd_ty) else { return p.err("rd 必须是 !aarch64.x / !aarch64.w") };
        Ok(Self { rn, rd, imm12, lsl12 })
    }
}

impl IRPrint for AddImm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let shift = if self.lsl12 { ", lsl 12" } else { "" };
        format!(
            " {}, {}{shift} : {} -> {}",
            p.value(self.rn),
            self.imm12,
            ssa.value_type(self.rn),
            Type::from(self.rd)
        )
    }
}

impl AddImm {
    /// `(rd, rn)` 的寄存器：rd 在结构体上，rn 取自 `ssa` 中操作数值的类型；不是通用寄存器时为 `None`。
    pub fn regs(&self, ssa: &SsaCfg<'_>) -> Option<(Gpr, Gpr)> {
        Some((self.rd, Gpr::try_from(ssa.value_type(self.rn) as &Type<'_>).ok()?))
    }

    /// 编成一个 32 位字。
    pub fn encode(&self, rd: Gpr, rn: Gpr) -> Result<u32, EncodeError> {
        let (Some(d), Some(n)) = (rd.num, rn.num) else { return Err(EncodeError::Virtual) };
        if rd.wide != rn.wide {
            return Err(EncodeError::WidthMismatch);
        }
        if self.imm12 > 0xFFF {
            return Err(EncodeError::ImmOutOfRange);
        }
        Ok((rd.wide as u32) << 31
            | FIXED
            | (self.lsl12 as u32) << 22
            | (self.imm12 as u32) << 10
            | (n as u32) << 5
            | d as u32)
    }

    /// 从一个 32 位字解出立即数部分与 `(rd, rn)`；不是本编码返回 `None`。
    pub fn decode(word: u32) -> Option<(Self, Gpr, Gpr)> {
        if word & FIXED_MASK != FIXED {
            return None;
        }
        let wide = word >> 31 != 0;
        let reg = |n: u32| Gpr { wide, num: Some((n & 0x1F) as u8) };
        let rd = reg(word);
        let op = Self { rd, imm12: ((word >> 10) & 0xFFF) as u16, lsl12: (word >> 22) & 1 != 0, ..Self::default() };
        Some((op, rd, reg(word >> 5)))
    }

    /// 汇编文本（首选形式，含 `mov` 别名）；寄存器未分配时返回 `None`。
    pub fn asm_print(&self, rd: Gpr, rn: Gpr) -> Option<String> {
        let (d, n) = (rd.asm_name(R31::Sp)?, rn.asm_name(R31::Sp)?);
        let sp = rd.num == Some(31) || rn.num == Some(31);
        Some(match (self.imm12, self.lsl12) {
            (0, false) if sp => format!("mov {d}, {n}"),
            (imm, false) => format!("add {d}, {n}, #{imm}"),
            (imm, true) => format!("add {d}, {n}, #{imm}, lsl #12"),
        })
    }

    /// 读入 `add` 的操作数部分：`<Xd|SP>, <Xn|SP>, #<imm>{, lsl #0|12}`。
    pub fn asm_parse_operands(src: &str) -> Result<(Self, Gpr, Gpr), ParseError> {
        let mut parts = src.split(',').map(str::trim);
        let mut next = |what: &str| parts.next().ok_or_else(|| ParseError::new(0, format!("缺少{what}")));
        let rd = Gpr::from_asm(next("目的寄存器")?, R31::Sp).ok_or_else(|| ParseError::new(0, "目的寄存器无效"))?;
        let rn = Gpr::from_asm(next("源寄存器")?, R31::Sp).ok_or_else(|| ParseError::new(0, "源寄存器无效"))?;
        if rd.wide != rn.wide {
            return Err(ParseError::new(0, "寄存器位宽不一致"));
        }
        let imm12 = parse_imm(next("立即数")?).filter(|&v| v <= 0xFFF).ok_or_else(|| ParseError::new(0, "立即数无效"))?;
        let lsl12 = match next("移位") {
            Err(_) => false,
            Ok(s) => match s.split_whitespace().collect::<alloc::vec::Vec<_>>().as_slice() {
                ["lsl", "#0"] => false,
                ["lsl", "#12"] => true,
                _ => return Err(ParseError::new(0, "移位只能是 lsl #0 或 lsl #12")),
            },
        };
        if parts.next().is_some() {
            return Err(ParseError::new(0, "多余的操作数"));
        }
        Ok((Self { rd, imm12: imm12 as u16, lsl12, ..Self::default() }, rd, rn))
    }
}

/// `#16`、`#0x10`
fn parse_imm(s: &str) -> Option<u32> {
    let s = s.strip_prefix('#')?;
    match s.strip_prefix("0x") {
        Some(h) => u32::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    const CASES: &[(&str, u32)] = &[
        ("add x0, x1, #16", 0x9100_4020),
        ("add w3, wsp, #4095, lsl #12", 0x117F_FFE3),
        ("mov sp, x9", 0x9100_013F),
        ("add x30, x29, #0", 0x9100_03BE),
    ];

    #[test]
    fn decode_then_print() {
        for &(asm, word) in CASES {
            let (op, rd, rn) = AddImm::decode(word).unwrap();
            assert_eq!(op.encode(rd, rn), Ok(word), "{asm}");
            assert_eq!(op.asm_print(rd, rn).as_deref(), Some(asm));
        }
    }

    #[test]
    fn parse_then_encode() {
        let (op, rd, rn) = AddImm::asm_parse_operands("x0, x1, #0x10").unwrap();
        assert_eq!(op.encode(rd, rn), Ok(0x9100_4020));
        let (op, rd, rn) = AddImm::asm_parse_operands("w3, wsp, #4095, lsl #12").unwrap();
        assert_eq!(op.encode(rd, rn), Ok(0x117F_FFE3));
    }

    #[test]
    fn rejects() {
        assert!(AddImm::decode(0xD65F_03C0).is_none()); // ret
        assert!(AddImm::asm_parse_operands("x0, w1, #1").is_err());
        assert!(AddImm::asm_parse_operands("x0, x1, #4096").is_err());
        assert!(AddImm::asm_parse_operands("x0, xzr, #1").is_err());
        let virt = Gpr { wide: true, num: None };
        assert_eq!(AddImm::default().encode(virt, Gpr::x(1)), Err(EncodeError::Virtual));
        assert_eq!(AddImm::default().encode(Gpr::x(0), Gpr::w(1)), Err(EncodeError::WidthMismatch));
    }

    #[test]
    fn state_round_trip() {
        let op = AddImm { rd: Gpr::x(0), imm12: 16, lsl12: true, ..AddImm::default() };
        let st: OperationState<'_> = op.state();
        assert_eq!(st.results, vec![vec![Type::from(Gpr::x(0))]]);
        assert_eq!(st.attrs.len(), 2);
        assert!(AddImm::try_from(&Operation::new("aarch64.add_imm")).is_err()); // 缺操作数与 imm
    }
}
