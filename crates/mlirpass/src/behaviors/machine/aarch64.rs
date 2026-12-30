//! aarch64 机器 op 的角色与登记

use mlircontext::{StaticSingleAssignment, ValueId};
use mlirformat::dialects::aarch64::{self, Lo12};

use super::MachineOp;
use crate::behaviors::Behaviors;

pub(super) fn register(b: &mut Behaviors) {
    b.op::<aarch64::AddImm>().role(); b.op::<aarch64::SubImm>().role(); b.op::<aarch64::Fmov>().role(); b.op::<aarch64::Movz>().role(); b.op::<aarch64::Movn>().role(); b.op::<aarch64::Movk>().role(); b.op::<aarch64::Bfm>().role();
    // 加宽乘加：累加值与结果同一个寄存器
    b.op::<aarch64::UmlalV8b>().role(); b.op::<aarch64::Umlal2V16b>().role(); b.op::<aarch64::UmlalV4h>().role(); b.op::<aarch64::Umlal2V8h>().role(); b.op::<aarch64::UmlalV2s>().role(); b.op::<aarch64::Umlal2V4s>().role(); b.op::<aarch64::SmlalV8b>().role(); b.op::<aarch64::Smlal2V16b>().role(); b.op::<aarch64::SmlalV4h>().role(); b.op::<aarch64::Smlal2V8h>().role(); b.op::<aarch64::SmlalV2s>().role(); b.op::<aarch64::Smlal2V4s>().role();
    b.op::<aarch64::MlaV>().role(); b.op::<aarch64::MlsV>().role();
    // 移位累加：累加值与结果同一个寄存器
    b.op::<aarch64::Fcvtn2V4s>().role();
    b.op::<aarch64::UsraV16b>().role(); b.op::<aarch64::UsraV8h>().role(); b.op::<aarch64::UsraV4s>().role(); b.op::<aarch64::UsraV2d>().role(); b.op::<aarch64::SsraV16b>().role(); b.op::<aarch64::SsraV8h>().role(); b.op::<aarch64::SsraV4s>().role(); b.op::<aarch64::SsraV2d>().role();
    // 后变址：回写的基址与基址同一个寄存器
    b.op::<aarch64::LdrPost>().role(); b.op::<aarch64::LdrbPost>().role(); b.op::<aarch64::LdrhPost>().role(); b.op::<aarch64::LdrsbWPost>().role(); b.op::<aarch64::LdrsbXPost>().role(); b.op::<aarch64::LdrshWPost>().role(); b.op::<aarch64::LdrshXPost>().role(); b.op::<aarch64::LdrswPost>().role(); b.op::<aarch64::StrPost>().role();
    b.op::<aarch64::InsGprB>().role(); b.op::<aarch64::InsLaneB>().role(); b.op::<aarch64::InsGprH>().role(); b.op::<aarch64::InsLaneH>().role(); b.op::<aarch64::InsGprS>().role(); b.op::<aarch64::InsLaneS>().role(); b.op::<aarch64::InsGprD>().role(); b.op::<aarch64::InsLaneD>().role();
    b.op::<aarch64::Bl>().role(); b.op::<aarch64::Blr>().role(); b.op::<aarch64::Ret>().role(); b.op::<aarch64::TailB>().role(); b.op::<aarch64::TailBr>().role(); b.op::<aarch64::Invoke>().role();
    b.op::<aarch64::BCond>().role(); b.op::<aarch64::Cbz>().role(); b.op::<aarch64::Cbnz>().role(); b.op::<aarch64::Fallthrough>().role();
    b.op::<aarch64::Tbz>().role(); b.op::<aarch64::Tbnz>().role();
    b.op::<aarch64::OrrV>().role();
    b.op::<aarch64::AddsImm>().role(); b.op::<aarch64::SubsImm>().role(); b.op::<aarch64::AddShift>().role(); b.op::<aarch64::SubShift>().role(); b.op::<aarch64::AddsShift>().role(); b.op::<aarch64::SubsShift>().role(); b.op::<aarch64::AddExt>().role(); b.op::<aarch64::SubExt>().role();
    b.op::<aarch64::AndImm>().role(); b.op::<aarch64::OrrImm>().role(); b.op::<aarch64::EorImm>().role(); b.op::<aarch64::AndsImm>().role(); b.op::<aarch64::AndShift>().role(); b.op::<aarch64::OrrShift>().role(); b.op::<aarch64::EorShift>().role(); b.op::<aarch64::AndsShift>().role();
    b.op::<aarch64::BicShift>().role(); b.op::<aarch64::OrnShift>().role(); b.op::<aarch64::EonShift>().role(); b.op::<aarch64::Ubfm>().role(); b.op::<aarch64::Sbfm>().role(); b.op::<aarch64::Extr>().role(); b.op::<aarch64::Madd>().role(); b.op::<aarch64::Msub>().role();
    b.op::<aarch64::Smaddl>().role(); b.op::<aarch64::Umaddl>().role(); b.op::<aarch64::Smulh>().role(); b.op::<aarch64::Umulh>().role(); b.op::<aarch64::Sdiv>().role(); b.op::<aarch64::Udiv>().role(); b.op::<aarch64::Lslv>().role(); b.op::<aarch64::Lsrv>().role();
    b.op::<aarch64::Adc>().role(); b.op::<aarch64::Sbc>().role();
    b.op::<aarch64::Asrv>().role(); b.op::<aarch64::Rorv>().role(); b.op::<aarch64::Csel>().role(); b.op::<aarch64::Csinc>().role(); b.op::<aarch64::Csinv>().role(); b.op::<aarch64::Csneg>().role(); b.op::<aarch64::Clz>().role(); b.op::<aarch64::Rbit>().role();
    b.op::<aarch64::Rev>().role(); b.op::<aarch64::Rev16>().role(); b.op::<aarch64::Rev32>().role(); b.op::<aarch64::LdrReg>().role(); b.op::<aarch64::LdrbReg>().role(); b.op::<aarch64::LdrhReg>().role(); b.op::<aarch64::LdrsbReg>().role(); b.op::<aarch64::LdrshReg>().role();
    b.op::<aarch64::LdrswReg>().role(); b.op::<aarch64::StrReg>().role(); b.op::<aarch64::StrbReg>().role(); b.op::<aarch64::StrhReg>().role(); b.op::<aarch64::CcmpImm>().role(); b.op::<aarch64::CcmpReg>().role(); b.op::<aarch64::CcmnImm>().role(); b.op::<aarch64::CcmnReg>().role();
    b.op::<aarch64::Ldr>().role(); b.op::<aarch64::Ldrb>().role(); b.op::<aarch64::Ldrh>().role(); b.op::<aarch64::Ldrsb>().role(); b.op::<aarch64::Ldrsh>().role(); b.op::<aarch64::Ldrsw>().role(); b.op::<aarch64::Str>().role(); b.op::<aarch64::Strb>().role(); b.op::<aarch64::Strh>().role();
    b.op::<aarch64::Ldar>().role(); b.op::<aarch64::LdarB>().role(); b.op::<aarch64::StlrB>().role(); b.op::<aarch64::LdarH>().role(); b.op::<aarch64::StlrH>().role(); b.op::<aarch64::LdarW>().role(); b.op::<aarch64::StlrW>().role(); b.op::<aarch64::Stlr>().role();
}

