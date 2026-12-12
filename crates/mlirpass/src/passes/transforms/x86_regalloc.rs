//! `X86RegAlloc`：x86 方言（x86-64，SysV）的寄存器分配与栈帧，跑在 [`LlvmToX86`](crate::LlvmToX86) 之后。
//! 步骤见 `regalloc.rs`（分配交给 regalloc2）；这里是 x86 的寄存器表、op 角色与发射：
//!
//! - 通用寄存器（编号 rax 0、rcx 1、rdx 2、rbx 3、rsp 4、rbp 5、rsi 6、rdi 7、r8–r15）：调用者保存的 rax rcx rdx rsi rdi r8–r11 先用，
//!   被调用者保存的 rbx r12–r15（不作帧指针时还有 rbp）；rsp 不参与分配。
//! - 向量寄存器：xmm0–xmm15 都是调用者保存的（SysV）。
//! - 返回地址在栈上（没有返回地址寄存器）：进入时 `rsp ≡ 8 (mod 16)`，帧大小按此对齐（[`Isa::entry_pushed`]）。
//! - 拷贝是 `mov r64, r64` 与 `movaps`；两地址指令（`add`、`imul`、`shl`、`setcc`、`cmovcc`、`addsd` …）的结果复用第 0 个 operand；
//!   调用是 `call` / `call r64`，返回是 `ret`；跳转经 `jmp` / 落空 / `jcc`（落空是第 1 个后继）。
//! - 栈槽 8 字节，访存的位移是 32 位，不用现算地址；常量 / 地址经 `lea`。条件标志是值，不参与分配：
//!   分配插入的 `mov` / `lea` 都不改标志。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IntoStatic, OpId, Type, ValueId};
use mlirformat::dialects::x86::{self, Addr, Disp, Gpr, Size, VecWidth, Vreg};
use mlirformat::{Exec, Reg, SsaCfg};
use regalloc2::RegClass;

use super::regalloc::{self, ClassRegs, Cursor, Cx, Isa, MachineOp, RegFile, Roles};
use crate::{Pass, PassCx, PassError};

/// x86-64 的寄存器分配与栈帧
#[derive(Default)]
pub struct X86RegAlloc {
    fast: bool,
}

impl X86RegAlloc {
    pub fn new() -> Self {
        Self::default()
    }

    /// 用 regalloc2 的 Fastalloc（O0：编译快、产物差些）；缺省用 Ion（O1 及以上）
    pub fn fast(mut self, on: bool) -> Self {
        self.fast = on;
        self
    }
}

impl Pass for X86RegAlloc {
    fn name(&self) -> &str {
        "x86-regalloc"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        regalloc::run(ssa, cx.dialects(), op, &X86::new(), self.fast).map_err(|e| PassError::new(self.name(), e))
    }
}

/// 栈指针、帧指针的编号
const RSP: u8 = 4;
const RBP: u8 = 5;

/// 值的寄存器：类与物理编号（`None` 为虚拟）
fn reg_of(t: &Type<'_>) -> Option<(RegClass, Option<u8>)> {
    if let Ok(g) = Gpr::try_from(t) {
        return Some((RegClass::Int, g.num));
    }
    Vreg::from_type(t).ok().map(|v| (RegClass::Float, v.num))
}

/// `[base + off]`
fn disp(off: i64) -> Addr {
    Addr { disp: Disp::Imm(off), ..Addr::default() }
}

/// 内存操作数是 `[sp + 常量]`（没有变址）时的常量
fn sp_disp(base: Option<ValueId>, index: Option<ValueId>, addr: &Addr, sp: ValueId) -> Option<i64> {
    match (&addr.disp, base, index) {
        (Disp::Imm(d), Some(b), None) if b == sp && !addr.rip => Some(*d),
        _ => None,
    }
}

/// x86 的发射与 op 角色表
struct X86 {
    roles: Roles,
}

