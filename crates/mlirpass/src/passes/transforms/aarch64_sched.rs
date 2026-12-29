//! `Aarch64Sched`（`aarch64-sched`）：aarch64 方言的指令调度，跑在选指令之后、寄存器分配之前（算法见 `sched.rs`）。
//!
//! 调度表照 LLVM 里 rustc 缺省 CPU `generic` 的调度模型：Cortex-A510（`AArch64SchedA510.td`）加 `FeatureFixedLoadLatency4`
//! （读内存一律 4 拍）。顺序执行、每拍至多 3 条；整数运算 1 拍，带移位的寄存器形式（移位量非 0）、扩展寄存器形式、
//! 变量移位与位域提取 2 拍；32 位乘 3、64 位乘与 `umulh` 5；32 位除 8、64 位 16；浮点运算与转换 4、比较 / 条件选择 /
//! 搬运 3、除法 22；NEON 整数运算 3、乘 / 重排 / 浮点 4、向量除法 13 / 22、开方 12 / 22。跳转、调用、返回、`dmb`、`brk` 是屏障。

use functable::MultiThreadExecutor;
use mlirformat::dialects::aarch64;
use mlircontext::{StaticSingleAssignment, Context};
use mlircontext::{OpId, Ty, TypeData};
use unoalloc::RegClass;

use super::sched::{self, Kind, Model, Sched, SchedOp, Target};
use crate::{Pass, PassCx, PassError};

/// aarch64 的指令调度
pub struct Aarch64Sched {
    model: Model,
}

impl Default for Aarch64Sched {
    fn default() -> Self {
        Self::new()
    }
}

impl Aarch64Sched {
    pub fn new() -> Self {
        Self { model: model() }
    }
}

impl Pass for Aarch64Sched {
    fn name(&self) -> &str {
        "aarch64-sched"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        sched::run(cx, ssa, op, self).map_err(|e| PassError::new(self.name(), e))
    }
}

impl Target for Aarch64Sched {
    fn model(&self) -> &Model {
        &self.model
    }

    fn reg_of(&self, ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
        super::aarch64_regalloc::reg_of(ctx, t)
    }

    fn copy_roles(&self) -> crate::behaviors::Roles {
        super::aarch64_regalloc::roles()
    }
}

const fn pure(latency: u32) -> Sched {
    Sched { kind: Kind::Pure, latency }
}

/// 移位寄存器形式：移位量为 0 即普通寄存器形式（`WriteI`），否则 `WriteISReg`
const fn shifted(amount: u8) -> Sched {
    pure(if amount == 0 { 1 } else { 2 })
}

impl SchedOp<'_> for aarch64::AddShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::SubShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::SubsShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::AddsShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::BicShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::OrnShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::EonShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::AndShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::OrrShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

impl SchedOp<'_> for aarch64::EorShift {
    fn sched(&self) -> Sched {
        shifted(self.amount)
    }
}

/// 乘加：32 位 3 拍（`WriteIM32`），64 位 5 拍（`WriteIM64`）
impl SchedOp<'_> for aarch64::Madd {
    fn sched(&self) -> Sched {
        pure(if self.rd.wide { 5 } else { 3 })
    }
}

impl SchedOp<'_> for aarch64::Msub {
    fn sched(&self) -> Sched {
        pure(if self.rd.wide { 5 } else { 3 })
    }
}

/// 除法：32 位 8 拍（`WriteID32`），64 位 16 拍（`WriteID64`）
impl SchedOp<'_> for aarch64::Sdiv {
    fn sched(&self) -> Sched {
        pure(if self.rd.wide { 16 } else { 8 })
    }
}

impl SchedOp<'_> for aarch64::Udiv {
    fn sched(&self) -> Sched {
        pure(if self.rd.wide { 16 } else { 8 })
    }
}

/// 向量除法：单精度 13 拍、双精度 22 拍（`CortexA510WriteFDivSP` / `DP`）
impl SchedOp<'_> for aarch64::FdivV {
    fn sched(&self) -> Sched {
        pure(if self.rd.sz { 22 } else { 13 })
    }
}

