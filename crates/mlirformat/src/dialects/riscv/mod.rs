//! riscv 方言（RV64 / RV32，SPEC 6.7 / 6.9）：一个 op 一个文件，一种语义一个 op。
//!
//! - 寄存器放在值的类型上（[`Gpr`]：`!riscv.x` / `!riscv.x<5>`）；读的位宽由 op 决定（`add` 满 XLEN，`addw` 低 32 位）。
//! - 汇编按 GNU / LLVM 写法与别名（`li`、`mv`、`neg`、`beqz`、`ret` …），寄存器打印 ABI 名；立即数不带 `#`。
//! - 只是参数不同的合成一个 op：条件跳转 `bcond`（属性 `cond`）。块跳转 `j` 与调用 `jal`、间接跳转 `jr` 与调用 `jalr`
//!   语义不同（终结 op 与否），分开。
//! - 立即数字段"数或符号"：`%lo(..)` / `%pcrel_lo(..)`（[`Lo12`]）、`%hi(..)` / `%pcrel_hi(..)`（[`Hi20`]）；`jal` / `call` 的目标是 [`PcRel`]。
//! - fixup 名字按 mlirtarget 预定（[`RiscvFixups`]）。
//! - A 扩展：定序位 `aq` / `rl` 是属性；F / D 扩展：浮点寄存器 [`Fpr`]（`!riscv.f<n>`），舍入模式是属性 `rm`，
//!   单 / 双精度分开成 op（同 `add` / `addw`）。
//! - `%pcrel_lo(.Lpcrel_hiN)` 同 LLVM：引用挂在配对 `auipc` 前的指令标签（不开块）；IR 里是 `auipc` 的结果值，
//!   fixup 目标是那条 op（[`Target::Op`](crate::Target::Op)，整段编码后换成偏移）。
//! - 扩展是否启用就看它的 op 有没有注册，没有开关：[`Riscv::default`] 是 RV64G / RV32G（I、M、A、F、D、Zicsr），
//!   其余扩展各有注册函数（[`Riscv::register_c`]、`register_zba` …）。C 扩展的压缩指令是独立的 op（`c_addi` …），
//!   注册了基础 op 才编成 16 位。
//! - XLEN 是类型参数（[`Xlen`]：`Riscv` 即 `Riscv<Rv64>`，另有 `Riscv<Rv32>`），没有运行时开关：RV32 不注册 RV64 独有的 op
//!   （`*w`、`ld` / `sd`、`.d` 原子、`fcvt.l*` …）；编码或范围不同的是单独的 op（`slli_rv32` 等移位量 5 位、`rev8_rv32`、
//!   `zext_h_rv32`），RV32 独有的压缩指令（`c_jal`、`c_flw` …）也由同名的 `register_c` 按 XLEN 注册。
//! - Zicsr：控制状态寄存器编号是 [`Csr`]，汇编写名字（`mstatus`、`frm`）；别名 `csrr`、`frrm`、`fsrmi` … 同 llvm-mc。
//! - 浮点舍入模式寄存器 [`Frm`]（`!riscv.frm`）同 LLVM 作隐式 operand：`rm = dyn` 的浮点 op 隐式读它
//!   （IR ` implicit(%frm)`，汇编不写），写 `frm` / `fcsr` 的 Zicsr op 多一个隐式写的 `!riscv.frm` 结果；`fflags` 不建模。
//! - 尚未做：多条指令的 `li` / `la`。

mod add;
mod add_uw;
mod addi;
mod addiw;
mod addw;
mod amo;
mod amoadd_d;
mod amoadd_w;
mod amoand_d;
mod amoand_w;
mod amomax_d;
mod amomax_w;
mod amomaxu_d;
mod amomaxu_w;
mod amomin_d;
mod amomin_w;
mod amominu_d;
mod amominu_w;
mod amoor_d;
mod amoor_w;
mod amoswap_d;
mod amoswap_w;
mod amoxor_d;
mod amoxor_w;
mod and;
mod andi;
mod andn;
mod auipc;
mod bclr;
mod bclri;
mod bclri_rv32;
mod bcond;
mod bext;
mod bexti;
mod bexti_rv32;
mod binv;
mod binvi;
mod binvi_rv32;
mod bset;
mod bseti;
mod bseti_rv32;
mod c_add;
mod c_addi16sp;
mod c_addi4spn;
mod c_addi;
mod c_addiw;
mod c_addw;
mod c_and;
mod c_andi;
mod c_bcond;
mod c_ebreak;
mod c_fld;
mod c_fldsp;
mod c_flw;
mod c_flwsp;
mod c_fsd;
mod c_fsdsp;
mod c_fsw;
mod c_fswsp;
mod c_j;
mod c_jal;
mod c_jalr;
mod c_jr;
mod c_ld;
mod c_ldsp;
mod c_li;
mod c_lui;
mod c_lw;
mod c_lwsp;
mod c_mv;
mod c_nop;
mod c_or;
mod c_sd;
mod c_sdsp;
mod c_slli;
mod c_slli_rv32;
mod c_srai;
mod c_srai_rv32;
mod c_srli;
mod c_srli_rv32;
mod c_sub;
mod c_subw;
mod c_sw;
mod c_swsp;
mod c_xor;
mod call;
mod cform;
mod clz;
mod clzw;
mod common;
mod psabi;
mod cpop;
mod cpopw;
mod csr;
mod csrrc;
mod csrrc_rv32;
mod csrrci;
mod csrrci_rv32;
mod csrrs;
mod csrrs_rv32;
mod csrrsi;
mod csrrsi_rv32;
mod csrrw;
mod csrrw_rv32;
mod csrrwi;
mod csrrwi_rv32;
mod ctz;
mod ctzw;
mod czero_eqz;
mod czero_nez;
mod div;
mod divu;
mod divuw;
mod divw;
mod ebreak;
mod ecall;
mod fadd_d;
mod fadd_h;
mod fadd_q;
mod fadd_s;
mod fallthrough;
mod cfi;
mod invoke;
mod landing_pad;
mod fclass_d;
mod fclass_h;
mod fclass_q;
mod fclass_s;
mod fcvt_d_h;
mod fcvt_d_l;
mod fcvt_d_lu;
mod fcvt_d_q;
mod fcvt_d_s;
mod fcvt_d_w;
mod fcvt_d_wu;
mod fcvt_h_d;
mod fcvt_h_l;
mod fcvt_h_lu;
mod fcvt_h_s;
mod fcvt_h_w;
mod fcvt_h_wu;
mod fcvt_l_d;
mod fcvt_l_h;
mod fcvt_l_q;
mod fcvt_l_s;
mod fcvt_lu_d;
mod fcvt_lu_h;
mod fcvt_lu_q;
mod fcvt_lu_s;
mod fcvt_q_d;
mod fcvt_q_l;
mod fcvt_q_lu;
mod fcvt_q_s;
mod fcvt_q_w;
mod fcvt_q_wu;
mod fcvt_s_d;
mod fcvt_s_h;
mod fcvt_s_l;
mod fcvt_s_lu;
mod fcvt_s_q;
mod fcvt_s_w;
mod fcvt_s_wu;
mod fcvt_w_d;
mod fcvt_w_h;
mod fcvt_w_q;
mod fcvt_w_s;
mod fcvt_wu_d;
mod fcvt_wu_h;
mod fcvt_wu_q;
mod fcvt_wu_s;
mod fcvtmod_w_d;
mod fdiv_d;
mod fdiv_h;
mod fdiv_q;
mod fdiv_s;
mod fence;
mod fence_i;
mod feq_d;
mod feq_h;
mod feq_q;
mod feq_s;
mod fixups;
mod fld;
mod fle_d;
mod fle_h;
mod fle_q;
mod fle_s;
mod fleq_d;
mod fleq_h;
mod fleq_q;
mod fleq_s;
mod flh;
mod fli_d;
mod fli_h;
mod fli_q;
mod fli_s;
mod flq;
mod flt_d;
mod flt_h;
mod flt_q;
mod flt_s;
mod fltq_d;
mod fltq_h;
mod fltq_q;
mod fltq_s;
mod flw;
mod fmadd_d;
mod fmadd_h;
mod fmadd_q;
mod fmadd_s;
mod fmax_d;
mod fmax_h;
mod fmax_q;
mod fmax_s;
mod fmaxm_d;
mod fmaxm_h;
mod fmaxm_q;
mod fmaxm_s;
mod fmin_d;
mod fmin_h;
mod fmin_q;
mod fmin_s;
mod fminm_d;
mod fminm_h;
mod fminm_q;
mod fminm_s;
mod fmsub_d;
mod fmsub_h;
mod fmsub_q;
mod fmsub_s;
mod fmul_d;
mod fmul_h;
mod fmul_q;
mod fmul_s;
mod fmv_d_x;
mod fmv_h_x;
mod fmv_w_x;
mod fmv_x_d;
mod fmv_x_h;
mod fmv_x_w;
mod fmvh_x_d;
mod fmvh_x_q;
mod fmvp_d_x;
mod fmvp_q_x;
mod fnmadd_d;
mod fnmadd_h;
mod fnmadd_q;
mod fnmadd_s;
mod fnmsub_d;
mod fnmsub_h;
mod fnmsub_q;
mod fnmsub_s;
mod fpimm;
mod fround_d;
mod fround_h;
mod fround_q;
mod fround_s;
mod froundnx_d;
mod froundnx_h;
mod froundnx_q;
mod froundnx_s;
mod frtype;
mod fsd;
mod fsgnj_d;
mod fsgnj_h;
mod fsgnj_q;
mod fsgnj_s;
mod fsgnjn_d;
mod fsgnjn_h;
mod fsgnjn_q;
mod fsgnjn_s;
mod fsgnjx_d;
mod fsgnjx_h;
mod fsgnjx_q;
mod fsgnjx_s;
mod fsh;
mod fsq;
mod fsqrt_d;
mod fsqrt_h;
mod fsqrt_q;
mod fsqrt_s;
mod fsub_d;
mod fsub_h;
mod fsub_q;
mod fsub_s;
mod fsw;
mod itype;
mod j;
mod jal;
mod jalr;
mod jr;
mod jump;
mod lb;
mod lbu;
mod ld;
mod ldst;
mod lh;
mod lhu;
mod link;
mod lr_d;
mod lr_w;
mod lui;
mod lw;
mod lwu;
mod max;
mod maxu;
mod min;
mod minu;
mod mul;
mod mulh;
mod mulhsu;
mod mulhu;
mod mulw;
mod or;
mod orc_b;
mod ori;
mod orn;
mod reg;
mod rev8;
mod rev8_rv32;
mod rm;
mod rem;
mod remu;
mod remuw;
mod remw;
mod rol;
mod rolw;
mod ror;
mod rori;
mod rori_rv32;
mod roriw;
mod rorw;
mod rtype;
mod rvc;
mod sb;
mod sc_d;
mod sc_w;
mod sd;
mod sext_b;
mod sext_h;
mod sh1add;
mod sh1add_uw;
mod sh2add;
mod sh2add_uw;
mod sh3add;
mod sh3add_uw;
mod sh;
mod shift;
mod sll;
mod slli;
mod slli_rv32;
mod slli_uw;
mod slliw;
mod sllw;
mod slt;
mod slti;
mod sltiu;
mod sltu;
mod sra;
mod srai;
mod srai_rv32;
mod sraiw;
mod sraw;
mod srl;
mod srli;
mod srli_rv32;
mod srliw;
mod srlw;
mod sub;
mod subw;
mod sw;
mod symbol;
mod system;
mod tail;
mod upper;
mod xnor;
mod xor;
mod xori;

#[cfg(test)]
mod test_dialect;
#[cfg(test)]
mod test_util;
mod zext_h;
mod zext_h_rv32;
mod zicsr;

use core::marker::PhantomData;

use crate::{Dialect, OpTable};