impl X86 {
    fn new() -> Self {
        let mut roles = Roles::default();
        roles.add::<x86::MovRr>().add::<x86::MovapsRr>().add::<x86::Lea>();
        roles.add::<x86::Call>().add::<x86::CallR64>().add::<x86::Ret>().add::<x86::JccRel32>().add::<x86::Fallthrough>();
        roles.add::<x86::MovRm>().add::<x86::MovMr>().add::<x86::MovMi>().add::<x86::MovsdRm>().add::<x86::MovsdMr>().add::<x86::MovssRm>().add::<x86::MovssMr>();
        roles.add::<x86::MovsxRm64>().add::<x86::MovsxdRm>().add::<x86::MovzxRm64>();
        roles.add::<x86::AddRr>().add::<x86::AddRi>().add::<x86::SubRr>().add::<x86::SubRi>().add::<x86::AndRr>().add::<x86::AndRi>();
        roles.add::<x86::OrRr>().add::<x86::OrRi>().add::<x86::XorRr>().add::<x86::XorRi>().add::<x86::AdcRr>().add::<x86::SbbRr>();
        roles.add::<x86::ImulRr>().add::<x86::NegR>().add::<x86::NotR>();
        roles.add::<x86::ShlRi>().add::<x86::ShrRi>().add::<x86::SarRi>().add::<x86::ShlRf>().add::<x86::ShrRf>().add::<x86::SarRf>();
        roles.add::<x86::SetoR>().add::<x86::SetnoR>().add::<x86::SetbR>().add::<x86::SetaeR>().add::<x86::SeteR>().add::<x86::SetneR>().add::<x86::SetbeR>().add::<x86::SetaR>();
        roles.add::<x86::SetsR>().add::<x86::SetnsR>().add::<x86::SetpR>().add::<x86::SetnpR>().add::<x86::SetlR>().add::<x86::SetgeR>().add::<x86::SetleR>().add::<x86::SetgR>();
        roles.add::<x86::CmovoRr>().add::<x86::CmovnoRr>().add::<x86::CmovbRr>().add::<x86::CmovaeRr>().add::<x86::CmoveRr>().add::<x86::CmovneRr>().add::<x86::CmovbeRr>().add::<x86::CmovaRr>();
        roles.add::<x86::CmovsRr>().add::<x86::CmovnsRr>().add::<x86::CmovpRr>().add::<x86::CmovnpRr>().add::<x86::CmovlRr>().add::<x86::CmovgeRr>().add::<x86::CmovleRr>().add::<x86::CmovgRr>();
        roles.add::<x86::AddsdRr>().add::<x86::SubsdRr>().add::<x86::MulsdRr>().add::<x86::DivsdRr>().add::<x86::AddssRr>().add::<x86::SubssRr>().add::<x86::MulssRr>().add::<x86::DivssRr>();
        roles.add::<x86::XorpsRr>().add::<x86::AndpsRr>().add::<x86::AndpdRr>().add::<x86::MaxsdRr>().add::<x86::MinsdRr>().add::<x86::MaxssRr>().add::<x86::MinssRr>();
        roles.add::<x86::Cvtsi2sdRr>().add::<x86::Cvtsi2ssRr>().add::<x86::Cvtss2sdRr>().add::<x86::Cvtsd2ssRr>().add::<x86::SqrtsdRr>().add::<x86::SqrtssRr>();
        Self { roles }
    }
}

/// `mov r64, r64` 是拷贝（8 / 16 位的合并旧值，不算）
impl<'a> MachineOp<'a> for x86::MovRr {
    fn copy_src(&self) -> Option<ValueId> {
        (self.old.is_none() && self.rd.size == Size::Q).then_some(self.src)
    }
}

/// `movaps` 是拷贝
impl<'a> MachineOp<'a> for x86::MovapsRr {
    fn copy_src(&self) -> Option<ValueId> {
        Some(self.src1)
    }
}

