//! x86 机器 op 的角色与登记

use mlircontext::{StaticSingleAssignment, ValueId};
use mlirformat::dialects::x86::{self, Addr, Disp, Size};

use super::MachineOp;
use crate::behaviors::Behaviors;

pub(super) fn register(b: &mut Behaviors) {
    b.op::<x86::MovRr>().role(); b.op::<x86::MovapsRr>().role(); b.op::<x86::LeaRm>().role(); b.op::<x86::MovRi>().role();
    b.op::<x86::Call>().role(); b.op::<x86::CallR64>().role(); b.op::<x86::Ret>().role(); b.op::<x86::JccRel32>().role(); b.op::<x86::Fallthrough>().role(); b.op::<x86::Invoke>().role();
    b.op::<x86::MovRm>().role(); b.op::<x86::MovMr>().role(); b.op::<x86::MovMi>().role(); b.op::<x86::MovsdRm>().role(); b.op::<x86::MovsdMr>().role(); b.op::<x86::MovssRm>().role(); b.op::<x86::MovssMr>().role();
    b.op::<x86::MovupsRm>().role(); b.op::<x86::MovupsMr>().role(); b.op::<x86::MovdquRm>().role(); b.op::<x86::MovdquMr>().role();
    b.op::<x86::MovsxRm>().role(); b.op::<x86::MovsxdRm>().role(); b.op::<x86::MovzxRm>().role();
    register_two_address(b);
}

/// 内存操作数是 `[sp + 常量]`（没有变址）时的常量
fn sp_disp(base: Option<ValueId>, index: Option<ValueId>, addr: &Addr, sp: ValueId) -> Option<i64> {
    match (&addr.disp, base, index) {
        (Disp::Imm(d), Some(b), None) if b == sp && !addr.rip => Some(*d),
        _ => None,
    }
}

/// `mov r64, r64` 是拷贝（8 / 16 位的合并旧值，不算）
impl<'a> MachineOp<'a> for x86::MovRr {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.old.is_none() && op.rd.size == Size::Q).then_some(op.src));
}

/// `movaps` 是拷贝
/// 装立即数（`mov r, imm` / `movabs`）：可在用处重做（同 aarch64 的 movz / movn）。写 8 / 16 位、要并入旧值的不算。
/// 原来 x86 没有可重做的常量：bitcount 里 `mov rsi, 0` 溢出到栈再逐个读出，movabs 掩码跨调用占被调用者保存寄存器
impl<'a> MachineOp<'a> for x86::MovRi {
    const REMAT: Option<fn(&Self) -> bool> = Some(|op| op.old.is_none());
}

impl<'a> MachineOp<'a> for x86::MovapsRr {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.src1));
}

/// `lea rd, [sp + k]`
impl<'a> MachineOp<'a> for x86::LeaRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

/// 调用并终结本块：正常返回落空到第 0 个后继
impl<'a> MachineOp<'a> for x86::Invoke {
    fn is_call() -> bool {
        true
    }

    fn fall() -> Option<usize> {
        Some(0)
    }

    /// 间接调用的 `rsp` 操作数同 `call_r64`：压返回地址的隐式读，不占出参区
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        (self.rsp == Some(sp)).then_some(-8)
    }
}

impl<'a> MachineOp<'a> for x86::Call {
    fn is_call() -> bool {
        true
    }
}

/// 间接调用：`rsp` 操作数是"压返回地址"的隐式读，不占出参区（偏移 -8：出参区大小按 `偏移 + 8` 算）
impl<'a> MachineOp<'a> for x86::CallR64 {
    fn is_call() -> bool {
        true
    }

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        (self.rsp == sp).then_some(-8)
    }
}

impl<'a> MachineOp<'a> for x86::Ret {
    fn is_ret() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for x86::JccRel32 {
    fn fall() -> Option<usize> {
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
    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for x86::MovRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovMr {
    const STORED_VALUE: Option<fn(&Self) -> Option<ValueId>> = Some(|op| Some(op.src));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovMi {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsdRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsdMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovssRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovssMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovupsRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovupsMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovdquRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovdquMr {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsxRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovsxdRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

impl<'a> MachineOp<'a> for x86::MovzxRm {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        sp_disp(self.base, self.index, &self.addr, sp)
    }
}

/// 两地址指令：结果与第 0 个 operand 同一个寄存器。同时生成 `register_two_address` 登记它们（清单只写一处）
macro_rules! two_address {
    ($($t:ident),* $(,)?) => {
        $(
            impl<'a> MachineOp<'a> for x86::$t {
                fn tied() -> Option<usize> {
                    Some(0)
                }
            }
        )*

        fn register_two_address(b: &mut Behaviors) {
            $(b.op::<x86::$t>().role();)*
        }
    };
}

two_address!(
    AddRr, AddRi, SubRr, SubRi, AndRr, AndRi, OrRr, OrRi,
    XorRr, XorRi, AdcRr, SbbRr, ImulRr, NegR, NotR, ShlRi,
    ShrRi, SarRi, ShlRf, ShrRf, SarRf, SetoR, SetnoR, SetbR,
    SetaeR, SeteR, SetneR, SetbeR, SetaR, SetsR, SetnsR, SetpR,
    SetnpR, SetlR, SetgeR, SetleR, SetgR, CmovoRr, CmovnoRr, CmovbRr,
    CmovaeRr, CmoveRr, CmovneRr, CmovbeRr, CmovaRr, CmovsRr, CmovnsRr, CmovpRr,
    CmovnpRr, CmovlRr, CmovgeRr, CmovleRr, CmovgRr, AddsdRr, SubsdRr, MulsdRr,
    DivsdRr, AddssRr, SubssRr, MulssRr, DivssRr, XorpsRr, AndpsRr, AndnpsRr,
    OrpsRr, AndpdRr, MaxsdRr, MinsdRr, MaxssRr, MinssRr, Cvtsi2sdRr, Cvtsi2ssRr,
    Cvtss2sdRr, Cvtsd2ssRr, SqrtsdRr, SqrtssRr, BsrRr, BsfRr, BswapR, XaddMr,
    XchgMr, RolRi, RorRi, RolRf, RorRf,
    // 128 位向量（`llvm_to_x86/vec.rs`）
    PaddbRr, PaddwRr, PadddRr, PaddqRr, PsubbRr, PsubwRr, PsubdRr, PsubqRr,
    PandRr, PandnRr, PorRr, PxorRr, PmullwRr, PmuludqRr, PunpckldqRr, PunpcklqdqRr,
    PunpcklbwRr, PsllwRi, PslldRi, PsllqRi, PsrlwRi, PsrldRi, PsrlqRi, PsrawRi,
    PsradRi, PcmpeqbRr, PcmpeqwRr, PcmpeqdRr, PcmpgtbRr, PcmpgtwRr, PcmpgtdRr, CmppsRri,
    CmppdRri, AddpsRr, AddpdRr, SubpsRr, SubpdRr, MulpsRr, MulpdRr, DivpsRr,
    DivpdRr, PinsrwRgi,
    // 目标特性内建（`llvm_to_x86/intr.rs` 的 X86Intrinsic）
    PshufbRr, PmulhuwRr, PmaddubswRr, PclmulqdqRri, Sha256msg1Rr, Sha256msg2Rr, Sha256rnds2Rrf,
    // 短向量 shufflevector / 截断（c9209f653）
    PunpcklwdRr, PackssdwRr, PacksswbRr, PackuswbRr,
    // insertelement 64 位道的第 0 道（078349320）
    MovsdRr,
);