pub use add::Add;
pub use add_uw::AddUw;
pub use addi::Addi;
pub use addiw::Addiw;
pub use addw::Addw;
pub use amoadd_d::AmoaddD;
pub use amoadd_w::AmoaddW;
pub use amoand_d::AmoandD;
pub use amoand_w::AmoandW;
pub use amomax_d::AmomaxD;
pub use amomax_w::AmomaxW;
pub use amomaxu_d::AmomaxuD;
pub use amomaxu_w::AmomaxuW;
pub use amomin_d::AmominD;
pub use amomin_w::AmominW;
pub use amominu_d::AmominuD;
pub use amominu_w::AmominuW;
pub use amoor_d::AmoorD;
pub use amoor_w::AmoorW;
pub use amoswap_d::AmoswapD;
pub use amoswap_w::AmoswapW;
pub use amoxor_d::AmoxorD;
pub use amoxor_w::AmoxorW;
pub use and::And;
pub use andi::Andi;
pub use andn::Andn;
pub use auipc::Auipc;
pub use bclr::Bclr;
pub use bclri::Bclri;
pub use bclri_rv32::BclriRv32;
pub use bcond::Bcond;
pub use bext::Bext;
pub use bexti::Bexti;
pub use bexti_rv32::BextiRv32;
pub use binv::Binv;
pub use binvi::Binvi;
pub use binvi_rv32::BinviRv32;
pub use bset::Bset;
pub use bseti::Bseti;
pub use bseti_rv32::BsetiRv32;
pub use c_add::CAdd;
pub use c_addi16sp::CAddi16sp;
pub use c_addi4spn::CAddi4spn;
pub use c_addi::CAddi;
pub use c_addiw::CAddiw;
pub use c_addw::CAddw;
pub use c_and::CAnd;
pub use c_andi::CAndi;
pub use c_bcond::CBcond;
pub use c_ebreak::CEbreak;
pub use c_fld::CFld;
pub use c_fldsp::CFldsp;
pub use c_flw::CFlw;
pub use c_flwsp::CFlwsp;
pub use c_fsd::CFsd;
pub use c_fsdsp::CFsdsp;
pub use c_fsw::CFsw;
pub use c_fswsp::CFswsp;
pub use c_j::CJ;
pub use c_jal::CJal;
pub use c_jalr::CJalr;
pub use c_jr::CJr;
pub use c_ld::CLd;
pub use c_ldsp::CLdsp;
pub use c_li::CLi;
pub use c_lui::CLui;
pub use c_lw::CLw;
pub use c_lwsp::CLwsp;
pub use c_mv::CMv;
pub use c_nop::CNop;
pub use c_or::COr;
pub use c_sd::CSd;
pub use c_sdsp::CSdsp;
pub use c_slli::CSlli;
pub use c_slli_rv32::CSlliRv32;
pub use c_srai::CSrai;
pub use c_srai_rv32::CSraiRv32;
pub use c_srli::CSrli;
pub use c_srli_rv32::CSrliRv32;
pub use c_sub::CSub;
pub use c_subw::CSubw;
pub use c_sw::CSw;
pub use c_swsp::CSwsp;
pub use c_xor::CXor;
pub use call::Call;
pub use clz::Clz;
pub use clzw::Clzw;
pub use cpop::Cpop;
pub use cpopw::Cpopw;
pub use csr::Csr;
pub use csrrc::Csrrc;
pub use csrrc_rv32::CsrrcRv32;
pub use csrrci::Csrrci;
pub use csrrci_rv32::CsrrciRv32;
pub use csrrs::Csrrs;
pub use csrrs_rv32::CsrrsRv32;
pub use csrrsi::Csrrsi;
pub use csrrsi_rv32::CsrrsiRv32;
pub use csrrw::Csrrw;
pub use csrrw_rv32::CsrrwRv32;
pub use csrrwi::Csrrwi;
pub use csrrwi_rv32::CsrrwiRv32;
pub use ctz::Ctz;
pub use ctzw::Ctzw;
pub use czero_eqz::CzeroEqz;
pub use czero_nez::CzeroNez;
pub use div::Div;
pub use divu::Divu;
pub use divuw::Divuw;
pub use divw::Divw;
pub use ebreak::Ebreak;
pub use ecall::Ecall;
pub use fadd_d::FaddD;
pub use fadd_h::FaddH;
pub use fadd_q::FaddQ;
pub use fadd_s::FaddS;
pub use fallthrough::Fallthrough;
pub use cfi::Cfi;
pub use invoke::Invoke;
pub use landing_pad::LandingPad;
pub use fclass_d::FclassD;
pub use fclass_h::FclassH;
pub use fclass_q::FclassQ;
pub use fclass_s::FclassS;
pub use fcvt_d_h::FcvtDH;
pub use fcvt_d_l::FcvtDL;
pub use fcvt_d_lu::FcvtDLu;
pub use fcvt_d_q::FcvtDQ;
pub use fcvt_d_s::FcvtDS;
pub use fcvt_d_w::FcvtDW;
pub use fcvt_d_wu::FcvtDWu;
pub use fcvt_h_d::FcvtHD;
pub use fcvt_h_l::FcvtHL;
pub use fcvt_h_lu::FcvtHLu;
pub use fcvt_h_s::FcvtHS;
pub use fcvt_h_w::FcvtHW;
pub use fcvt_h_wu::FcvtHWu;
pub use fcvt_l_d::FcvtLD;
pub use fcvt_l_h::FcvtLH;
pub use fcvt_l_q::FcvtLQ;
pub use fcvt_l_s::FcvtLS;
pub use fcvt_lu_d::FcvtLuD;
pub use fcvt_lu_h::FcvtLuH;
pub use fcvt_lu_q::FcvtLuQ;
pub use fcvt_lu_s::FcvtLuS;
pub use fcvt_q_d::FcvtQD;
pub use fcvt_q_l::FcvtQL;
pub use fcvt_q_lu::FcvtQLu;
pub use fcvt_q_s::FcvtQS;
pub use fcvt_q_w::FcvtQW;
pub use fcvt_q_wu::FcvtQWu;
pub use fcvt_s_d::FcvtSD;
pub use fcvt_s_h::FcvtSH;
pub use fcvt_s_l::FcvtSL;
pub use fcvt_s_lu::FcvtSLu;
pub use fcvt_s_q::FcvtSQ;
pub use fcvt_s_w::FcvtSW;
pub use fcvt_s_wu::FcvtSWu;
pub use fcvt_w_d::FcvtWD;
pub use fcvt_w_h::FcvtWH;
pub use fcvt_w_q::FcvtWQ;
pub use fcvt_w_s::FcvtWS;
pub use fcvt_wu_d::FcvtWuD;
pub use fcvt_wu_h::FcvtWuH;
pub use fcvt_wu_q::FcvtWuQ;
pub use fcvt_wu_s::FcvtWuS;
pub use fcvtmod_w_d::FcvtmodWD;
pub use fdiv_d::FdivD;
pub use fdiv_h::FdivH;
pub use fdiv_q::FdivQ;
pub use fdiv_s::FdivS;
pub use fence::Fence;
pub use fence_i::FenceI;
pub use feq_d::FeqD;
pub use feq_h::FeqH;
pub use feq_q::FeqQ;
pub use feq_s::FeqS;
pub use fixups::RiscvFixups;
pub use fld::Fld;
pub use fle_d::FleD;
pub use fle_h::FleH;
pub use fle_q::FleQ;
pub use fle_s::FleS;
pub use fleq_d::FleqD;
pub use fleq_h::FleqH;
pub use fleq_q::FleqQ;
pub use fleq_s::FleqS;
pub use flh::Flh;
pub use fli_d::FliD;
pub use fli_h::FliH;
pub use fli_q::FliQ;
pub use fli_s::FliS;
pub use flq::Flq;
pub use flt_d::FltD;
pub use flt_h::FltH;
pub use flt_q::FltQ;
pub use flt_s::FltS;
pub use fltq_d::FltqD;
pub use fltq_h::FltqH;
pub use fltq_q::FltqQ;
pub use fltq_s::FltqS;
pub use flw::Flw;
pub use fmadd_d::FmaddD;
pub use fmadd_h::FmaddH;
pub use fmadd_q::FmaddQ;
pub use fmadd_s::FmaddS;
pub use fmax_d::FmaxD;
pub use fmax_h::FmaxH;
pub use fmax_q::FmaxQ;
pub use fmax_s::FmaxS;
pub use fmaxm_d::FmaxmD;
pub use fmaxm_h::FmaxmH;
pub use fmaxm_q::FmaxmQ;
pub use fmaxm_s::FmaxmS;
pub use fmin_d::FminD;
pub use fmin_h::FminH;
pub use fmin_q::FminQ;
pub use fmin_s::FminS;
pub use fminm_d::FminmD;
pub use fminm_h::FminmH;
pub use fminm_q::FminmQ;
pub use fminm_s::FminmS;
pub use fmsub_d::FmsubD;
pub use fmsub_h::FmsubH;
pub use fmsub_q::FmsubQ;
pub use fmsub_s::FmsubS;
pub use fmul_d::FmulD;
pub use fmul_h::FmulH;
pub use fmul_q::FmulQ;
pub use fmul_s::FmulS;
pub use fmv_d_x::FmvDX;
pub use fmv_h_x::FmvHX;
pub use fmv_w_x::FmvWX;
pub use fmv_x_d::FmvXD;
pub use fmv_x_h::FmvXH;
pub use fmv_x_w::FmvXW;
pub use fmvh_x_d::FmvhXD;
pub use fmvh_x_q::FmvhXQ;
pub use fmvp_d_x::FmvpDX;
pub use fmvp_q_x::FmvpQX;
pub use fnmadd_d::FnmaddD;
pub use fnmadd_h::FnmaddH;
pub use fnmadd_q::FnmaddQ;
pub use fnmadd_s::FnmaddS;
pub use fnmsub_d::FnmsubD;
pub use fnmsub_h::FnmsubH;
pub use fnmsub_q::FnmsubQ;
pub use fnmsub_s::FnmsubS;
pub use fpimm::FliImm;
pub use fround_d::FroundD;
pub use fround_h::FroundH;
pub use fround_q::FroundQ;
pub use fround_s::FroundS;
pub use froundnx_d::FroundnxD;
pub use froundnx_h::FroundnxH;
pub use froundnx_q::FroundnxQ;
pub use froundnx_s::FroundnxS;
pub use fsd::Fsd;
pub use fsgnj_d::FsgnjD;
pub use fsgnj_h::FsgnjH;
pub use fsgnj_q::FsgnjQ;
pub use fsgnj_s::FsgnjS;
pub use fsgnjn_d::FsgnjnD;
pub use fsgnjn_h::FsgnjnH;
pub use fsgnjn_q::FsgnjnQ;
pub use fsgnjn_s::FsgnjnS;
pub use fsgnjx_d::FsgnjxD;
pub use fsgnjx_h::FsgnjxH;
pub use fsgnjx_q::FsgnjxQ;
pub use fsgnjx_s::FsgnjxS;
pub use fsh::Fsh;
pub use fsq::Fsq;
pub use fsqrt_d::FsqrtD;
pub use fsqrt_h::FsqrtH;
pub use fsqrt_q::FsqrtQ;
pub use fsqrt_s::FsqrtS;
pub use fsub_d::FsubD;
pub use fsub_h::FsubH;
pub use fsub_q::FsubQ;
pub use fsub_s::FsubS;
pub use fsw::Fsw;
pub use j::J;
pub use jal::Jal;
pub use jalr::Jalr;
pub use jr::Jr;
pub use lb::Lb;
pub use lbu::Lbu;
pub use ld::Ld;
pub use lh::Lh;
pub use lhu::Lhu;
pub use lr_d::LrD;
pub use lr_w::LrW;
pub use lui::Lui;
pub use lw::Lw;
pub use lwu::Lwu;
pub use max::Max;
pub use maxu::Maxu;
pub use min::Min;
pub use minu::Minu;
pub use mul::Mul;
pub use mulh::Mulh;
pub use mulhsu::Mulhsu;
pub use mulhu::Mulhu;
pub use mulw::Mulw;
pub use or::Or;
pub use orc_b::OrcB;
pub use ori::Ori;
pub use psabi::{FloatAbi, RiscvPsabi};
pub use reg::{AnyReg, Fpr, Frm, Gpr, Ra};
pub use orn::Orn;
pub use rev8::Rev8;
pub use rev8_rv32::Rev8Rv32;
pub use rm::Rm;
pub use rem::Rem;
pub use remu::Remu;
pub use remuw::Remuw;
pub use remw::Remw;
pub use rol::Rol;
pub use rolw::Rolw;
pub use ror::Ror;
pub use rori::Rori;
pub use rori_rv32::RoriRv32;
pub use roriw::Roriw;
pub use rorw::Rorw;
pub use sb::Sb;
pub use sc_d::ScD;
pub use sc_w::ScW;
pub use sd::Sd;
pub use sext_b::SextB;
pub use sext_h::SextH;
pub use sh1add::Sh1add;
pub use sh1add_uw::Sh1addUw;
pub use sh2add::Sh2add;
pub use sh2add_uw::Sh2addUw;
pub use sh3add::Sh3add;
pub use sh3add_uw::Sh3addUw;
pub use sh::Sh;
pub use sll::Sll;
pub use slli::Slli;
pub use slli_rv32::SlliRv32;
pub use slli_uw::SlliUw;
pub use slliw::Slliw;
pub use sllw::Sllw;
pub use slt::Slt;
pub use slti::Slti;
pub use sltiu::Sltiu;
pub use sltu::Sltu;
pub use sra::Sra;
pub use srai::Srai;
pub use srai_rv32::SraiRv32;
pub use sraiw::Sraiw;
pub use sraw::Sraw;
pub use srl::Srl;
pub use srli::Srli;
pub use srli_rv32::SrliRv32;
pub use srliw::Srliw;
pub use srlw::Srlw;
pub use sub::Sub;
pub use subw::Subw;
pub use sw::Sw;
pub use symbol::{Hi20, Lo12, PcRel, Symbol};
pub use tail::Tail;
pub use xnor::Xnor;
pub use xor::Xor;
pub use xori::Xori;
pub use zext_h::ZextH;
pub use zext_h_rv32::ZextHRv32;