/// `lea rd, [sp + k]`
impl<'a> MachineOp<'a> for x86::Lea {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::Call {
    fn is_call(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for x86::CallR64 {
    fn is_call(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for x86::Ret {
    fn is_ret(&self) -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for x86::JccRel32 {
    fn fall(&self) -> Option<usize> {
        Some(1)
    }

    /// 条件码最低位取反即逻辑非
    fn inverted(&self) -> Option<Self> {
        let mut j = self.clone();
        j.cond ^= 1;
        core::mem::swap(&mut j.dest, &mut j.fall);
        core::mem::swap(&mut j.dest_args, &mut j.fall_args);
        Some(j)
    }
}

impl<'a> MachineOp<'a> for x86::Fallthrough {
    fn fall(&self) -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for x86::MovRm {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovMr {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovMi {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsdRm {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsdMr {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovssRm {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovssMr {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsxRm64 {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsxdRm {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovzxRm64 {
    fn sp_offset(&self, _: &SsaCfg<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

/// 两地址指令：结果与第 0 个 operand 同一个寄存器
macro_rules! two_address {
    ($($t:ident),* $(,)?) => {
        $(
            impl<'a> MachineOp<'a> for x86::$t {
                fn tied(&self) -> Option<usize> {
                    Some(0)
                }
            }
        )*
    };
}

two_address!(AddRr, AddRi, SubRr, SubRi, AndRr, AndRi, OrRr, OrRi, XorRr, XorRi, AdcRr, SbbRr, ImulRr, NegR, NotR);
two_address!(ShlRi, ShrRi, SarRi, ShlRf, ShrRf, SarRf);
two_address!(SetoR, SetnoR, SetbR, SetaeR, SeteR, SetneR, SetbeR, SetaR, SetsR, SetnsR, SetpR, SetnpR, SetlR, SetgeR, SetleR, SetgR);
two_address!(CmovoRr, CmovnoRr, CmovbRr, CmovaeRr, CmoveRr, CmovneRr, CmovbeRr, CmovaRr, CmovsRr, CmovnsRr, CmovpRr, CmovnpRr, CmovlRr, CmovgeRr, CmovleRr, CmovgRr);
two_address!(AddsdRr, SubsdRr, MulsdRr, DivsdRr, AddssRr, SubssRr, MulssRr, DivssRr, XorpsRr, AndpsRr, AndpdRr, MaxsdRr, MinsdRr, MaxssRr, MinssRr);
two_address!(Cvtsi2sdRr, Cvtsi2ssRr, Cvtss2sdRr, Cvtsd2ssRr, SqrtsdRr, SqrtssRr);

impl Isa for X86 {
    fn regs(&self, with_fp: bool) -> RegFile {
        let mut callee = vec![3, 12, 13, 14, 15];
        if with_fp {
            callee.push(RBP);
        }
        RegFile {
            classes: vec![
                ClassRegs { class: RegClass::Int, caller: vec![0, 1, 2, 6, 7, 8, 9, 10, 11], callee, sink: None, ty: Gpr::q(0).into() },
                ClassRegs { class: RegClass::Float, caller: (0..16).collect(), callee: Vec::new(), sink: None, ty: Vreg::new(VecWidth::X, 0).to_type() },
            ],
            sp: RSP,
            fp: RBP,
            lr: None,
        }
    }

    fn roles(&self) -> &Roles {
        &self.roles
    }

    fn reg_of(&self, t: &Type<'_>) -> Option<(RegClass, Option<u8>)> {
        reg_of(t)
    }

    /// 保留位宽（`Gpr`）、宽度与元素类型（`Vreg`）
    fn assign(&self, t: &Type<'_>, n: u8) -> Type<'static> {
        if let Ok(g) = Gpr::try_from(t) {
            return Gpr { num: Some(n), ..g }.into();
        }
        if let Ok(v) = Vreg::from_type(t) {
            return Vreg { num: Some(n), ..v }.to_type();
        }
        t.clone().into_static()
    }

    fn mv(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, src: ValueId, dst: u8) -> ValueId {
        match reg_of(cx.ssa.value(src).ty()) {
            Some((RegClass::Float, _)) => cx.val(c, &x86::MovapsRr { src1: src, dst: Vreg::new(VecWidth::X, dst), ..Default::default() }),
            _ => cx.val(c, &x86::MovRr { src, rd: Gpr::q(dst), ..Default::default() }),
        }
    }

    fn load(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, ty: &Type<'_>, base: ValueId, off: i64, rd: u8) -> ValueId {
        match reg_of(ty) {
            Some((RegClass::Float, _)) => cx.val(c, &x86::MovsdRm { base: Some(base), index: None, addr: disp(off), dst: Vreg::new(VecWidth::X, rd), ..Default::default() }),
            _ => cx.val(c, &x86::MovRm { base: Some(base), addr: disp(off), rd: Gpr::q(rd), ..Default::default() }),
        }
    }

    fn store(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, v: ValueId, base: ValueId, off: i64) {
        match reg_of(cx.ssa.value(v).ty()) {
            Some((RegClass::Float, _)) => cx.put(c, &x86::MovsdMr { src1: v, base: Some(base), index: None, addr: disp(off), ..Default::default() }),
            _ => cx.put(c, &x86::MovMr { base: Some(base), addr: disp(off), src: v, size: Size::Q, ..Default::default() }),
        };
    }

    /// `lea rd, [base + v]`（位移 32 位；不改条件标志）
    fn add_const(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, base: ValueId, v: i64, rd: u8) -> ValueId {
        cx.val(c, &x86::Lea { base: Some(base), index: None, addr: disp(v), rd: Gpr::q(rd), ..Default::default() })
    }

    fn jump(&self, cx: &mut Cx<'_, '_>, c: &mut Cursor, dest: BlockId, fall: bool) {
        if fall {
            cx.put(c, &x86::Fallthrough { dest, dest_args: Vec::new(), ..Default::default() });
        } else {
            cx.put(c, &x86::JmpRel32 { dest, dest_args: Vec::new(), ..Default::default() });
        }
    }

    /// `call` 压的返回地址
    fn entry_pushed(&self) -> i64 {
        8
    }
}