/// 基址是 `sp` 时的立即数偏移
fn imm_at(rn: ValueId, offset: &Lo12, sp: ValueId) -> Option<i64> {
    match offset {
        Lo12::Imm(k) if rn == sp => Some(*k),
        _ => None,
    }
}

/// `add rd, rn, #0` 是拷贝；立即数是相对 sp 的偏移
/// 普通整数运算、比较、位域、条件选择与单个寄存器的读写：operand 寄存器可任意换（分配后的复制传播只改这类 op）
impl<'a> MachineOp<'a> for aarch64::AddsImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubsImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddsShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubsShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddExt {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::SubExt {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::OrrImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::EorImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndsImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::OrrShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::EorShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AndsShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::BicShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::OrnShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::EonShift {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Ubfm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Sbfm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Extr {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Madd {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Msub {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Smaddl {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Umaddl {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Smulh {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Umulh {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Sdiv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Udiv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Lslv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Lsrv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Asrv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rorv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csel {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csinc {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Adc {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Sbc {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csinv {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Csneg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Clz {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rbit {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rev {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rev16 {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Rev32 {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrbReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrhReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrsbReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrshReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdrswReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StrReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StrbReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StrhReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmpImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmpReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmnImm {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::CcmnReg {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::AddImm {
    fn plain_operands() -> bool {
        true
    }

    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.imm == Lo12::Imm(0) && !op.lsl12).then_some(op.rn));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        let Lo12::Imm(k) = self.imm else { return None };
        (self.rn == sp).then_some(if self.lsl12 { k << 12 } else { k })
    }

    const ADDS_CONST: Option<fn(&Self) -> bool> = Some(|op| matches!(op.imm, Lo12::Imm(_)));
}

impl<'a> MachineOp<'a> for aarch64::SubImm {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        let k = i64::from(self.imm12);
        (self.rn == sp).then_some(-(if self.lsl12 { k << 12 } else { k }))
    }