/// riscv 方言的 XLEN（[`Riscv`] 的类型参数）：[`Rv32`]、[`Rv64`]。
///
/// 两种 XLEN 的 op 集合不同，XLEN 独有的那部分在这里注册；共有的由 [`Riscv`] 注册。
pub trait Xlen: mlircontext::BitWide + core::fmt::Debug + Sized {
    /// 只有这个 XLEN 有的基础 op（RV64 的 `*w`、`ld` / `sd`，RV32 的 `*_rv32` …）
    fn base(d: &mut Riscv<Self>);
    /// C 扩展（压缩指令）
    fn c(d: &mut Riscv<Self>);
    /// Zba 扩展（地址计算）
    fn zba(d: &mut Riscv<Self>);
    /// Zbb 扩展（基本位操作）
    fn zbb(d: &mut Riscv<Self>);
    /// Zbs 扩展（单个位操作）
    fn zbs(d: &mut Riscv<Self>);
    /// Zfh 扩展（半精度浮点）
    fn zfh(d: &mut Riscv<Self>);
    /// Q 扩展（四精度浮点）
    fn q(d: &mut Riscv<Self>);
    /// Zfa 扩展里四精度的 op（`fli.q` …；须有 Q）
    fn zfa_q(d: &mut Riscv<Self>);
    /// Zfa 扩展里这个 XLEN 独有的 op（RV32 的 `fmvh.x.d`、`fmvp.d.x`）
    fn zfa(d: &mut Riscv<Self>);
}

/// RV32（RV32G 及其扩展）
#[derive(Debug)]
pub struct Rv32;

/// RV64（RV64G 及其扩展）
#[derive(Debug)]
pub struct Rv64;

/// riscv 方言：注册了本方言全部 op 的注册表。
///
/// 类型参数是 XLEN：`Riscv`（缺省 [`Rv64`]）与 `Riscv<Rv32>`。RV32 不注册 RV64 独有的 op（`*w`、`ld` / `sd`、
/// `.d` 原子、`fcvt.l*` …），编码或范围不同的是单独的 op（移位量 5 位的 `slli_rv32` …）。
#[derive(Debug)]
pub struct Riscv<X: Xlen = Rv64> {
    ops: OpTable,
    xlen: PhantomData<X>,
}

impl<X: Xlen> Riscv<X> {
    /// RV32 与 RV64 共有的 op
    fn register_base(&mut self) {
        // 分成几个 #[inline(never)] 的小函数：一百多个 op 的 register_op / asm / mc 全内联进一个函数时单个函数 64 KB（Rv32 / Rv64
        // 各一份），拖慢 mliruno 自身的 release 编译（同 x86::simd::register）
        self.register_base_0();
        self.register_base_1();
        self.register_base_2();
        self.register_base_3();
    }

    #[inline(never)]
    fn register_base_0(&mut self) {
        self.register_op::<Add>();
        self.register_asm::<Add>();
        self.register_mc::<Add>();
        self.register_op::<Sub>();
        self.register_asm::<Sub>();
        self.register_mc::<Sub>();
        self.register_op::<Sll>();
        self.register_asm::<Sll>();
        self.register_mc::<Sll>();
        self.register_op::<Slt>();
        self.register_asm::<Slt>();
        self.register_mc::<Slt>();
        self.register_op::<Sltu>();
        self.register_asm::<Sltu>();
        self.register_mc::<Sltu>();
        self.register_op::<Xor>();
        self.register_asm::<Xor>();
        self.register_mc::<Xor>();
        self.register_op::<Srl>();
        self.register_asm::<Srl>();
        self.register_mc::<Srl>();
        self.register_op::<Sra>();
        self.register_asm::<Sra>();
        self.register_mc::<Sra>();
        self.register_op::<Or>();
        self.register_asm::<Or>();
        self.register_mc::<Or>();
        self.register_op::<And>();
        self.register_asm::<And>();
        self.register_mc::<And>();
        self.register_op::<Mul>();
        self.register_asm::<Mul>();
        self.register_mc::<Mul>();
        self.register_op::<Mulh>();
        self.register_asm::<Mulh>();
        self.register_mc::<Mulh>();
        self.register_op::<Mulhsu>();
        self.register_asm::<Mulhsu>();
        self.register_mc::<Mulhsu>();
        self.register_op::<Mulhu>();
        self.register_asm::<Mulhu>();
        self.register_mc::<Mulhu>();
        self.register_op::<Div>();
        self.register_asm::<Div>();
        self.register_mc::<Div>();
        self.register_op::<Divu>();
        self.register_asm::<Divu>();
        self.register_mc::<Divu>();
        self.register_op::<Rem>();
        self.register_asm::<Rem>();
        self.register_mc::<Rem>();
        self.register_op::<Remu>();
        self.register_asm::<Remu>();
        self.register_mc::<Remu>();
        self.register_op::<Addi>();
        self.register_asm::<Addi>();
        self.register_mc::<Addi>();
        self.register_op::<Slti>();
        self.register_asm::<Slti>();
        self.register_mc::<Slti>();
        self.register_op::<Sltiu>();
        self.register_asm::<Sltiu>();
        self.register_mc::<Sltiu>();
        self.register_op::<Xori>();
        self.register_asm::<Xori>();
        self.register_mc::<Xori>();
        self.register_op::<Ori>();
        self.register_asm::<Ori>();
        self.register_mc::<Ori>();
        self.register_op::<Andi>();
        self.register_asm::<Andi>();
        self.register_mc::<Andi>();
        self.register_op::<Lb>();
        self.register_asm::<Lb>();
        self.register_mc::<Lb>();
        self.register_op::<Lh>();
        self.register_asm::<Lh>();
        self.register_mc::<Lh>();
        self.register_op::<Lw>();
        self.register_asm::<Lw>();
        self.register_mc::<Lw>();
        self.register_op::<Lbu>();
        self.register_asm::<Lbu>();
        self.register_mc::<Lbu>();
        self.register_op::<Lhu>();
        self.register_asm::<Lhu>();
        self.register_mc::<Lhu>();
        self.register_op::<Sb>();
        self.register_asm::<Sb>();
        self.register_mc::<Sb>();
        self.register_op::<Sh>();
        self.register_asm::<Sh>();
        self.register_mc::<Sh>();
        self.register_op::<Sw>();
        self.register_asm::<Sw>();
        self.register_mc::<Sw>();
    }

    #[inline(never)]
    fn register_base_1(&mut self) {
        self.register_op::<Lui>();
        self.register_asm::<Lui>();
        self.register_mc::<Lui>();
        self.register_op::<Auipc>();
        self.register_asm::<Auipc>();
        self.register_mc::<Auipc>();
        self.register_op::<Fallthrough>();
        self.register_op::<Cfi>();
        self.register_asm::<Cfi>();
        self.register_mc::<Cfi>();
        self.register_op::<Invoke>();
        self.register_asm::<Invoke>();
        self.register_mc::<Invoke>();
        self.register_op::<LandingPad>();
        self.register_asm::<LandingPad>();
        self.register_mc::<LandingPad>();
        self.register_asm::<Fallthrough>();
        self.register_mc::<Fallthrough>();
        self.register_op::<J>();
        self.register_asm::<J>();
        self.register_mc::<J>();
        self.register_op::<Bcond>();
        self.register_asm::<Bcond>();
        self.register_mc::<Bcond>();
        self.register_op::<Jal>();
        self.register_asm::<Jal>();
        self.register_mc::<Jal>();
        self.register_op::<Jalr>();
        self.register_asm::<Jalr>();
        self.register_mc::<Jalr>();
        self.register_op::<Jr>();
        self.register_asm::<Jr>();
        self.register_mc::<Jr>();
        self.register_op::<Call>();
        self.register_asm::<Call>();
        self.register_mc::<Call>();
        self.register_op::<Tail>();
        self.register_asm::<Tail>();
        self.register_mc::<Tail>();
        self.register_op::<Ecall>();
        self.register_asm::<Ecall>();
        self.register_mc::<Ecall>();
        self.register_op::<Ebreak>();
        self.register_asm::<Ebreak>();
        self.register_mc::<Ebreak>();
        self.register_op::<Fence>();
        self.register_asm::<Fence>();
        self.register_mc::<Fence>();
        self.register_op::<FenceI>();
        self.register_asm::<FenceI>();
        self.register_mc::<FenceI>();
        self.register_op::<LrW>();
        self.register_asm::<LrW>();
        self.register_mc::<LrW>();
        self.register_op::<ScW>();
        self.register_asm::<ScW>();
        self.register_mc::<ScW>();
        self.register_op::<AmoswapW>();
        self.register_asm::<AmoswapW>();
        self.register_mc::<AmoswapW>();
        self.register_op::<AmoaddW>();
        self.register_asm::<AmoaddW>();
        self.register_mc::<AmoaddW>();
        self.register_op::<AmoxorW>();
        self.register_asm::<AmoxorW>();
        self.register_mc::<AmoxorW>();
        self.register_op::<AmoandW>();
        self.register_asm::<AmoandW>();
        self.register_mc::<AmoandW>();
        self.register_op::<AmoorW>();
        self.register_asm::<AmoorW>();
        self.register_mc::<AmoorW>();
        self.register_op::<AmominW>();
        self.register_asm::<AmominW>();
        self.register_mc::<AmominW>();
        self.register_op::<AmomaxW>();
        self.register_asm::<AmomaxW>();
        self.register_mc::<AmomaxW>();
        self.register_op::<AmominuW>();
        self.register_asm::<AmominuW>();
        self.register_mc::<AmominuW>();
        self.register_op::<AmomaxuW>();
        self.register_asm::<AmomaxuW>();
        self.register_mc::<AmomaxuW>();
        self.register_op::<Flw>();
        self.register_asm::<Flw>();
        self.register_mc::<Flw>();
        self.register_op::<Fld>();
        self.register_asm::<Fld>();
        self.register_mc::<Fld>();
        self.register_op::<Fsw>();
        self.register_asm::<Fsw>();
        self.register_mc::<Fsw>();
        self.register_op::<Fsd>();
        self.register_asm::<Fsd>();
        self.register_mc::<Fsd>();
    }

