//! `X86Sched`（`x86-sched`）：x86 方言的指令调度，跑在选指令之后、寄存器分配之前（算法见 `sched.rs`：自底向上表调度、
//! 超压先减压、CopyConstrain）。
//!
//! 调度表照 LLVM 对 x86-64 缺省 CPU（generic，SandyBridge 一档的调度模型 `X86SchedSandyBridge.td`）：每拍至多 4 条；
//! 整数运算 1 拍，cmov 与按 cl 移位 2，乘 3、除 40，读内存 5；SSE 整数 1、乘 5，浮点加减比较 3、乘 5、除 14 / 22、开方 14 / 21、转换 4。
//! 调用、跳转、返回、原子读改写、fence、内联汇编、落地块是屏障。标志位（eflags）不参与分配，按唯一资源排序。
//! 选指令会产出的 op 逐个登记；没登记的报错（同 aarch64 / riscv）。

use functable::MultiThreadExecutor;
use mlirformat::dialects::x86;
use mlircontext::{StaticSingleAssignment, Context};
use mlircontext::{OpId, Ty, TypeData};
use unoalloc::RegClass;

use super::sched::{self, Model, Target};
use crate::{Pass, PassCx, PassError};

/// x86 的指令调度
pub struct X86Sched {
    model: Model,
}

impl Default for X86Sched {
    fn default() -> Self {
        Self::new()
    }
}

impl X86Sched {
    pub fn new() -> Self {
        Self { model: model() }
    }
}

impl Pass for X86Sched {
    fn name(&self) -> &str {
        "x86-sched"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        sched::run(cx, ssa, op, self).map_err(|e| PassError::new(self.name(), e))
    }
}

impl Target for X86Sched {
    fn model(&self) -> &Model {
        &self.model
    }

    fn reg_of(&self, ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
        super::x86_regalloc::reg_of(ctx, t)
    }

    fn copy_roles(&self) -> crate::behaviors::Roles {
        super::x86_regalloc::roles()
    }
}