    const ADDS_CONST: Option<fn(&Self) -> bool> = Some(|_| true);
}

/// `orr vd.16b, vn.16b, vn.16b`（`mov vd.16b, vn.16b`）是拷贝
impl<'a> MachineOp<'a> for aarch64::OrrV {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.rn == op.rm && op.rd.q).then_some(op.rn));
}

impl<'a> MachineOp<'a> for aarch64::Fmov {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.rn));
}

/// 常量：可在用处重做
impl<'a> MachineOp<'a> for aarch64::Movz {
    const REMAT: Option<fn(&Self) -> bool> = Some(|_| true);
}

impl<'a> MachineOp<'a> for aarch64::Movn {
    const REMAT: Option<fn(&Self) -> bool> = Some(|_| true);
}

/// 读改写：结果与第 0 个 operand 同一个寄存器；接在常量后面也是常量
impl<'a> MachineOp<'a> for aarch64::Movk {
    fn tied() -> Option<usize> {
        Some(0)
    }

    const REMAT: Option<fn(&Self) -> bool> = Some(|_| true);
}

impl<'a> MachineOp<'a> for aarch64::Bfm {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UmlalV8b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Umlal2V16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UmlalV4h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Umlal2V8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprB {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneB {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrbPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrhPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrsbWPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrsbXPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrshWPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrshXPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址取数：回写的基址（第 1 个结果）与基址（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::LdrswPost {
    fn tied_def() -> Option<(usize, usize)> {
        Some((1, 0))
    }
}

/// 后变址存数：回写的基址（唯一的结果）与基址（第 1 个 operand，第 0 个是存的值）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::StrPost {
    fn tied() -> Option<usize> {
        Some(1)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprH {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneH {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprS {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneS {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsGprD {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 换一道（INS）：结果与原向量（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::InsLaneD {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 写高半（向量）：结果与低半（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Fcvtn2V4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UsraV2d {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 移位累加（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SsraV2d {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 乘加 / 乘减（向量）：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::MlaV {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 见 [`aarch64::MlaV`]
impl<'a> MachineOp<'a> for aarch64::MlsV {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::UmlalV2s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Umlal2V4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SmlalV8b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Smlal2V16b {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SmlalV4h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Smlal2V8h {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::SmlalV2s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

/// 加宽乘加：结果与累加值（第 0 个 operand）同一个寄存器
impl<'a> MachineOp<'a> for aarch64::Smlal2V4s {
    fn tied() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Bl {
    fn is_call() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Blr {
    fn is_call() -> bool {
        true
    }
}

/// 调用并终结本块：正常返回落空到第 0 个后继
impl<'a> MachineOp<'a> for aarch64::Invoke {
    fn is_call() -> bool {
        true
    }

    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ret {
    fn is_ret() -> bool {
        true
    }
}

/// 尾跳转：选指令给的（保证的尾调用）隐式读第一个就是 x30
impl<'a> MachineOp<'a> for aarch64::TailB {
    fn is_ret() -> bool {
        true
    }

    fn jumps_away() -> bool {
        true
    }
}

/// 第 0 个 operand 是跳转地址
impl<'a> MachineOp<'a> for aarch64::TailBr {
    fn is_ret() -> bool {
        true
    }

    fn ra_operand() -> usize {
        1
    }

    fn jumps_away() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::BCond {
    fn fall() -> Option<usize> {
        Some(1)
    }

    /// 条件码最低位取反即逻辑非（`al` / `nv` 不取反）
    fn inverted(&self) -> Option<Self> {
        if self.cond.0 >= 14 {
            return None;
        }
        let mut b = self.clone();
        b.cond = aarch64::Cond(self.cond.0 ^ 1);
        core::mem::swap(&mut b.dest, &mut b.fall);
        core::mem::swap(&mut b.dest_args, &mut b.fall_args);
        Some(b)
    }
}

impl<'a> MachineOp<'a> for aarch64::Cbz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Cbnz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Tbz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Tbnz {
    fn fall() -> Option<usize> {
        Some(1)
    }
}

impl<'a> MachineOp<'a> for aarch64::Fallthrough {
    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldr {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldar {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdarB {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StlrB {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdarH {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StlrH {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::LdarW {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::StlrW {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Stlr {
    fn plain_operands() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrb {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrh {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsb {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsh {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Ldrsw {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Str {
    fn plain_operands() -> bool {
        true
    }

    const STORED_VALUE: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.data));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Strb {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}

impl<'a> MachineOp<'a> for aarch64::Strh {
    fn plain_operands() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        imm_at(self.rn, &self.offset, sp)
    }
}