    #[inline(never)]
    fn register_base_2(&mut self) {
        self.register_op::<FaddS>();
        self.register_asm::<FaddS>();
        self.register_mc::<FaddS>();
        self.register_op::<FsubS>();
        self.register_asm::<FsubS>();
        self.register_mc::<FsubS>();
        self.register_op::<FmulS>();
        self.register_asm::<FmulS>();
        self.register_mc::<FmulS>();
        self.register_op::<FdivS>();
        self.register_asm::<FdivS>();
        self.register_mc::<FdivS>();
        self.register_op::<FsqrtS>();
        self.register_asm::<FsqrtS>();
        self.register_mc::<FsqrtS>();
        self.register_op::<FsgnjS>();
        self.register_asm::<FsgnjS>();
        self.register_mc::<FsgnjS>();
        self.register_op::<FsgnjnS>();
        self.register_asm::<FsgnjnS>();
        self.register_mc::<FsgnjnS>();
        self.register_op::<FsgnjxS>();
        self.register_asm::<FsgnjxS>();
        self.register_mc::<FsgnjxS>();
        self.register_op::<FminS>();
        self.register_asm::<FminS>();
        self.register_mc::<FminS>();
        self.register_op::<FmaxS>();
        self.register_asm::<FmaxS>();
        self.register_mc::<FmaxS>();
        self.register_op::<FeqS>();
        self.register_asm::<FeqS>();
        self.register_mc::<FeqS>();
        self.register_op::<FltS>();
        self.register_asm::<FltS>();
        self.register_mc::<FltS>();
        self.register_op::<FleS>();
        self.register_asm::<FleS>();
        self.register_mc::<FleS>();
        self.register_op::<FclassS>();
        self.register_asm::<FclassS>();
        self.register_mc::<FclassS>();
        self.register_op::<FmvXW>();
        self.register_asm::<FmvXW>();
        self.register_mc::<FmvXW>();
        self.register_op::<FmvWX>();
        self.register_asm::<FmvWX>();
        self.register_mc::<FmvWX>();
        self.register_op::<FcvtWS>();
        self.register_asm::<FcvtWS>();
        self.register_mc::<FcvtWS>();
        self.register_op::<FcvtSW>();
        self.register_asm::<FcvtSW>();
        self.register_mc::<FcvtSW>();
        self.register_op::<FcvtWuS>();
        self.register_asm::<FcvtWuS>();
        self.register_mc::<FcvtWuS>();
        self.register_op::<FcvtSWu>();
        self.register_asm::<FcvtSWu>();
        self.register_mc::<FcvtSWu>();
        self.register_op::<FmaddS>();
        self.register_asm::<FmaddS>();
        self.register_mc::<FmaddS>();
        self.register_op::<FmsubS>();
        self.register_asm::<FmsubS>();
        self.register_mc::<FmsubS>();
        self.register_op::<FnmsubS>();
        self.register_asm::<FnmsubS>();
        self.register_mc::<FnmsubS>();
        self.register_op::<FnmaddS>();
        self.register_asm::<FnmaddS>();
        self.register_mc::<FnmaddS>();
        self.register_op::<FaddD>();
        self.register_asm::<FaddD>();
        self.register_mc::<FaddD>();
        self.register_op::<FsubD>();
        self.register_asm::<FsubD>();
        self.register_mc::<FsubD>();
        self.register_op::<FmulD>();
        self.register_asm::<FmulD>();
        self.register_mc::<FmulD>();
        self.register_op::<FdivD>();
        self.register_asm::<FdivD>();
        self.register_mc::<FdivD>();
        self.register_op::<FsqrtD>();
        self.register_asm::<FsqrtD>();
        self.register_mc::<FsqrtD>();
        self.register_op::<FsgnjD>();
        self.register_asm::<FsgnjD>();
        self.register_mc::<FsgnjD>();
        self.register_op::<FsgnjnD>();
        self.register_asm::<FsgnjnD>();
        self.register_mc::<FsgnjnD>();
        self.register_op::<FsgnjxD>();
        self.register_asm::<FsgnjxD>();
        self.register_mc::<FsgnjxD>();
    }

    #[inline(never)]
    fn register_base_3(&mut self) {
        self.register_op::<FminD>();
        self.register_asm::<FminD>();
        self.register_mc::<FminD>();
        self.register_op::<FmaxD>();
        self.register_asm::<FmaxD>();
        self.register_mc::<FmaxD>();
        self.register_op::<FeqD>();
        self.register_asm::<FeqD>();
        self.register_mc::<FeqD>();
        self.register_op::<FltD>();
        self.register_asm::<FltD>();
        self.register_mc::<FltD>();
        self.register_op::<FleD>();
        self.register_asm::<FleD>();
        self.register_mc::<FleD>();
        self.register_op::<FclassD>();
        self.register_asm::<FclassD>();
        self.register_mc::<FclassD>();
        self.register_op::<FcvtWD>();
        self.register_asm::<FcvtWD>();
        self.register_mc::<FcvtWD>();
        self.register_op::<FcvtDW>();
        self.register_asm::<FcvtDW>();
        self.register_mc::<FcvtDW>();
        self.register_op::<FcvtWuD>();
        self.register_asm::<FcvtWuD>();
        self.register_mc::<FcvtWuD>();
        self.register_op::<FcvtDWu>();
        self.register_asm::<FcvtDWu>();
        self.register_mc::<FcvtDWu>();
        self.register_op::<FmaddD>();
        self.register_asm::<FmaddD>();
        self.register_mc::<FmaddD>();
        self.register_op::<FmsubD>();
        self.register_asm::<FmsubD>();
        self.register_mc::<FmsubD>();
        self.register_op::<FnmsubD>();
        self.register_asm::<FnmsubD>();
        self.register_mc::<FnmsubD>();
        self.register_op::<FnmaddD>();
        self.register_asm::<FnmaddD>();
        self.register_mc::<FnmaddD>();
        self.register_op::<FcvtSD>();
        self.register_asm::<FcvtSD>();
        self.register_mc::<FcvtSD>();
        self.register_op::<FcvtDS>();
        self.register_asm::<FcvtDS>();
        self.register_mc::<FcvtDS>();
    }

    /// 注册 C 扩展（压缩指令） 的 op（XLEN 独有的部分见 [`Xlen::c`]）
    /// 去掉 A 扩展（原子：`lr` / `sc` / `amo*`）：没有原子的核（如 KS1 CCU 的标量核，RV32IMF）
    pub fn without_a(&mut self) -> &mut Self {
        self.ops.retain(|n| !(n.starts_with("amo") || n.starts_with("lr_") || n.starts_with("sc_")));
        self
    }

    /// 去掉 D 扩展（双精度：`fld` / `fsd` 与名字带 `_d` 的 op，压缩的 `c_fld*` / `c_fsd*` 一并）：只有 F 的核
    pub fn without_d(&mut self) -> &mut Self {
        self.ops.retain(|n| !(matches!(n, "fld" | "fsd" | "c_fld" | "c_fsd" | "c_fldsp" | "c_fsdsp") || n.ends_with("_d") || n.contains("_d_")));
        self
    }

    pub fn register_c(&mut self) -> &mut Self {
        X::c(self);
        self
    }

    /// 注册 Zba 扩展（地址计算） 的 op（XLEN 独有的部分见 [`Xlen::zba`]）
    pub fn register_zba(&mut self) -> &mut Self {
        X::zba(self);
        self
    }

    /// 注册 Zbb 扩展（基本位操作） 的 op（XLEN 独有的部分见 [`Xlen::zbb`]）
    pub fn register_zbb(&mut self) -> &mut Self {
        X::zbb(self);
        self
    }

    /// 注册 Zbs 扩展（单个位操作） 的 op（XLEN 独有的部分见 [`Xlen::zbs`]）
    pub fn register_zbs(&mut self) -> &mut Self {
        X::zbs(self);
        self
    }

    /// 注册 Zfh 扩展（半精度浮点） 的 op（XLEN 独有的部分见 [`Xlen::zfh`]）
    pub fn register_zfh(&mut self) -> &mut Self {
        X::zfh(self);
        self
    }

    /// 注册 Q 扩展（四精度浮点） 的 op（XLEN 独有的部分见 [`Xlen::q`]）
    pub fn register_q(&mut self) -> &mut Self {
        X::q(self);
        self
    }

    /// 注册 Zfa 扩展里四精度的 op（`fli.q` …；须有 Q） 的 op（XLEN 独有的部分见 [`Xlen::zfa_q`]）
    pub fn register_zfa_q(&mut self) -> &mut Self {
        X::zfa_q(self);
        self
    }

    /// 注册 Zfa 扩展（更多浮点指令：`fli`、`fminm`、`fround`、`fleq` …；单 / 双精度与 `fcvtmod.w.d`）的 op
    pub fn register_zfa(&mut self) -> &mut Self {
        self.register_op::<FminmS>();
        self.register_asm::<FminmS>();
        self.register_mc::<FminmS>();
        self.register_op::<FmaxmS>();
        self.register_asm::<FmaxmS>();
        self.register_mc::<FmaxmS>();
        self.register_op::<FroundS>();
        self.register_asm::<FroundS>();
        self.register_mc::<FroundS>();
        self.register_op::<FroundnxS>();
        self.register_asm::<FroundnxS>();
        self.register_mc::<FroundnxS>();
        self.register_op::<FleqS>();
        self.register_asm::<FleqS>();
        self.register_mc::<FleqS>();
        self.register_op::<FltqS>();
        self.register_asm::<FltqS>();
        self.register_mc::<FltqS>();
        self.register_op::<FliS>();
        self.register_asm::<FliS>();
        self.register_mc::<FliS>();
        self.register_op::<FminmD>();
        self.register_asm::<FminmD>();
        self.register_mc::<FminmD>();
        self.register_op::<FmaxmD>();
        self.register_asm::<FmaxmD>();
        self.register_mc::<FmaxmD>();
        self.register_op::<FroundD>();
        self.register_asm::<FroundD>();
        self.register_mc::<FroundD>();
        self.register_op::<FroundnxD>();
        self.register_asm::<FroundnxD>();
        self.register_mc::<FroundnxD>();
        self.register_op::<FleqD>();
        self.register_asm::<FleqD>();
        self.register_mc::<FleqD>();
        self.register_op::<FltqD>();
        self.register_asm::<FltqD>();
        self.register_mc::<FltqD>();
        self.register_op::<FliD>();
        self.register_asm::<FliD>();
        self.register_mc::<FliD>();
        self.register_op::<FcvtmodWD>();
        self.register_asm::<FcvtmodWD>();
        self.register_mc::<FcvtmodWD>();
        X::zfa(self);
        self
    }

    /// 注册 Zfa 扩展里半精度的 op（`fli.h` …；同 LLVM，须同时有 Zfh）
    pub fn register_zfa_h(&mut self) -> &mut Self {
        self.register_op::<FminmH>();
        self.register_asm::<FminmH>();
        self.register_mc::<FminmH>();
        self.register_op::<FmaxmH>();
        self.register_asm::<FmaxmH>();
        self.register_mc::<FmaxmH>();
        self.register_op::<FroundH>();
        self.register_asm::<FroundH>();
        self.register_mc::<FroundH>();
        self.register_op::<FroundnxH>();
        self.register_asm::<FroundnxH>();
        self.register_mc::<FroundnxH>();
        self.register_op::<FleqH>();
        self.register_asm::<FleqH>();
        self.register_mc::<FleqH>();
        self.register_op::<FltqH>();
        self.register_asm::<FltqH>();
        self.register_mc::<FltqH>();
        self.register_op::<FliH>();
        self.register_asm::<FliH>();
        self.register_mc::<FliH>();
        self
    }