/// 可分配的通用寄存器 14 个（rsp、rbp 外）、xmm 16 个：压力阈值留两三个余量
fn model() -> Model {
    let mut m = Model::new(4, [11, 13]);
    // 乱序核：延迟只登记着（规矩：没登记的报错），挑选不按延迟（cur41 按顺序核那样排，xxh3 / struct_aos / bounds 溢出翻倍）
    m.out_of_order();
    // 整数运算 1 拍（ALU、搬运、lea、setcc、扩展、取反、按立即数移位与循环移位、bswap）
    m.pure::<x86::AddRr>(1).pure::<x86::AndRi>(1).pure::<x86::AndRr>(1).pure::<x86::OrRi>(1).pure::<x86::OrRr>(1).pure::<x86::XorRi>(1);
    m.pure::<x86::XorRr>(1).pure::<x86::SubRr>(1).pure::<x86::CmpRi>(1).pure::<x86::CmpRr>(1).pure::<x86::TestRr>(1).pure::<x86::TestRi>(1).pure::<x86::NegR>(1);
    m.pure::<x86::NotR>(1).pure::<x86::MovRi>(1).pure::<x86::MovRr>(1).pure::<x86::LeaRm>(1).pure::<x86::LeaTpoff>(1).pure::<x86::MovsxRr>(1);
    m.pure::<x86::MovsxdRr>(1).pure::<x86::MovzxRr>(1).pure::<x86::Cdq>(1).pure::<x86::Cqo>(1).pure::<x86::ShlRi>(1).pure::<x86::ShrRi>(1);
    m.pure::<x86::SarRi>(1).pure::<x86::RolRi>(1).pure::<x86::RorRi>(1).pure::<x86::BswapR>(1).pure::<x86::SetaR>(1).pure::<x86::SetaeR>(1);
    m.pure::<x86::SetbR>(1).pure::<x86::SetbeR>(1).pure::<x86::SeteR>(1).pure::<x86::SetgR>(1).pure::<x86::SetgeR>(1).pure::<x86::SetlR>(1);
    m.pure::<x86::SetleR>(1).pure::<x86::SetneR>(1).pure::<x86::SetnoR>(1).pure::<x86::SetnpR>(1).pure::<x86::SetnsR>(1).pure::<x86::SetoR>(1);
    m.pure::<x86::SetpR>(1).pure::<x86::SetsR>(1);
    // 带溢出标志的加减常量（其余加减常量用 lea）
    m.pure::<x86::AddRi>(1).pure::<x86::SubRi>(1);
    // cmov 2 拍（SandyBridge 是两个 uop）、按 cl 移位 / 循环移位 2 拍
    m.pure::<x86::CmovaRr>(2).pure::<x86::CmovaeRr>(2).pure::<x86::CmovbRr>(2).pure::<x86::CmovbeRr>(2).pure::<x86::CmoveRr>(2).pure::<x86::CmovgRr>(2);
    m.pure::<x86::CmovgeRr>(2).pure::<x86::CmovlRr>(2).pure::<x86::CmovleRr>(2).pure::<x86::CmovneRr>(2).pure::<x86::CmovnoRr>(2).pure::<x86::CmovnpRr>(2);
    m.pure::<x86::CmovnsRr>(2).pure::<x86::CmovoRr>(2).pure::<x86::CmovpRr>(2).pure::<x86::CmovsRr>(2).pure::<x86::ShlRf>(2).pure::<x86::ShrRf>(2);
    m.pure::<x86::SarRf>(2).pure::<x86::RolRf>(2).pure::<x86::RorRf>(2);
    // 乘 3 拍，bsf / bsr 3 拍
    m.pure::<x86::ImulRr>(3).pure::<x86::ImulRri>(3).pure::<x86::ImulR32>(3).pure::<x86::ImulR64>(3).pure::<x86::MulR32>(3).pure::<x86::MulR64>(3);
    m.pure::<x86::BsfRr>(3).pure::<x86::BsrRr>(3);
    // 除（32 / 64 位按 64 位算）
    m.pure::<x86::DivR>(40).pure::<x86::IdivR>(40);
    // 读内存 5 拍
    m.load::<x86::MovRm>(5).load::<x86::MovsxRm>(5).load::<x86::MovsxdRm>(5).load::<x86::MovzxRm>(5).load::<x86::MovsdRm>(5).load::<x86::MovssRm>(5);
    m.load::<x86::MovdquRm>(5);
    // 写内存
    m.store::<x86::MovMr>().store::<x86::MovsdMr>().store::<x86::MovssMr>().store::<x86::MovdquMr>();
    // 通用寄存器 ↔ xmm 搬运 2 拍、xmm 间拷贝 1 拍
    m.pure::<x86::MovdGr>(2).pure::<x86::MovdRg>(2).pure::<x86::MovqGr>(2).pure::<x86::MovqRg>(2).pure::<x86::PextrwGri>(2).pure::<x86::PinsrwRgi>(2);
    m.pure::<x86::PmovmskbGr>(2).pure::<x86::MovmskpdRr>(2).pure::<x86::MovmskpsRr>(2);
    // SSE 整数运算 / 逻辑 / 比较 / 移位 / 重排 1 拍
    m.pure::<x86::MovapsRr>(1).pure::<x86::PaddbRr>(1).pure::<x86::PadddRr>(1).pure::<x86::PaddqRr>(1).pure::<x86::PaddwRr>(1).pure::<x86::PsubbRr>(1);
    m.pure::<x86::PsubdRr>(1).pure::<x86::PsubqRr>(1).pure::<x86::PsubwRr>(1).pure::<x86::PandRr>(1).pure::<x86::PandnRr>(1).pure::<x86::PorRr>(1);
    m.pure::<x86::PxorRr>(1).pure::<x86::AndpsRr>(1).pure::<x86::AndnpsRr>(1).pure::<x86::OrpsRr>(1).pure::<x86::XorpsRr>(1).pure::<x86::PcmpeqbRr>(1);
    m.pure::<x86::PcmpeqdRr>(1).pure::<x86::PcmpeqwRr>(1).pure::<x86::PcmpgtbRr>(1).pure::<x86::PcmpgtdRr>(1).pure::<x86::PcmpgtwRr>(1).pure::<x86::PslldRi>(1);
    m.pure::<x86::PsllqRi>(1).pure::<x86::PsllwRi>(1).pure::<x86::PsradRi>(1).pure::<x86::PsrawRi>(1).pure::<x86::PsrldRi>(1).pure::<x86::PsrlqRi>(1);
    m.pure::<x86::PsrlwRi>(1).pure::<x86::PshufbRr>(1).pure::<x86::PshufdRri>(1).pure::<x86::PshuflwRri>(1).pure::<x86::PunpcklbwRr>(1).pure::<x86::PunpckldqRr>(1);
    m.pure::<x86::PunpcklqdqRr>(1).pure::<x86::MovsdRr>(1).pure::<x86::PunpcklwdRr>(1).pure::<x86::PackssdwRr>(1).pure::<x86::PacksswbRr>(1).pure::<x86::PackuswbRr>(1);
    // SSE 整数乘 5 拍
    m.pure::<x86::PmulhuwRr>(5).pure::<x86::PmullwRr>(5).pure::<x86::PmuludqRr>(5).pure::<x86::PmaddubswRr>(5);
    // 浮点加减、比较 3 拍
    m.pure::<x86::AddpdRr>(3).pure::<x86::AddpsRr>(3).pure::<x86::AddsdRr>(3).pure::<x86::AddssRr>(3).pure::<x86::SubpdRr>(3).pure::<x86::SubpsRr>(3);
    m.pure::<x86::SubsdRr>(3).pure::<x86::SubssRr>(3).pure::<x86::CmppdRri>(3).pure::<x86::CmppsRri>(3).pure::<x86::UcomisdRr>(3).pure::<x86::UcomissRr>(3);
    // 浮点乘 5 拍
    m.pure::<x86::MulpdRr>(5).pure::<x86::MulpsRr>(5).pure::<x86::MulsdRr>(5).pure::<x86::MulssRr>(5);
    // 浮点除：单精度 14、双精度 22
    m.pure::<x86::DivpsRr>(14).pure::<x86::DivssRr>(14);
    m.pure::<x86::DivpdRr>(22).pure::<x86::DivsdRr>(22);
    // 开方：单精度 14、双精度 21
    m.pure::<x86::SqrtssRr>(14).pure::<x86::SqrtsdRr>(21);
    // 浮点 / 整数转换 4 拍
    m.pure::<x86::Cvtdq2pdRr>(4).pure::<x86::Cvtdq2psRr>(4).pure::<x86::Cvtsd2ssRr>(4).pure::<x86::Cvtsi2sdRr>(4).pure::<x86::Cvtsi2ssRr>(4).pure::<x86::Cvtss2sdRr>(4);
    m.pure::<x86::Cvttpd2dqRr>(4).pure::<x86::Cvttps2dqRr>(4).pure::<x86::Cvttsd2siRr>(4).pure::<x86::Cvttss2siRr>(4);
    // pclmulqdq 7 拍（Haswell 起）、SHA 扩展 3 / 6 拍
    m.pure::<x86::PclmulqdqRri>(7);
    m.pure::<x86::Sha256msg1Rr>(3).pure::<x86::Sha256msg2Rr>(3);
    m.pure::<x86::Sha256rnds2Rrf>(6);
    // 屏障：调用、跳转、返回、陷入、原子读改写、fence、内联汇编、落地块
    m.barrier::<x86::Call>(0).barrier::<x86::CallR64>(0).barrier::<x86::Invoke>(0).barrier::<x86::Ret>(0).barrier::<x86::JccRel32>(0).barrier::<x86::JmpRel32>(0);
    m.barrier::<x86::Fallthrough>(0).barrier::<x86::Ud2>(0).barrier::<x86::Mfence>(0).barrier::<x86::XaddMr>(0).barrier::<x86::XchgMr>(0).barrier::<x86::CmpxchgMr>(0);
    m.barrier::<x86::AsmBlob>(0).barrier::<x86::LandingPad>(0);
    m
}
