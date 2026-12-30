//! aarch64 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）：各字段放得进编码。编码前查的也是这里的 `ok`。

use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::Context;

use crate::dialects::aarch64::{DataReg, Gpr, Lo12};
use crate::{Constraint, Reg, VerifyMsg};

/// `rd` 的位宽
const fn bits(rd: Gpr) -> u32 {
    if rd.wide { 64 } else { 32 }
}

/// `add` 的立即数在 0..=4095，或是不移位的 `:lo12:` 符号
pub(crate) struct AddImmRange;

impl AddImmRange {
    pub(crate) fn ok(imm: &Lo12, lsl12: bool) -> Result<(), &'static str> {
        match imm {
            Lo12::Imm(v) if !(0..=0xFFF).contains(v) => Err("imm 超出 0..=4095"),
            Lo12::Symbol(_) if lsl12 => Err(":lo12: 符号不能再移位"),
            _ => Ok(()),
        }
    }
}

impl Constraint<(&Lo12, &bool)> for AddImmRange {
    fn check(_: &Context, (imm, lsl12): (&Lo12, &bool)) -> Result<(), VerifyMsg> {
        Self::ok(imm, *lsl12).map_err(|e| String::from(e).into())
    }
}

/// 立即数在 0..=4095
pub(crate) struct Imm12Range;

impl Imm12Range {
    pub(crate) fn ok(imm12: u16) -> Result<(), &'static str> {
        if imm12 > 0xFFF { Err("imm 超出 0..=4095") } else { Ok(()) }
    }
}

impl Constraint<(&u16,)> for Imm12Range {
    fn check(_: &Context, (imm12,): (&u16,)) -> Result<(), VerifyMsg> {
        Self::ok(*imm12).map_err(|e| String::from(e).into())
    }
}

/// 隐式写的结果都是物理寄存器（有编号）
pub(crate) struct PhysRegs;

impl Constraint<(&Vec<DataReg>,)> for PhysRegs {
    fn check(_: &Context, (regs,): (&Vec<DataReg>,)) -> Result<(), VerifyMsg> {
        if regs.iter().all(|r| r.num().is_some()) { Ok(()) } else { Err(String::from("隐式写的结果须为物理寄存器").into()) }
    }
}

/// `tbz` / `tbnz` 测试的位在 0..64
pub(crate) struct TestBitRange;

impl Constraint<(&u8,)> for TestBitRange {
    fn check(_: &Context, (bit,): (&u8,)) -> Result<(), VerifyMsg> {
        if *bit < 64 { Ok(()) } else { Err(String::from("测试位应在 0..64").into()) }
    }
}

/// 扩展方式与移位量在范围内
pub(crate) struct ExtRange;

impl ExtRange {
    pub(crate) fn ok(option: u8, amount: u8) -> Result<(), &'static str> {
        if option > 7 || amount > 4 { Err("option / 移位量超出范围") } else { Ok(()) }
    }
}

impl Constraint<(&u8, &u8)> for ExtRange {
    fn check(_: &Context, (option, amount): (&u8, &u8)) -> Result<(), VerifyMsg> {
        Self::ok(*option, *amount).map_err(|e| String::from(e).into())
    }
}

/// `hw` 选的 16 位段在位宽内
pub(crate) struct HwRange;

impl HwRange {
    pub(crate) fn ok(hw: u8, rd: Gpr) -> Result<(), &'static str> {
        if hw > 3 || (!rd.wide && hw > 1) { Err("hw 超出位宽") } else { Ok(()) }
    }
}

impl Constraint<(&u8, &Gpr)> for HwRange {
    fn check(_: &Context, (hw, rd): (&u8, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*hw, *rd).map_err(|e| String::from(e).into())
    }
}

/// 立即数是这个位宽下能编码的位掩码
pub(crate) struct BitMask;

impl BitMask {
    pub(crate) fn ok(imm: u64, rd: Gpr) -> Result<(), &'static str> {
        Self::encode(imm, rd.wide).map(|_| ()).ok_or("立即数不是可编码的位掩码")
    }
}

impl Constraint<(&u64, &Gpr)> for BitMask {
    fn check(_: &Context, (imm, rd): (&u64, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*imm, *rd).map_err(|e| String::from(e).into())
    }
}

/// 移位种类有效，移位量小于位宽
pub(crate) struct RotateRange;

impl RotateRange {
    pub(crate) fn ok(shift: u8, amount: u8, rd: Gpr) -> Result<(), &'static str> {
        if shift > 3 {
            Err("移位种类无效")
        } else if u32::from(amount) >= bits(rd) {
            Err("移位量超出位宽")
        } else {
            Ok(())
        }
    }
}

impl Constraint<(&u8, &u8, &Gpr)> for RotateRange {
    fn check(_: &Context, (shift, amount, rd): (&u8, &u8, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*shift, *amount, *rd).map_err(|e| String::from(e).into())
    }
}

/// `immr` / `imms` 小于位宽
pub(crate) struct FieldRange;

impl FieldRange {
    pub(crate) fn ok(immr: u8, imms: u8, rd: Gpr) -> Result<(), &'static str> {
        let w = bits(rd);
        if u32::from(immr) >= w || u32::from(imms) >= w {
            Err("immr / imms 超出位宽")
        } else {
            Ok(())
        }
    }
}

impl Constraint<(&u8, &u8, &Gpr)> for FieldRange {
    fn check(_: &Context, (immr, imms, rd): (&u8, &u8, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*immr, *imms, *rd).map_err(|e| String::from(e).into())
    }
}

/// `lsb` 小于位宽
pub(crate) struct LsbRange;

impl LsbRange {
    pub(crate) fn ok(lsb: u8, rd: Gpr) -> Result<(), &'static str> {
        if u32::from(lsb) >= bits(rd) { Err("lsb 超出位宽") } else { Ok(()) }
    }
}

impl Constraint<(&u8, &Gpr)> for LsbRange {
    fn check(_: &Context, (lsb, rd): (&u8, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*lsb, *rd).map_err(|e| String::from(e).into())
    }
}

/// 移位种类是 lsl / lsr / asr，移位量小于位宽
pub(crate) struct ShiftRange;

impl ShiftRange {
    pub(crate) fn ok(shift: u8, amount: u8, rd: Gpr) -> Result<(), &'static str> {
        if shift > 2 {
            Err("移位只能是 lsl / lsr / asr")
        } else if u32::from(amount) >= bits(rd) {
            Err("移位量超出位宽")
        } else {
            Ok(())
        }
    }
}

impl Constraint<(&u8, &u8, &Gpr)> for ShiftRange {
    fn check(_: &Context, (shift, amount, rd): (&u8, &u8, &Gpr)) -> Result<(), VerifyMsg> {
        Self::ok(*shift, *amount, *rd).map_err(|e| String::from(e).into())
    }
}

/// 按编码前的检查校验字段的 op
pub(crate) trait Checked {
    fn checked(&self) -> Result<(), String>;
}

/// 约束：op 的字段放得进编码。各 op 起别名 `type Fits = Encodable<自己>`，写 `traits(Fits())`；
/// 限制牵涉的字段随寻址形式与数据种类而定，所以看整个 op，不逐个字段列
pub(crate) struct Encodable<T>(PhantomData<T>);

impl<T: Checked> Constraint<&T> for Encodable<T> {
    fn check(_: &Context, op: &T) -> Result<(), VerifyMsg> {
        op.checked().map_err(Into::into)
    }
}