    /// 注册 Zicond 扩展（条件置零）的 op（RV32 / RV64 相同）
    pub fn register_zicond(&mut self) -> &mut Self {
        self.register_op::<CzeroEqz>();
        self.register_asm::<CzeroEqz>();
        self.register_mc::<CzeroEqz>();
        self.register_op::<CzeroNez>();
        self.register_asm::<CzeroNez>();
        self.register_mc::<CzeroNez>();
        self
    }
}

impl<X: Xlen> Dialect for Riscv<X> {
    const NAMESPACE: &str = "riscv";

    fn ops(&self) -> &OpTable {
        &self.ops
    }

    fn ops_mut(&mut self) -> &mut OpTable {
        &mut self.ops
    }

    fn fixups(&self) -> Option<alloc::boxed::Box<dyn crate::Fixups>> {
        Some(alloc::boxed::Box::new(RiscvFixups))
    }
}

/// 预实例化：常用位宽（RV64 / RV32）的基本集与各扩展的登记在本 crate 单态化一次。工作区开了 `-Zshare-generics`
/// （`.cargo/config.toml`），下游按需拼接时（`Riscv::<Rv64>::default()` 再 `register_c()` …）直接链接这里的实例，不再各自
/// 展开整套 op 登记、重做 ThinLTO。只取函数指针、从不调用；其他组合（插件方言等）照旧在下游展开
// 不加 inline(never) 时这个小函数会被 rustc 自动当成可跨 crate 内联的，上游不生成它，预实例化就落空
#[doc(hidden)]
#[inline(never)]
pub fn prebuilt() -> (Prebuilt<Rv64>, Prebuilt<Rv32>) {
    (prebuilt_of::<Rv64>(), prebuilt_of::<Rv32>())
}

/// 一种位宽的预实例化：构造、各扩展的登记、加进 [`Dialects`](crate::Dialects)
#[doc(hidden)]
pub type Prebuilt<X> = (fn() -> Riscv<X>, [fn(&mut Riscv<X>) -> &mut Riscv<X>; 12], fn(&mut crate::Dialects, Riscv<X>));

fn prebuilt_of<X: Xlen>() -> Prebuilt<X> {
    (
        Riscv::<X>::default,
        [
            Riscv::<X>::without_a,
            Riscv::<X>::without_d,
            Riscv::<X>::register_c,
            Riscv::<X>::register_zba,
            Riscv::<X>::register_zbb,
            Riscv::<X>::register_zbs,
            Riscv::<X>::register_zfh,
            Riscv::<X>::register_q,
            Riscv::<X>::register_zfa_q,
            Riscv::<X>::register_zfa,
            Riscv::<X>::register_zfa_h,
            Riscv::<X>::register_zicond,
        ],
        crate::Dialects::add::<Riscv<X>>,
    )
}

impl<X: Xlen> Default for Riscv<X> {
    /// RV64G / RV32G（I、M、A、F、D、Zicsr）
    fn default() -> Self {
        let mut d = Self { ops: OpTable::new(), xlen: PhantomData };
        d.register_base();
        X::base(&mut d);
        d
    }
}

impl mlircontext::BitWide for Rv64 {
    const BITS: u32 = 64;
}

impl Xlen for Rv64 {
    fn base(d: &mut Riscv<Self>) {
        d.register_op::<Csrrw>();
        d.register_asm::<Csrrw>();
        d.register_mc::<Csrrw>();
        d.register_op::<Csrrs>();
        d.register_asm::<Csrrs>();
        d.register_mc::<Csrrs>();
        d.register_op::<Csrrc>();
        d.register_asm::<Csrrc>();
        d.register_mc::<Csrrc>();
        d.register_op::<Csrrwi>();
        d.register_asm::<Csrrwi>();
        d.register_mc::<Csrrwi>();
        d.register_op::<Csrrsi>();
        d.register_asm::<Csrrsi>();
        d.register_mc::<Csrrsi>();
        d.register_op::<Csrrci>();
        d.register_asm::<Csrrci>();
        d.register_mc::<Csrrci>();
        d.register_op::<Addw>();
        d.register_asm::<Addw>();
        d.register_mc::<Addw>();
        d.register_op::<Subw>();
        d.register_asm::<Subw>();
        d.register_mc::<Subw>();
        d.register_op::<Sllw>();
        d.register_asm::<Sllw>();
        d.register_mc::<Sllw>();
        d.register_op::<Srlw>();
        d.register_asm::<Srlw>();
        d.register_mc::<Srlw>();
        d.register_op::<Sraw>();
        d.register_asm::<Sraw>();
        d.register_mc::<Sraw>();
        d.register_op::<Mulw>();
        d.register_asm::<Mulw>();
        d.register_mc::<Mulw>();
        d.register_op::<Divw>();
        d.register_asm::<Divw>();
        d.register_mc::<Divw>();
        d.register_op::<Divuw>();
        d.register_asm::<Divuw>();
        d.register_mc::<Divuw>();
        d.register_op::<Remw>();
        d.register_asm::<Remw>();
        d.register_mc::<Remw>();
        d.register_op::<Remuw>();
        d.register_asm::<Remuw>();
        d.register_mc::<Remuw>();
        d.register_op::<Addiw>();
        d.register_asm::<Addiw>();
        d.register_mc::<Addiw>();
        d.register_op::<Slli>();
        d.register_asm::<Slli>();
        d.register_mc::<Slli>();
        d.register_op::<Srli>();
        d.register_asm::<Srli>();
        d.register_mc::<Srli>();
        d.register_op::<Srai>();
        d.register_asm::<Srai>();
        d.register_mc::<Srai>();
        d.register_op::<Slliw>();
        d.register_asm::<Slliw>();
        d.register_mc::<Slliw>();
        d.register_op::<Srliw>();
        d.register_asm::<Srliw>();
        d.register_mc::<Srliw>();
        d.register_op::<Sraiw>();
        d.register_asm::<Sraiw>();
        d.register_mc::<Sraiw>();
        d.register_op::<Ld>();
        d.register_asm::<Ld>();
        d.register_mc::<Ld>();
        d.register_op::<Lwu>();
        d.register_asm::<Lwu>();
        d.register_mc::<Lwu>();
        d.register_op::<Sd>();
        d.register_asm::<Sd>();
        d.register_mc::<Sd>();
        d.register_op::<LrD>();
        d.register_asm::<LrD>();
        d.register_mc::<LrD>();
        d.register_op::<ScD>();
        d.register_asm::<ScD>();
        d.register_mc::<ScD>();
        d.register_op::<AmoswapD>();
        d.register_asm::<AmoswapD>();
        d.register_mc::<AmoswapD>();
        d.register_op::<AmoaddD>();
        d.register_asm::<AmoaddD>();
        d.register_mc::<AmoaddD>();
        d.register_op::<AmoxorD>();
        d.register_asm::<AmoxorD>();
        d.register_mc::<AmoxorD>();
        d.register_op::<AmoandD>();
        d.register_asm::<AmoandD>();
        d.register_mc::<AmoandD>();
        d.register_op::<AmoorD>();
        d.register_asm::<AmoorD>();
        d.register_mc::<AmoorD>();
        d.register_op::<AmominD>();
        d.register_asm::<AmominD>();
        d.register_mc::<AmominD>();
        d.register_op::<AmomaxD>();
        d.register_asm::<AmomaxD>();
        d.register_mc::<AmomaxD>();
        d.register_op::<AmominuD>();
        d.register_asm::<AmominuD>();
        d.register_mc::<AmominuD>();
        d.register_op::<AmomaxuD>();
        d.register_asm::<AmomaxuD>();
        d.register_mc::<AmomaxuD>();
        d.register_op::<FcvtLS>();
        d.register_asm::<FcvtLS>();
        d.register_mc::<FcvtLS>();
        d.register_op::<FcvtSL>();
        d.register_asm::<FcvtSL>();
        d.register_mc::<FcvtSL>();
        d.register_op::<FcvtLuS>();
        d.register_asm::<FcvtLuS>();
        d.register_mc::<FcvtLuS>();
        d.register_op::<FcvtSLu>();
        d.register_asm::<FcvtSLu>();
        d.register_mc::<FcvtSLu>();
        d.register_op::<FmvXD>();
        d.register_asm::<FmvXD>();
        d.register_mc::<FmvXD>();
        d.register_op::<FmvDX>();
        d.register_asm::<FmvDX>();
        d.register_mc::<FmvDX>();
        d.register_op::<FcvtLD>();
        d.register_asm::<FcvtLD>();
        d.register_mc::<FcvtLD>();
        d.register_op::<FcvtDL>();
        d.register_asm::<FcvtDL>();
        d.register_mc::<FcvtDL>();
        d.register_op::<FcvtLuD>();
        d.register_asm::<FcvtLuD>();
        d.register_mc::<FcvtLuD>();
        d.register_op::<FcvtDLu>();
        d.register_asm::<FcvtDLu>();
        d.register_mc::<FcvtDLu>();
    }

    /// 注册 C 扩展（压缩指令，RV64）的 op：注册后汇编 `c.xxx` 与 16 位机器码可读，基础 op 编得成压缩形式的就编成 16 位
    fn c(d: &mut Riscv<Self>) {
        d.register_op::<CJ>();
        d.register_asm::<CJ>();
        d.register_mc::<CJ>();
        d.register_op::<CBcond>();
        d.register_asm::<CBcond>();
        d.register_mc::<CBcond>();
        d.register_op::<CAddi4spn>();
        d.register_asm::<CAddi4spn>();
        d.register_mc::<CAddi4spn>();
        d.register_op::<CFld>();
        d.register_asm::<CFld>();
        d.register_mc::<CFld>();
        d.register_op::<CLw>();
        d.register_asm::<CLw>();
        d.register_mc::<CLw>();
        d.register_op::<CLd>();
        d.register_asm::<CLd>();
        d.register_mc::<CLd>();
        d.register_op::<CFsd>();
        d.register_asm::<CFsd>();
        d.register_mc::<CFsd>();
        d.register_op::<CSw>();
        d.register_asm::<CSw>();
        d.register_mc::<CSw>();
        d.register_op::<CSd>();
        d.register_asm::<CSd>();
        d.register_mc::<CSd>();
        d.register_op::<CNop>();
        d.register_asm::<CNop>();
        d.register_mc::<CNop>();
        d.register_op::<CAddi>();
        d.register_asm::<CAddi>();
        d.register_mc::<CAddi>();
        d.register_op::<CAddiw>();
        d.register_asm::<CAddiw>();
        d.register_mc::<CAddiw>();
        d.register_op::<CLi>();
        d.register_asm::<CLi>();
        d.register_mc::<CLi>();
        d.register_op::<CAddi16sp>();
        d.register_asm::<CAddi16sp>();
        d.register_mc::<CAddi16sp>();
        d.register_op::<CLui>();
        d.register_asm::<CLui>();
        d.register_mc::<CLui>();
        d.register_op::<CSrli>();
        d.register_asm::<CSrli>();
        d.register_mc::<CSrli>();
        d.register_op::<CSrai>();
        d.register_asm::<CSrai>();
        d.register_mc::<CSrai>();
        d.register_op::<CAndi>();
        d.register_asm::<CAndi>();
        d.register_mc::<CAndi>();
        d.register_op::<CSub>();
        d.register_asm::<CSub>();
        d.register_mc::<CSub>();
        d.register_op::<CXor>();
        d.register_asm::<CXor>();
        d.register_mc::<CXor>();
        d.register_op::<COr>();
        d.register_asm::<COr>();
        d.register_mc::<COr>();
        d.register_op::<CAnd>();
        d.register_asm::<CAnd>();
        d.register_mc::<CAnd>();
        d.register_op::<CSubw>();
        d.register_asm::<CSubw>();
        d.register_mc::<CSubw>();
        d.register_op::<CAddw>();
        d.register_asm::<CAddw>();
        d.register_mc::<CAddw>();
        d.register_op::<CSlli>();
        d.register_asm::<CSlli>();
        d.register_mc::<CSlli>();
        d.register_op::<CFldsp>();
        d.register_asm::<CFldsp>();
        d.register_mc::<CFldsp>();
        d.register_op::<CLwsp>();
        d.register_asm::<CLwsp>();
        d.register_mc::<CLwsp>();
        d.register_op::<CLdsp>();
        d.register_asm::<CLdsp>();
        d.register_mc::<CLdsp>();
        d.register_op::<CJr>();
        d.register_asm::<CJr>();
        d.register_mc::<CJr>();
        d.register_op::<CMv>();
        d.register_asm::<CMv>();
        d.register_mc::<CMv>();
        d.register_op::<CEbreak>();
        d.register_asm::<CEbreak>();
        d.register_mc::<CEbreak>();
        d.register_op::<CJalr>();
        d.register_asm::<CJalr>();
        d.register_mc::<CJalr>();
        d.register_op::<CAdd>();
        d.register_asm::<CAdd>();
        d.register_mc::<CAdd>();
        d.register_op::<CFsdsp>();
        d.register_asm::<CFsdsp>();
        d.register_mc::<CFsdsp>();
        d.register_op::<CSwsp>();
        d.register_asm::<CSwsp>();
        d.register_mc::<CSwsp>();
        d.register_op::<CSdsp>();
        d.register_asm::<CSdsp>();
        d.register_mc::<CSdsp>();
    }