/// 向量开方：单精度 12 拍、双精度 22 拍（`CortexA510WriteFSqrtSP` / `DP`）
impl SchedOp<'_> for aarch64::FsqrtV {
    fn sched(&self) -> Sched {
        pure(if self.rd.sz { 22 } else { 12 })
    }
}

/// Cortex-A510 + 读内存 4 拍的调度表；可分配的整数寄存器约 28 个、浮点 32 个
fn model() -> Model {
    let mut m = Model::new(3, [22, 26]);
    // 整数
    m.pure::<aarch64::AddImm>(1).pure::<aarch64::AddTprel>(1).pure::<aarch64::SubImm>(1).pure::<aarch64::AddsImm>(1).pure::<aarch64::SubsImm>(1).pure::<aarch64::AndsImm>(1);
    m.pure::<aarch64::CcmpImm>(1).pure::<aarch64::CcmpReg>(1).pure::<aarch64::CcmnImm>(1);
    m.pure::<aarch64::AndImm>(1).pure::<aarch64::OrrImm>(1).pure::<aarch64::EorImm>(1);
    m.pure::<aarch64::Movz>(1).pure::<aarch64::Movn>(1).pure::<aarch64::Movk>(1).pure::<aarch64::Adrp>(1);
    m.pure::<aarch64::Clz>(1).pure::<aarch64::Rbit>(1).pure::<aarch64::Rev>(1).pure::<aarch64::Csel>(1).pure::<aarch64::Csinc>(1).pure::<aarch64::Csinv>(1);
    m.pure::<aarch64::AddExt>(2).pure::<aarch64::Lslv>(2).pure::<aarch64::Lsrv>(2).pure::<aarch64::Asrv>(2).pure::<aarch64::Rorv>(2).pure::<aarch64::Extr>(1);
    m.pure::<aarch64::Sbfm>(2).pure::<aarch64::Ubfm>(2);
    // 带进位加减（i128 的高半，选指令 `add_carry`）：1 拍（A510 的 ADCXr / SBCXr）
    m.pure::<aarch64::Adc>(1).pure::<aarch64::Sbc>(1);
    m.typed::<aarch64::AddShift>().typed::<aarch64::SubShift>().typed::<aarch64::SubsShift>().typed::<aarch64::AddsShift>();
    m.typed::<aarch64::AndShift>().typed::<aarch64::OrrShift>().typed::<aarch64::EorShift>();
    m.typed::<aarch64::BicShift>().typed::<aarch64::OrnShift>().typed::<aarch64::EonShift>();
    m.typed::<aarch64::Madd>().typed::<aarch64::Msub>().typed::<aarch64::Sdiv>().typed::<aarch64::Udiv>();
    m.pure::<aarch64::Umulh>(5);
    // 32 × 32 → 64 位乘加（`umull` 即 `umaddl` 加零寄存器）：同 32 位乘加 3 拍（A510 的 `[SU]MADDLrrr`）
    m.pure::<aarch64::Umaddl>(3).pure::<aarch64::Smaddl>(3).pure::<aarch64::Umsubl>(3).pure::<aarch64::Smsubl>(3).pure::<aarch64::Smulh>(5);
    m.pure::<aarch64::SubExt>(2).pure::<aarch64::SubsExt>(2);
    // CRC32：2 拍（`CortexA510MCWrite<2, 0, CortexA510UnitMAC>`）
    m.pure::<aarch64::Crc32b>(2).pure::<aarch64::Crc32h>(2).pure::<aarch64::Crc32w>(2).pure::<aarch64::Crc32x>(2);
    // PMULL（.1q ← .1d）：4 拍（`CortexA510MCWrite<4, 0, CortexA510UnitVMC>`，PMULLv1i64）
    m.pure::<aarch64::Pmull>(4);
    m.pure::<aarch64::Crc32cb>(2).pure::<aarch64::Crc32ch>(2).pure::<aarch64::Crc32cw>(2).pure::<aarch64::Crc32cx>(2);
    // 访存
    // `ldp`（分配前合成，见 aarch64-ext-elim 的 pair_loads）：两个结果都按取数的延迟算
    m.load::<aarch64::LdpW>(4).load::<aarch64::LdpX>(4);
    m.load::<aarch64::Ldr>(4).load::<aarch64::Ldrb>(4).load::<aarch64::Ldrh>(4).load::<aarch64::Ldrsb>(4).load::<aarch64::Ldrsh>(4).load::<aarch64::Ldrsw>(4);
    m.store::<aarch64::Str>().store::<aarch64::Strb>().store::<aarch64::Strh>();
    // 后变址（分配前合成，见 aarch64-ext-elim 的 post_index）：回写的基址按取数的延迟算，偏保守
    m.load::<aarch64::LdrPost>(4).load::<aarch64::LdrbPost>(4).load::<aarch64::LdrhPost>(4).store::<aarch64::StrPost>();
    // 寄存器偏移 `[xn, xm{, lsl #n}]`（选指令把 `add xn, xm, lsl` 的地址并进访存）
    m.load::<aarch64::LdrReg>(4).load::<aarch64::LdrbReg>(4).load::<aarch64::LdrhReg>(4).load::<aarch64::LdrsbReg>(4).load::<aarch64::LdrshReg>(4).load::<aarch64::LdrswReg>(4);
    m.store::<aarch64::StrReg>().store::<aarch64::StrbReg>().store::<aarch64::StrhReg>();
    // 浮点
    m.pure::<aarch64::Fadd>(4).pure::<aarch64::Fsub>(4).pure::<aarch64::Fmul>(4).pure::<aarch64::Fabs>(4).pure::<aarch64::Fneg>(4);
    m.pure::<aarch64::Fmaxnm>(4).pure::<aarch64::Fminnm>(4).pure::<aarch64::Fmax>(4).pure::<aarch64::Fmin>(4).pure::<aarch64::Frint>(4);
    m.pure::<aarch64::Fdiv>(22).pure::<aarch64::Fsqrt>(22);
    m.pure::<aarch64::Fcvt>(4).pure::<aarch64::Cvtf>(4).pure::<aarch64::FcvtInt>(4);
    m.pure::<aarch64::Fcmp>(3).pure::<aarch64::Fcsel>(3).pure::<aarch64::Fmov>(3).pure::<aarch64::FmovToFp>(3).pure::<aarch64::FmovToGp>(3);
    // NEON（128 位）：整数运算 / 比较 / 逻辑 / 最值 / 移位 3 拍；乘、重排（WriteVq 缺省）4 拍；浮点 4 拍
    m.pure::<aarch64::AddV>(3).pure::<aarch64::SubV>(3).pure::<aarch64::NegV>(3).pure::<aarch64::AndV>(3).pure::<aarch64::BicV>(3);
    m.pure::<aarch64::OrrV>(3).pure::<aarch64::OrnV>(3).pure::<aarch64::EorV>(3).pure::<aarch64::NotV>(3);
    // CNT / ADDV（字节）：A510 同为 3 / 4
    m.pure::<aarch64::CntV>(3).pure::<aarch64::AddvB>(4).pure::<aarch64::UaddlvB>(4).pure::<aarch64::Fjcvtzs>(4);
    // FCVTL / FCVTN：A510 同为 4
    m.pure::<aarch64::FcvtlV2s>(4).pure::<aarch64::FcvtnV2d>(4).pure::<aarch64::Fcvtn2V4s>(4).pure::<aarch64::Bfm>(2);
    // DUP（element / general）：A510 为 3
    m.pure::<aarch64::DupLane16b>(3).pure::<aarch64::DupLane8h>(3).pure::<aarch64::DupLane4s>(3).pure::<aarch64::DupLane2d>(3);
    m.pure::<aarch64::DupGpr16b>(3).pure::<aarch64::DupGpr8b>(3).pure::<aarch64::DupGpr8h>(3).pure::<aarch64::DupGpr4s>(3).pure::<aarch64::DupGpr2d>(3);
    // SHL / USHR / SSHR（立即数）：A510 为 2；SHRN 为 4
    m.pure::<aarch64::ShlV16b>(2).pure::<aarch64::ShlV8h>(2).pure::<aarch64::ShlV4s>(2).pure::<aarch64::ShlV2d>(2);
    m.pure::<aarch64::UshrV16b>(2).pure::<aarch64::UshrV8h>(2).pure::<aarch64::UshrV4s>(2).pure::<aarch64::UshrV2d>(2);
    m.pure::<aarch64::SshrV16b>(2).pure::<aarch64::SshrV8h>(2).pure::<aarch64::SshrV4s>(2).pure::<aarch64::SshrV2d>(2);
    m.pure::<aarch64::ShrnV8b>(4).pure::<aarch64::ShrnV4h>(4).pure::<aarch64::ShrnV2s>(4);
    // INS（general / element）：A510 为 3 / 2
    m.pure::<aarch64::InsGprB>(3).pure::<aarch64::InsLaneB>(2).pure::<aarch64::InsGprH>(3).pure::<aarch64::InsLaneH>(2).pure::<aarch64::InsGprS>(3).pure::<aarch64::InsLaneS>(2).pure::<aarch64::InsGprD>(3).pure::<aarch64::InsLaneD>(2);
    // MLA / MLS（向量）：A510 为 4
    m.pure::<aarch64::MlaV>(4).pure::<aarch64::MlsV>(4);
    // 移位累加（A510：同 mla，4 拍）
    m.pure::<aarch64::UsraV16b>(4).pure::<aarch64::UsraV8h>(4).pure::<aarch64::UsraV4s>(4).pure::<aarch64::UsraV2d>(4).pure::<aarch64::SsraV16b>(4).pure::<aarch64::SsraV8h>(4).pure::<aarch64::SsraV4s>(4).pure::<aarch64::SsraV2d>(4);
    // REV16 / REV32 / REV64（向量）：A510 为 2
    m.pure::<aarch64::Rev16V>(2).pure::<aarch64::Rev32V>(2).pure::<aarch64::Rev64V>(2);
    // MOVI（向量立即数）：A510 ASIMD 搬立即数 3 拍
    m.pure::<aarch64::MoviB>(3).pure::<aarch64::MoviS>(3);
    m.pure::<aarch64::CmeqV>(3).pure::<aarch64::CmgtV>(3).pure::<aarch64::CmgeV>(3).pure::<aarch64::CmhiV>(3).pure::<aarch64::CmhsV>(3);
    m.pure::<aarch64::SmaxV>(3).pure::<aarch64::SminV>(3).pure::<aarch64::UmaxV>(3).pure::<aarch64::UminV>(3).pure::<aarch64::SshlV>(3).pure::<aarch64::UshlV>(3).pure::<aarch64::UmaxpV>(3);
    m.pure::<aarch64::MulV>(4).pure::<aarch64::SqdmulhV>(4).pure::<aarch64::Zip1V>(4).pure::<aarch64::ExtV>(4).pure::<aarch64::Tbl1V>(4).pure::<aarch64::Tbl2V>(4);
    // 元组伪 op：分配后就位、0 字节
    m.pure::<aarch64::VTuple>(0).pure::<aarch64::VTupleGet>(0);
    m.pure::<aarch64::FaddV>(4).pure::<aarch64::FsubV>(4).pure::<aarch64::FmulV>(4).pure::<aarch64::FnegV>(4).pure::<aarch64::FabsV>(4);
    m.pure::<aarch64::FmulElem4s>(4).pure::<aarch64::FmulElem2d>(4);
    // 浮点立即数 `fmov d, #imm`（A510：同 fmov 寄存器间拷贝，2 拍）
    m.pure::<aarch64::FmovImm>(2);
    m.pure::<aarch64::FcmeqV>(4).pure::<aarch64::FcmgeV>(4).pure::<aarch64::FcmgtV>(4).pure::<aarch64::FmaxV>(4).pure::<aarch64::FminV>(4);
    m.pure::<aarch64::ScvtfV>(4).pure::<aarch64::UcvtfV>(4).pure::<aarch64::FcvtzsV>(4).pure::<aarch64::FcvtzuV>(4);
    m.typed::<aarch64::FdivV>().typed::<aarch64::FsqrtV>();
    // 加宽 / 截断（`[su]shll{2}`、`xtn`）3 / 4 拍，`uzp` 4 拍；加宽乘、乘加 4 拍（同 `mul`），加宽加 3 拍
    m.pure::<aarch64::UshllV8b>(3).pure::<aarch64::Ushll2V16b>(3).pure::<aarch64::UshllV4h>(3).pure::<aarch64::Ushll2V8h>(3).pure::<aarch64::UshllV2s>(3).pure::<aarch64::Ushll2V4s>(3).pure::<aarch64::SshllV8b>(3).pure::<aarch64::Sshll2V16b>(3).pure::<aarch64::SshllV4h>(3).pure::<aarch64::Sshll2V8h>(3).pure::<aarch64::SshllV2s>(3).pure::<aarch64::Sshll2V4s>(3);
    m.pure::<aarch64::XtnV8b>(4).pure::<aarch64::XtnV4h>(4).pure::<aarch64::XtnV2s>(4).pure::<aarch64::Uzp1V>(4).pure::<aarch64::Uzp2V>(4);
    m.pure::<aarch64::UmullV8b>(4).pure::<aarch64::Umull2V16b>(4).pure::<aarch64::UmullV4h>(4).pure::<aarch64::Umull2V8h>(4).pure::<aarch64::UmullV2s>(4).pure::<aarch64::Umull2V4s>(4).pure::<aarch64::SmullV8b>(4).pure::<aarch64::Smull2V16b>(4).pure::<aarch64::SmullV4h>(4).pure::<aarch64::Smull2V8h>(4).pure::<aarch64::SmullV2s>(4).pure::<aarch64::Smull2V4s>(4);
    m.pure::<aarch64::UmlalV8b>(4).pure::<aarch64::Umlal2V16b>(4).pure::<aarch64::UmlalV4h>(4).pure::<aarch64::Umlal2V8h>(4).pure::<aarch64::UmlalV2s>(4).pure::<aarch64::Umlal2V4s>(4).pure::<aarch64::SmlalV8b>(4).pure::<aarch64::Smlal2V16b>(4).pure::<aarch64::SmlalV4h>(4).pure::<aarch64::Smlal2V8h>(4).pure::<aarch64::SmlalV2s>(4).pure::<aarch64::Smlal2V4s>(4);
    m.pure::<aarch64::UaddwV8b>(3).pure::<aarch64::Uaddw2V16b>(3).pure::<aarch64::UaddwV4h>(3).pure::<aarch64::Uaddw2V8h>(3).pure::<aarch64::UaddwV2s>(3).pure::<aarch64::Uaddw2V4s>(3).pure::<aarch64::SaddwV8b>(3).pure::<aarch64::Saddw2V16b>(3).pure::<aarch64::SaddwV4h>(3).pure::<aarch64::Saddw2V8h>(3).pure::<aarch64::SaddwV2s>(3).pure::<aarch64::Saddw2V4s>(3);
    // 屏障
    m.barrier::<aarch64::B>(1).barrier::<aarch64::BCond>(1).barrier::<aarch64::Cbz>(1).barrier::<aarch64::Cbnz>(1).barrier::<aarch64::Fallthrough>(1).barrier::<aarch64::BrTable>(1);
    m.barrier::<aarch64::Tbz>(1).barrier::<aarch64::Tbnz>(1);
    m.barrier::<aarch64::Invoke>(1).barrier::<aarch64::LandingPad>(1);
    // 带序的读写：前后的访存都不越过（比架构要求的单向严）
    m.barrier::<aarch64::Ldar>(4).barrier::<aarch64::LdarB>(4).barrier::<aarch64::StlrB>(1).barrier::<aarch64::LdarH>(4).barrier::<aarch64::StlrH>(1).barrier::<aarch64::LdarW>(4).barrier::<aarch64::StlrW>(1).barrier::<aarch64::Stlr>(1);
    m.barrier::<aarch64::Bl>(1).barrier::<aarch64::Blr>(1).barrier::<aarch64::Ret>(1).barrier::<aarch64::TailB>(1).barrier::<aarch64::TailBr>(1).barrier::<aarch64::Dmb>(1).barrier::<aarch64::Brk>(1).barrier::<aarch64::Mrs>(1).barrier::<aarch64::Svc>(1).barrier::<aarch64::AsmBlob>(1);
    m
}