    /// 注册 Zba 扩展（地址计算，RV64）的 op
    fn zba(d: &mut Riscv<Self>) {
        d.register_op::<AddUw>();
        d.register_asm::<AddUw>();
        d.register_mc::<AddUw>();
        d.register_op::<Sh1add>();
        d.register_asm::<Sh1add>();
        d.register_mc::<Sh1add>();
        d.register_op::<Sh2add>();
        d.register_asm::<Sh2add>();
        d.register_mc::<Sh2add>();
        d.register_op::<Sh3add>();
        d.register_asm::<Sh3add>();
        d.register_mc::<Sh3add>();
        d.register_op::<Sh1addUw>();
        d.register_asm::<Sh1addUw>();
        d.register_mc::<Sh1addUw>();
        d.register_op::<Sh2addUw>();
        d.register_asm::<Sh2addUw>();
        d.register_mc::<Sh2addUw>();
        d.register_op::<Sh3addUw>();
        d.register_asm::<Sh3addUw>();
        d.register_mc::<Sh3addUw>();
        d.register_op::<SlliUw>();
        d.register_asm::<SlliUw>();
        d.register_mc::<SlliUw>();
    }

    /// 注册 Zbb 扩展（基本位操作，RV64）的 op
    fn zbb(d: &mut Riscv<Self>) {
        d.register_op::<Andn>();
        d.register_asm::<Andn>();
        d.register_mc::<Andn>();
        d.register_op::<Orn>();
        d.register_asm::<Orn>();
        d.register_mc::<Orn>();
        d.register_op::<Xnor>();
        d.register_asm::<Xnor>();
        d.register_mc::<Xnor>();
        d.register_op::<Clz>();
        d.register_asm::<Clz>();
        d.register_mc::<Clz>();
        d.register_op::<Clzw>();
        d.register_asm::<Clzw>();
        d.register_mc::<Clzw>();
        d.register_op::<Ctz>();
        d.register_asm::<Ctz>();
        d.register_mc::<Ctz>();
        d.register_op::<Ctzw>();
        d.register_asm::<Ctzw>();
        d.register_mc::<Ctzw>();
        d.register_op::<Cpop>();
        d.register_asm::<Cpop>();
        d.register_mc::<Cpop>();
        d.register_op::<Cpopw>();
        d.register_asm::<Cpopw>();
        d.register_mc::<Cpopw>();
        d.register_op::<Max>();
        d.register_asm::<Max>();
        d.register_mc::<Max>();
        d.register_op::<Maxu>();
        d.register_asm::<Maxu>();
        d.register_mc::<Maxu>();
        d.register_op::<Min>();
        d.register_asm::<Min>();
        d.register_mc::<Min>();
        d.register_op::<Minu>();
        d.register_asm::<Minu>();
        d.register_mc::<Minu>();
        d.register_op::<SextB>();
        d.register_asm::<SextB>();
        d.register_mc::<SextB>();
        d.register_op::<SextH>();
        d.register_asm::<SextH>();
        d.register_mc::<SextH>();
        d.register_op::<ZextH>();
        d.register_asm::<ZextH>();
        d.register_mc::<ZextH>();
        d.register_op::<Rol>();
        d.register_asm::<Rol>();
        d.register_mc::<Rol>();
        d.register_op::<Rolw>();
        d.register_asm::<Rolw>();
        d.register_mc::<Rolw>();
        d.register_op::<Ror>();
        d.register_asm::<Ror>();
        d.register_mc::<Ror>();
        d.register_op::<Rorw>();
        d.register_asm::<Rorw>();
        d.register_mc::<Rorw>();
        d.register_op::<Rori>();
        d.register_asm::<Rori>();
        d.register_mc::<Rori>();
        d.register_op::<Roriw>();
        d.register_asm::<Roriw>();
        d.register_mc::<Roriw>();
        d.register_op::<OrcB>();
        d.register_asm::<OrcB>();
        d.register_mc::<OrcB>();
        d.register_op::<Rev8>();
        d.register_asm::<Rev8>();
        d.register_mc::<Rev8>();
    }

    /// 注册 Zbs 扩展（单个位操作，RV64）的 op
    fn zbs(d: &mut Riscv<Self>) {
        d.register_op::<Bclr>();
        d.register_asm::<Bclr>();
        d.register_mc::<Bclr>();
        d.register_op::<Bext>();
        d.register_asm::<Bext>();
        d.register_mc::<Bext>();
        d.register_op::<Binv>();
        d.register_asm::<Binv>();
        d.register_mc::<Binv>();
        d.register_op::<Bset>();
        d.register_asm::<Bset>();
        d.register_mc::<Bset>();
        d.register_op::<Bclri>();
        d.register_asm::<Bclri>();
        d.register_mc::<Bclri>();
        d.register_op::<Bexti>();
        d.register_asm::<Bexti>();
        d.register_mc::<Bexti>();
        d.register_op::<Binvi>();
        d.register_asm::<Binvi>();
        d.register_mc::<Binvi>();
        d.register_op::<Bseti>();
        d.register_asm::<Bseti>();
        d.register_mc::<Bseti>();
    }

    /// 注册 Zfh 扩展（半精度浮点，RV64）的 op
    fn zfh(d: &mut Riscv<Self>) {
        d.register_op::<Flh>();
        d.register_asm::<Flh>();
        d.register_mc::<Flh>();
        d.register_op::<Fsh>();
        d.register_asm::<Fsh>();
        d.register_mc::<Fsh>();
        d.register_op::<FaddH>();
        d.register_asm::<FaddH>();
        d.register_mc::<FaddH>();
        d.register_op::<FsubH>();
        d.register_asm::<FsubH>();
        d.register_mc::<FsubH>();
        d.register_op::<FmulH>();
        d.register_asm::<FmulH>();
        d.register_mc::<FmulH>();
        d.register_op::<FdivH>();
        d.register_asm::<FdivH>();
        d.register_mc::<FdivH>();
        d.register_op::<FsqrtH>();
        d.register_asm::<FsqrtH>();
        d.register_mc::<FsqrtH>();
        d.register_op::<FsgnjH>();
        d.register_asm::<FsgnjH>();
        d.register_mc::<FsgnjH>();
        d.register_op::<FsgnjnH>();
        d.register_asm::<FsgnjnH>();
        d.register_mc::<FsgnjnH>();
        d.register_op::<FsgnjxH>();
        d.register_asm::<FsgnjxH>();
        d.register_mc::<FsgnjxH>();
        d.register_op::<FminH>();
        d.register_asm::<FminH>();
        d.register_mc::<FminH>();
        d.register_op::<FmaxH>();
        d.register_asm::<FmaxH>();
        d.register_mc::<FmaxH>();
        d.register_op::<FeqH>();
        d.register_asm::<FeqH>();
        d.register_mc::<FeqH>();
        d.register_op::<FltH>();
        d.register_asm::<FltH>();
        d.register_mc::<FltH>();
        d.register_op::<FleH>();
        d.register_asm::<FleH>();
        d.register_mc::<FleH>();
        d.register_op::<FclassH>();
        d.register_asm::<FclassH>();
        d.register_mc::<FclassH>();
        d.register_op::<FcvtWH>();
        d.register_asm::<FcvtWH>();
        d.register_mc::<FcvtWH>();
        d.register_op::<FcvtWuH>();
        d.register_asm::<FcvtWuH>();
        d.register_mc::<FcvtWuH>();
        d.register_op::<FcvtLH>();
        d.register_asm::<FcvtLH>();
        d.register_mc::<FcvtLH>();
        d.register_op::<FcvtLuH>();
        d.register_asm::<FcvtLuH>();
        d.register_mc::<FcvtLuH>();
        d.register_op::<FmaddH>();
        d.register_asm::<FmaddH>();
        d.register_mc::<FmaddH>();
        d.register_op::<FmsubH>();
        d.register_asm::<FmsubH>();
        d.register_mc::<FmsubH>();
        d.register_op::<FnmsubH>();
        d.register_asm::<FnmsubH>();
        d.register_mc::<FnmsubH>();
        d.register_op::<FnmaddH>();
        d.register_asm::<FnmaddH>();
        d.register_mc::<FnmaddH>();
        d.register_op::<FcvtHW>();
        d.register_asm::<FcvtHW>();
        d.register_mc::<FcvtHW>();
        d.register_op::<FcvtHWu>();
        d.register_asm::<FcvtHWu>();
        d.register_mc::<FcvtHWu>();
        d.register_op::<FcvtHL>();
        d.register_asm::<FcvtHL>();
        d.register_mc::<FcvtHL>();
        d.register_op::<FcvtHLu>();
        d.register_asm::<FcvtHLu>();
        d.register_mc::<FcvtHLu>();
        d.register_op::<FmvXH>();
        d.register_asm::<FmvXH>();
        d.register_mc::<FmvXH>();
        d.register_op::<FmvHX>();
        d.register_asm::<FmvHX>();
        d.register_mc::<FmvHX>();
        d.register_op::<FcvtDH>();
        d.register_asm::<FcvtDH>();
        d.register_mc::<FcvtDH>();
        d.register_op::<FcvtSH>();
        d.register_asm::<FcvtSH>();
        d.register_mc::<FcvtSH>();
        d.register_op::<FcvtHD>();
        d.register_asm::<FcvtHD>();
        d.register_mc::<FcvtHD>();
        d.register_op::<FcvtHS>();
        d.register_asm::<FcvtHS>();
        d.register_mc::<FcvtHS>();
    }

    /// 注册 Q 扩展（四精度浮点，RV64）的 op
    fn q(d: &mut Riscv<Self>) {
        d.register_op::<FaddQ>();
        d.register_asm::<FaddQ>();
        d.register_mc::<FaddQ>();
        d.register_op::<FsubQ>();
        d.register_asm::<FsubQ>();
        d.register_mc::<FsubQ>();
        d.register_op::<FmulQ>();
        d.register_asm::<FmulQ>();
        d.register_mc::<FmulQ>();
        d.register_op::<FdivQ>();
        d.register_asm::<FdivQ>();
        d.register_mc::<FdivQ>();
        d.register_op::<FsqrtQ>();
        d.register_asm::<FsqrtQ>();
        d.register_mc::<FsqrtQ>();
        d.register_op::<FsgnjQ>();
        d.register_asm::<FsgnjQ>();
        d.register_mc::<FsgnjQ>();
        d.register_op::<FsgnjnQ>();
        d.register_asm::<FsgnjnQ>();
        d.register_mc::<FsgnjnQ>();
        d.register_op::<FsgnjxQ>();
        d.register_asm::<FsgnjxQ>();
        d.register_mc::<FsgnjxQ>();
        d.register_op::<FminQ>();
        d.register_asm::<FminQ>();
        d.register_mc::<FminQ>();
        d.register_op::<FmaxQ>();
        d.register_asm::<FmaxQ>();
        d.register_mc::<FmaxQ>();
        d.register_op::<FeqQ>();
        d.register_asm::<FeqQ>();
        d.register_mc::<FeqQ>();
        d.register_op::<FltQ>();
        d.register_asm::<FltQ>();
        d.register_mc::<FltQ>();
        d.register_op::<FleQ>();
        d.register_asm::<FleQ>();
        d.register_mc::<FleQ>();
        d.register_op::<FclassQ>();
        d.register_asm::<FclassQ>();
        d.register_mc::<FclassQ>();
        d.register_op::<FcvtWQ>();
        d.register_asm::<FcvtWQ>();
        d.register_mc::<FcvtWQ>();
        d.register_op::<FcvtWuQ>();
        d.register_asm::<FcvtWuQ>();
        d.register_mc::<FcvtWuQ>();
        d.register_op::<FcvtLQ>();
        d.register_asm::<FcvtLQ>();
        d.register_mc::<FcvtLQ>();
        d.register_op::<FcvtLuQ>();
        d.register_asm::<FcvtLuQ>();
        d.register_mc::<FcvtLuQ>();
        d.register_op::<FmaddQ>();
        d.register_asm::<FmaddQ>();
        d.register_mc::<FmaddQ>();
        d.register_op::<FmsubQ>();
        d.register_asm::<FmsubQ>();
        d.register_mc::<FmsubQ>();
        d.register_op::<FnmsubQ>();
        d.register_asm::<FnmsubQ>();
        d.register_mc::<FnmsubQ>();
        d.register_op::<FnmaddQ>();
        d.register_asm::<FnmaddQ>();
        d.register_mc::<FnmaddQ>();
        d.register_op::<FcvtQW>();
        d.register_asm::<FcvtQW>();
        d.register_mc::<FcvtQW>();
        d.register_op::<FcvtQWu>();
        d.register_asm::<FcvtQWu>();
        d.register_mc::<FcvtQWu>();
        d.register_op::<FcvtQL>();
        d.register_asm::<FcvtQL>();
        d.register_mc::<FcvtQL>();
        d.register_op::<FcvtQLu>();
        d.register_asm::<FcvtQLu>();
        d.register_mc::<FcvtQLu>();
        d.register_op::<FcvtSQ>();
        d.register_asm::<FcvtSQ>();
        d.register_mc::<FcvtSQ>();
        d.register_op::<FcvtDQ>();
        d.register_asm::<FcvtDQ>();
        d.register_mc::<FcvtDQ>();
        d.register_op::<FcvtQS>();
        d.register_asm::<FcvtQS>();
        d.register_mc::<FcvtQS>();
        d.register_op::<FcvtQD>();
        d.register_asm::<FcvtQD>();
        d.register_mc::<FcvtQD>();
        d.register_op::<Flq>();
        d.register_asm::<Flq>();
        d.register_mc::<Flq>();
        d.register_op::<Fsq>();
        d.register_asm::<Fsq>();
        d.register_mc::<Fsq>();
    }

    /// 注册 Zfa 扩展里四精度的 op（`fli.q` …，另有 RV64 独有的 `fmvh.x.q`、`fmvp.q.x`；须有 Q）
    fn zfa_q(d: &mut Riscv<Self>) {
        d.register_op::<FminmQ>();
        d.register_asm::<FminmQ>();
        d.register_mc::<FminmQ>();
        d.register_op::<FmaxmQ>();
        d.register_asm::<FmaxmQ>();
        d.register_mc::<FmaxmQ>();
        d.register_op::<FroundQ>();
        d.register_asm::<FroundQ>();
        d.register_mc::<FroundQ>();
        d.register_op::<FroundnxQ>();
        d.register_asm::<FroundnxQ>();
        d.register_mc::<FroundnxQ>();
        d.register_op::<FleqQ>();
        d.register_asm::<FleqQ>();
        d.register_mc::<FleqQ>();
        d.register_op::<FltqQ>();
        d.register_asm::<FltqQ>();
        d.register_mc::<FltqQ>();
        d.register_op::<FliQ>();
        d.register_asm::<FliQ>();
        d.register_mc::<FliQ>();
        d.register_op::<FmvhXQ>();
        d.register_asm::<FmvhXQ>();
        d.register_mc::<FmvhXQ>();
        d.register_op::<FmvpQX>();
        d.register_asm::<FmvpQX>();
        d.register_mc::<FmvpQX>();
    }

    fn zfa(_d: &mut Riscv<Self>) {}
}

impl mlircontext::BitWide for Rv32 {
    const BITS: u32 = 32;
}

impl Xlen for Rv32 {
    fn base(d: &mut Riscv<Self>) {
        d.register_op::<CsrrwRv32>();
        d.register_asm::<CsrrwRv32>();
        d.register_mc::<CsrrwRv32>();
        d.register_op::<CsrrsRv32>();
        d.register_asm::<CsrrsRv32>();
        d.register_mc::<CsrrsRv32>();
        d.register_op::<CsrrcRv32>();
        d.register_asm::<CsrrcRv32>();
        d.register_mc::<CsrrcRv32>();
        d.register_op::<CsrrwiRv32>();
        d.register_asm::<CsrrwiRv32>();
        d.register_mc::<CsrrwiRv32>();
        d.register_op::<CsrrsiRv32>();
        d.register_asm::<CsrrsiRv32>();
        d.register_mc::<CsrrsiRv32>();
        d.register_op::<CsrrciRv32>();
        d.register_asm::<CsrrciRv32>();
        d.register_mc::<CsrrciRv32>();
        d.register_op::<SlliRv32>();
        d.register_asm::<SlliRv32>();
        d.register_mc::<SlliRv32>();
        d.register_op::<SrliRv32>();
        d.register_asm::<SrliRv32>();
        d.register_mc::<SrliRv32>();
        d.register_op::<SraiRv32>();
        d.register_asm::<SraiRv32>();
        d.register_mc::<SraiRv32>();
    }

    /// 注册 C 扩展（压缩指令，RV32）的 op：没有 `c.addiw` / `c.ld` … ，有 `c.jal`、`c.flw` …；移位量 5 位
    fn c(d: &mut Riscv<Self>) {
        d.register_op::<CJ>();
        d.register_asm::<CJ>();
        d.register_mc::<CJ>();
        d.register_op::<CBcond>();
        d.register_asm::<CBcond>();
        d.register_mc::<CBcond>();
        d.register_op::<CAddi4spn>();
        d.register_asm::<CAddi4spn>();
        d.register_mc::<CAddi4spn>();
        d.register_op::<CFld>();
        d.register_asm::<CFld>();
        d.register_mc::<CFld>();
        d.register_op::<CLw>();
        d.register_asm::<CLw>();
        d.register_mc::<CLw>();
        d.register_op::<CFlw>();
        d.register_asm::<CFlw>();
        d.register_mc::<CFlw>();
        d.register_op::<CFsd>();
        d.register_asm::<CFsd>();
        d.register_mc::<CFsd>();
        d.register_op::<CSw>();
        d.register_asm::<CSw>();
        d.register_mc::<CSw>();
        d.register_op::<CFsw>();
        d.register_asm::<CFsw>();
        d.register_mc::<CFsw>();
        d.register_op::<CNop>();
        d.register_asm::<CNop>();
        d.register_mc::<CNop>();
        d.register_op::<CAddi>();
        d.register_asm::<CAddi>();
        d.register_mc::<CAddi>();
        d.register_op::<CJal>();
        d.register_asm::<CJal>();
        d.register_mc::<CJal>();
        d.register_op::<CLi>();
        d.register_asm::<CLi>();
        d.register_mc::<CLi>();
        d.register_op::<CAddi16sp>();
        d.register_asm::<CAddi16sp>();
        d.register_mc::<CAddi16sp>();
        d.register_op::<CLui>();
        d.register_asm::<CLui>();
        d.register_mc::<CLui>();
        d.register_op::<CSrliRv32>();
        d.register_asm::<CSrliRv32>();
        d.register_mc::<CSrliRv32>();
        d.register_op::<CSraiRv32>();
        d.register_asm::<CSraiRv32>();
        d.register_mc::<CSraiRv32>();
        d.register_op::<CAndi>();
        d.register_asm::<CAndi>();
        d.register_mc::<CAndi>();
        d.register_op::<CSub>();
        d.register_asm::<CSub>();
        d.register_mc::<CSub>();
        d.register_op::<CXor>();
        d.register_asm::<CXor>();
        d.register_mc::<CXor>();
        d.register_op::<COr>();
        d.register_asm::<COr>();
        d.register_mc::<COr>();
        d.register_op::<CAnd>();
        d.register_asm::<CAnd>();
        d.register_mc::<CAnd>();
        d.register_op::<CSlliRv32>();
        d.register_asm::<CSlliRv32>();
        d.register_mc::<CSlliRv32>();
        d.register_op::<CFldsp>();
        d.register_asm::<CFldsp>();
        d.register_mc::<CFldsp>();
        d.register_op::<CLwsp>();
        d.register_asm::<CLwsp>();
        d.register_mc::<CLwsp>();
        d.register_op::<CFlwsp>();
        d.register_asm::<CFlwsp>();
        d.register_mc::<CFlwsp>();
        d.register_op::<CJr>();
        d.register_asm::<CJr>();
        d.register_mc::<CJr>();
        d.register_op::<CMv>();
        d.register_asm::<CMv>();
        d.register_mc::<CMv>();
        d.register_op::<CEbreak>();
        d.register_asm::<CEbreak>();
        d.register_mc::<CEbreak>();
        d.register_op::<CJalr>();
        d.register_asm::<CJalr>();
        d.register_mc::<CJalr>();
        d.register_op::<CAdd>();
        d.register_asm::<CAdd>();
        d.register_mc::<CAdd>();
        d.register_op::<CFsdsp>();
        d.register_asm::<CFsdsp>();
        d.register_mc::<CFsdsp>();
        d.register_op::<CSwsp>();
        d.register_asm::<CSwsp>();
        d.register_mc::<CSwsp>();
        d.register_op::<CFswsp>();
        d.register_asm::<CFswsp>();
        d.register_mc::<CFswsp>();
    }

    /// 注册 Zba 扩展（地址计算，RV32：只有 `sh1add` … ）的 op
    fn zba(d: &mut Riscv<Self>) {
        d.register_op::<Sh1add>();
        d.register_asm::<Sh1add>();
        d.register_mc::<Sh1add>();
        d.register_op::<Sh2add>();
        d.register_asm::<Sh2add>();
        d.register_mc::<Sh2add>();
        d.register_op::<Sh3add>();
        d.register_asm::<Sh3add>();
        d.register_mc::<Sh3add>();
    }

    /// 注册 Zbb 扩展（基本位操作，RV32：没有 `*w`，`rev8` / `zext.h` / `rori` 编码不同）的 op
    fn zbb(d: &mut Riscv<Self>) {
        d.register_op::<Andn>();
        d.register_asm::<Andn>();
        d.register_mc::<Andn>();
        d.register_op::<Orn>();
        d.register_asm::<Orn>();
        d.register_mc::<Orn>();
        d.register_op::<Xnor>();
        d.register_asm::<Xnor>();
        d.register_mc::<Xnor>();
        d.register_op::<Clz>();
        d.register_asm::<Clz>();
        d.register_mc::<Clz>();
        d.register_op::<Ctz>();
        d.register_asm::<Ctz>();
        d.register_mc::<Ctz>();
        d.register_op::<Cpop>();
        d.register_asm::<Cpop>();
        d.register_mc::<Cpop>();
        d.register_op::<Max>();
        d.register_asm::<Max>();
        d.register_mc::<Max>();
        d.register_op::<Maxu>();
        d.register_asm::<Maxu>();
        d.register_mc::<Maxu>();
        d.register_op::<Min>();
        d.register_asm::<Min>();
        d.register_mc::<Min>();
        d.register_op::<Minu>();
        d.register_asm::<Minu>();
        d.register_mc::<Minu>();
        d.register_op::<SextB>();
        d.register_asm::<SextB>();
        d.register_mc::<SextB>();
        d.register_op::<SextH>();
        d.register_asm::<SextH>();
        d.register_mc::<SextH>();
        d.register_op::<ZextHRv32>();
        d.register_asm::<ZextHRv32>();
        d.register_mc::<ZextHRv32>();
        d.register_op::<Rol>();
        d.register_asm::<Rol>();
        d.register_mc::<Rol>();
        d.register_op::<Ror>();
        d.register_asm::<Ror>();
        d.register_mc::<Ror>();
        d.register_op::<RoriRv32>();
        d.register_asm::<RoriRv32>();
        d.register_mc::<RoriRv32>();
        d.register_op::<OrcB>();
        d.register_asm::<OrcB>();
        d.register_mc::<OrcB>();
        d.register_op::<Rev8Rv32>();
        d.register_asm::<Rev8Rv32>();
        d.register_mc::<Rev8Rv32>();
    }

    /// 注册 Zbs 扩展（单个位操作，RV32：立即数形式的位号 5 位）的 op
    fn zbs(d: &mut Riscv<Self>) {
        d.register_op::<Bclr>();
        d.register_asm::<Bclr>();
        d.register_mc::<Bclr>();
        d.register_op::<Bext>();
        d.register_asm::<Bext>();
        d.register_mc::<Bext>();
        d.register_op::<Binv>();
        d.register_asm::<Binv>();
        d.register_mc::<Binv>();
        d.register_op::<Bset>();
        d.register_asm::<Bset>();
        d.register_mc::<Bset>();
        d.register_op::<BclriRv32>();
        d.register_asm::<BclriRv32>();
        d.register_mc::<BclriRv32>();
        d.register_op::<BextiRv32>();
        d.register_asm::<BextiRv32>();
        d.register_mc::<BextiRv32>();
        d.register_op::<BinviRv32>();
        d.register_asm::<BinviRv32>();
        d.register_mc::<BinviRv32>();
        d.register_op::<BsetiRv32>();
        d.register_asm::<BsetiRv32>();
        d.register_mc::<BsetiRv32>();
    }

    /// 注册 Zfh 扩展（半精度浮点，RV32：没有 `fcvt.l.h` / `fcvt.h.l` …）的 op
    fn zfh(d: &mut Riscv<Self>) {
        d.register_op::<Flh>();
        d.register_asm::<Flh>();
        d.register_mc::<Flh>();
        d.register_op::<Fsh>();
        d.register_asm::<Fsh>();
        d.register_mc::<Fsh>();
        d.register_op::<FaddH>();
        d.register_asm::<FaddH>();
        d.register_mc::<FaddH>();
        d.register_op::<FsubH>();
        d.register_asm::<FsubH>();
        d.register_mc::<FsubH>();
        d.register_op::<FmulH>();
        d.register_asm::<FmulH>();
        d.register_mc::<FmulH>();
        d.register_op::<FdivH>();
        d.register_asm::<FdivH>();
        d.register_mc::<FdivH>();
        d.register_op::<FsqrtH>();
        d.register_asm::<FsqrtH>();
        d.register_mc::<FsqrtH>();
        d.register_op::<FsgnjH>();
        d.register_asm::<FsgnjH>();
        d.register_mc::<FsgnjH>();
        d.register_op::<FsgnjnH>();
        d.register_asm::<FsgnjnH>();
        d.register_mc::<FsgnjnH>();
        d.register_op::<FsgnjxH>();
        d.register_asm::<FsgnjxH>();
        d.register_mc::<FsgnjxH>();
        d.register_op::<FminH>();
        d.register_asm::<FminH>();
        d.register_mc::<FminH>();
        d.register_op::<FmaxH>();
        d.register_asm::<FmaxH>();
        d.register_mc::<FmaxH>();
        d.register_op::<FeqH>();
        d.register_asm::<FeqH>();
        d.register_mc::<FeqH>();
        d.register_op::<FltH>();
        d.register_asm::<FltH>();
        d.register_mc::<FltH>();
        d.register_op::<FleH>();
        d.register_asm::<FleH>();
        d.register_mc::<FleH>();
        d.register_op::<FclassH>();
        d.register_asm::<FclassH>();
        d.register_mc::<FclassH>();
        d.register_op::<FcvtWH>();
        d.register_asm::<FcvtWH>();
        d.register_mc::<FcvtWH>();
        d.register_op::<FcvtWuH>();
        d.register_asm::<FcvtWuH>();
        d.register_mc::<FcvtWuH>();
        d.register_op::<FmaddH>();
        d.register_asm::<FmaddH>();
        d.register_mc::<FmaddH>();
        d.register_op::<FmsubH>();
        d.register_asm::<FmsubH>();
        d.register_mc::<FmsubH>();
        d.register_op::<FnmsubH>();
        d.register_asm::<FnmsubH>();
        d.register_mc::<FnmsubH>();
        d.register_op::<FnmaddH>();
        d.register_asm::<FnmaddH>();
        d.register_mc::<FnmaddH>();
        d.register_op::<FcvtHW>();
        d.register_asm::<FcvtHW>();
        d.register_mc::<FcvtHW>();
        d.register_op::<FcvtHWu>();
        d.register_asm::<FcvtHWu>();
        d.register_mc::<FcvtHWu>();
        d.register_op::<FmvXH>();
        d.register_asm::<FmvXH>();
        d.register_mc::<FmvXH>();
        d.register_op::<FmvHX>();
        d.register_asm::<FmvHX>();
        d.register_mc::<FmvHX>();
        d.register_op::<FcvtDH>();
        d.register_asm::<FcvtDH>();
        d.register_mc::<FcvtDH>();
        d.register_op::<FcvtSH>();
        d.register_asm::<FcvtSH>();
        d.register_mc::<FcvtSH>();
        d.register_op::<FcvtHD>();
        d.register_asm::<FcvtHD>();
        d.register_mc::<FcvtHD>();
        d.register_op::<FcvtHS>();
        d.register_asm::<FcvtHS>();
        d.register_mc::<FcvtHS>();
    }

    /// 注册 Q 扩展（四精度浮点，RV32：没有 `fcvt.l.q` / `fcvt.q.l` …）的 op
    fn q(d: &mut Riscv<Self>) {
        d.register_op::<FaddQ>();
        d.register_asm::<FaddQ>();
        d.register_mc::<FaddQ>();
        d.register_op::<FsubQ>();
        d.register_asm::<FsubQ>();
        d.register_mc::<FsubQ>();
        d.register_op::<FmulQ>();
        d.register_asm::<FmulQ>();
        d.register_mc::<FmulQ>();
        d.register_op::<FdivQ>();
        d.register_asm::<FdivQ>();
        d.register_mc::<FdivQ>();
        d.register_op::<FsqrtQ>();
        d.register_asm::<FsqrtQ>();
        d.register_mc::<FsqrtQ>();
        d.register_op::<FsgnjQ>();
        d.register_asm::<FsgnjQ>();
        d.register_mc::<FsgnjQ>();
        d.register_op::<FsgnjnQ>();
        d.register_asm::<FsgnjnQ>();
        d.register_mc::<FsgnjnQ>();
        d.register_op::<FsgnjxQ>();
        d.register_asm::<FsgnjxQ>();
        d.register_mc::<FsgnjxQ>();
        d.register_op::<FminQ>();
        d.register_asm::<FminQ>();
        d.register_mc::<FminQ>();
        d.register_op::<FmaxQ>();
        d.register_asm::<FmaxQ>();
        d.register_mc::<FmaxQ>();
        d.register_op::<FeqQ>();
        d.register_asm::<FeqQ>();
        d.register_mc::<FeqQ>();
        d.register_op::<FltQ>();
        d.register_asm::<FltQ>();
        d.register_mc::<FltQ>();
        d.register_op::<FleQ>();
        d.register_asm::<FleQ>();
        d.register_mc::<FleQ>();
        d.register_op::<FclassQ>();
        d.register_asm::<FclassQ>();
        d.register_mc::<FclassQ>();
        d.register_op::<FcvtWQ>();
        d.register_asm::<FcvtWQ>();
        d.register_mc::<FcvtWQ>();
        d.register_op::<FcvtWuQ>();
        d.register_asm::<FcvtWuQ>();
        d.register_mc::<FcvtWuQ>();
        d.register_op::<FmaddQ>();
        d.register_asm::<FmaddQ>();
        d.register_mc::<FmaddQ>();
        d.register_op::<FmsubQ>();
        d.register_asm::<FmsubQ>();
        d.register_mc::<FmsubQ>();
        d.register_op::<FnmsubQ>();
        d.register_asm::<FnmsubQ>();
        d.register_mc::<FnmsubQ>();
        d.register_op::<FnmaddQ>();
        d.register_asm::<FnmaddQ>();
        d.register_mc::<FnmaddQ>();
        d.register_op::<FcvtQW>();
        d.register_asm::<FcvtQW>();
        d.register_mc::<FcvtQW>();
        d.register_op::<FcvtQWu>();
        d.register_asm::<FcvtQWu>();
        d.register_mc::<FcvtQWu>();
        d.register_op::<FcvtSQ>();
        d.register_asm::<FcvtSQ>();
        d.register_mc::<FcvtSQ>();
        d.register_op::<FcvtDQ>();
        d.register_asm::<FcvtDQ>();
        d.register_mc::<FcvtDQ>();
        d.register_op::<FcvtQS>();
        d.register_asm::<FcvtQS>();
        d.register_mc::<FcvtQS>();
        d.register_op::<FcvtQD>();
        d.register_asm::<FcvtQD>();
        d.register_mc::<FcvtQD>();
        d.register_op::<Flq>();
        d.register_asm::<Flq>();
        d.register_mc::<Flq>();
        d.register_op::<Fsq>();
        d.register_asm::<Fsq>();
        d.register_mc::<Fsq>();
    }

    /// 注册 Zfa 扩展里四精度的 op（RV32：没有 `fmvh.x.q`、`fmvp.q.x`；须有 Q）
    fn zfa_q(d: &mut Riscv<Self>) {
        d.register_op::<FminmQ>();
        d.register_asm::<FminmQ>();
        d.register_mc::<FminmQ>();
        d.register_op::<FmaxmQ>();
        d.register_asm::<FmaxmQ>();
        d.register_mc::<FmaxmQ>();
        d.register_op::<FroundQ>();
        d.register_asm::<FroundQ>();
        d.register_mc::<FroundQ>();
        d.register_op::<FroundnxQ>();
        d.register_asm::<FroundnxQ>();
        d.register_mc::<FroundnxQ>();
        d.register_op::<FleqQ>();
        d.register_asm::<FleqQ>();
        d.register_mc::<FleqQ>();
        d.register_op::<FltqQ>();
        d.register_asm::<FltqQ>();
        d.register_mc::<FltqQ>();
        d.register_op::<FliQ>();
        d.register_asm::<FliQ>();
        d.register_mc::<FliQ>();
    }

    fn zfa(d: &mut Riscv<Self>) {
        d.register_op::<FmvhXD>();
        d.register_asm::<FmvhXD>();
        d.register_mc::<FmvhXD>();
        d.register_op::<FmvpDX>();
        d.register_asm::<FmvpDX>();
        d.register_mc::<FmvpDX>();
    }
}
