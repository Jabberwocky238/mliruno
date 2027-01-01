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
mod regin;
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
pub use regin::{FprC, GprC, GprNz, GprNzSp, RegIn, Sp};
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
        self.register_insn::<Add>();
        self.register_insn::<Sub>();
        self.register_insn::<Sll>();
        self.register_insn::<Slt>();
        self.register_insn::<Sltu>();
        self.register_insn::<Xor>();
        self.register_insn::<Srl>();
        self.register_insn::<Sra>();
        self.register_insn::<Or>();
        self.register_insn::<And>();
        self.register_insn::<Mul>();
        self.register_insn::<Mulh>();
        self.register_insn::<Mulhsu>();
        self.register_insn::<Mulhu>();
        self.register_insn::<Div>();
        self.register_insn::<Divu>();
        self.register_insn::<Rem>();
        self.register_insn::<Remu>();
        self.register_insn::<Addi>();
        self.register_insn::<Slti>();
        self.register_insn::<Sltiu>();
        self.register_insn::<Xori>();
        self.register_insn::<Ori>();
        self.register_insn::<Andi>();
        self.register_insn::<Lb>();
        self.register_insn::<Lh>();
        self.register_insn::<Lw>();
        self.register_insn::<Lbu>();
        self.register_insn::<Lhu>();
        self.register_insn::<Sb>();
        self.register_insn::<Sh>();
        self.register_insn::<Sw>();
    }

    #[inline(never)]
    fn register_base_1(&mut self) {
        self.register_insn::<Lui>();
        self.register_insn::<Auipc>();
        self.register_op::<Fallthrough>();
        self.register_insn::<Cfi>();
        self.register_insn::<Invoke>();
        self.register_insn::<LandingPad>();
        self.register_asm::<Fallthrough>();
        self.register_mc::<Fallthrough>();
        self.register_insn::<J>();
        self.register_insn::<Bcond>();
        self.register_insn::<Jal>();
        self.register_insn::<Jalr>();
        self.register_insn::<Jr>();
        self.register_insn::<Call>();
        self.register_insn::<Tail>();
        self.register_insn::<Ecall>();
        self.register_insn::<Ebreak>();
        self.register_insn::<Fence>();
        self.register_insn::<FenceI>();
        self.register_insn::<LrW>();
        self.register_insn::<ScW>();
        self.register_insn::<AmoswapW>();
        self.register_insn::<AmoaddW>();
        self.register_insn::<AmoxorW>();
        self.register_insn::<AmoandW>();
        self.register_insn::<AmoorW>();
        self.register_insn::<AmominW>();
        self.register_insn::<AmomaxW>();
        self.register_insn::<AmominuW>();
        self.register_insn::<AmomaxuW>();
        self.register_insn::<Flw>();
        self.register_insn::<Fld>();
        self.register_insn::<Fsw>();
        self.register_insn::<Fsd>();
    }

    #[inline(never)]
    fn register_base_2(&mut self) {
        self.register_insn::<FaddS>();
        self.register_insn::<FsubS>();
        self.register_insn::<FmulS>();
        self.register_insn::<FdivS>();
        self.register_insn::<FsqrtS>();
        self.register_insn::<FsgnjS>();
        self.register_insn::<FsgnjnS>();
        self.register_insn::<FsgnjxS>();
        self.register_insn::<FminS>();
        self.register_insn::<FmaxS>();
        self.register_insn::<FeqS>();
        self.register_insn::<FltS>();
        self.register_insn::<FleS>();
        self.register_insn::<FclassS>();
        self.register_insn::<FmvXW>();
        self.register_insn::<FmvWX>();
        self.register_insn::<FcvtWS>();
        self.register_insn::<FcvtSW>();
        self.register_insn::<FcvtWuS>();
        self.register_insn::<FcvtSWu>();
        self.register_insn::<FmaddS>();
        self.register_insn::<FmsubS>();
        self.register_insn::<FnmsubS>();
        self.register_insn::<FnmaddS>();
        self.register_insn::<FaddD>();
        self.register_insn::<FsubD>();
        self.register_insn::<FmulD>();
        self.register_insn::<FdivD>();
        self.register_insn::<FsqrtD>();
        self.register_insn::<FsgnjD>();
        self.register_insn::<FsgnjnD>();
        self.register_insn::<FsgnjxD>();
    }

    #[inline(never)]
    fn register_base_3(&mut self) {
        self.register_insn::<FminD>();
        self.register_insn::<FmaxD>();
        self.register_insn::<FeqD>();
        self.register_insn::<FltD>();
        self.register_insn::<FleD>();
        self.register_insn::<FclassD>();
        self.register_insn::<FcvtWD>();
        self.register_insn::<FcvtDW>();
        self.register_insn::<FcvtWuD>();
        self.register_insn::<FcvtDWu>();
        self.register_insn::<FmaddD>();
        self.register_insn::<FmsubD>();
        self.register_insn::<FnmsubD>();
        self.register_insn::<FnmaddD>();
        self.register_insn::<FcvtSD>();
        self.register_insn::<FcvtDS>();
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
        self.register_insn::<FminmS>();
        self.register_insn::<FmaxmS>();
        self.register_insn::<FroundS>();
        self.register_insn::<FroundnxS>();
        self.register_insn::<FleqS>();
        self.register_insn::<FltqS>();
        self.register_insn::<FliS>();
        self.register_insn::<FminmD>();
        self.register_insn::<FmaxmD>();
        self.register_insn::<FroundD>();
        self.register_insn::<FroundnxD>();
        self.register_insn::<FleqD>();
        self.register_insn::<FltqD>();
        self.register_insn::<FliD>();
        self.register_insn::<FcvtmodWD>();
        X::zfa(self);
        self
    }

    /// 注册 Zfa 扩展里半精度的 op（`fli.h` …；同 LLVM，须同时有 Zfh）
    pub fn register_zfa_h(&mut self) -> &mut Self {
        self.register_insn::<FminmH>();
        self.register_insn::<FmaxmH>();
        self.register_insn::<FroundH>();
        self.register_insn::<FroundnxH>();
        self.register_insn::<FleqH>();
        self.register_insn::<FltqH>();
        self.register_insn::<FliH>();
        self
    }

    /// 注册 Zicond 扩展（条件置零）的 op（RV32 / RV64 相同）
    pub fn register_zicond(&mut self) -> &mut Self {
        self.register_insn::<CzeroEqz>();
        self.register_insn::<CzeroNez>();
        self
    }
}

impl<X: Xlen> Dialect for Riscv<X> {
    const NAMESPACE: &str = "riscv";

    fn declare(ctx: &mut mlircontext::Context) {
        [reg::X, reg::F, reg::FRM].into_iter().for_each(|name| ctx.declare_type(name, crate::reg::RegType::SYNTAX));
    }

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

/// 预实例化：常用位宽（RV64 / RV32）的基本集与各扩展的登记在本 crate 单态化一次。调试构建共享泛型实例（release 缺省不共享，开关 `-Zshare-generics` 只有 nightly 认）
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
        d.register_insn::<Csrrw>();
        d.register_insn::<Csrrs>();
        d.register_insn::<Csrrc>();
        d.register_insn::<Csrrwi>();
        d.register_insn::<Csrrsi>();
        d.register_insn::<Csrrci>();
        d.register_insn::<Addw>();
        d.register_insn::<Subw>();
        d.register_insn::<Sllw>();
        d.register_insn::<Srlw>();
        d.register_insn::<Sraw>();
        d.register_insn::<Mulw>();
        d.register_insn::<Divw>();
        d.register_insn::<Divuw>();
        d.register_insn::<Remw>();
        d.register_insn::<Remuw>();
        d.register_insn::<Addiw>();
        d.register_insn::<Slli>();
        d.register_insn::<Srli>();
        d.register_insn::<Srai>();
        d.register_insn::<Slliw>();
        d.register_insn::<Srliw>();
        d.register_insn::<Sraiw>();
        d.register_insn::<Ld>();
        d.register_insn::<Lwu>();
        d.register_insn::<Sd>();
        d.register_insn::<LrD>();
        d.register_insn::<ScD>();
        d.register_insn::<AmoswapD>();
        d.register_insn::<AmoaddD>();
        d.register_insn::<AmoxorD>();
        d.register_insn::<AmoandD>();
        d.register_insn::<AmoorD>();
        d.register_insn::<AmominD>();
        d.register_insn::<AmomaxD>();
        d.register_insn::<AmominuD>();
        d.register_insn::<AmomaxuD>();
        d.register_insn::<FcvtLS>();
        d.register_insn::<FcvtSL>();
        d.register_insn::<FcvtLuS>();
        d.register_insn::<FcvtSLu>();
        d.register_insn::<FmvXD>();
        d.register_insn::<FmvDX>();
        d.register_insn::<FcvtLD>();
        d.register_insn::<FcvtDL>();
        d.register_insn::<FcvtLuD>();
        d.register_insn::<FcvtDLu>();
    }

    /// 注册 C 扩展（压缩指令，RV64）的 op：注册后汇编 `c.xxx` 与 16 位机器码可读，基础 op 编得成压缩形式的就编成 16 位
    fn c(d: &mut Riscv<Self>) {
        d.register_insn::<CJ>();
        d.register_insn::<CBcond>();
        d.register_insn::<CAddi4spn>();
        d.register_insn::<CFld>();
        d.register_insn::<CLw>();
        d.register_insn::<CLd>();
        d.register_insn::<CFsd>();
        d.register_insn::<CSw>();
        d.register_insn::<CSd>();
        d.register_insn::<CNop>();
        d.register_insn::<CAddi>();
        d.register_insn::<CAddiw>();
        d.register_insn::<CLi>();
        d.register_insn::<CAddi16sp>();
        d.register_insn::<CLui>();
        d.register_insn::<CSrli>();
        d.register_insn::<CSrai>();
        d.register_insn::<CAndi>();
        d.register_insn::<CSub>();
        d.register_insn::<CXor>();
        d.register_insn::<COr>();
        d.register_insn::<CAnd>();
        d.register_insn::<CSubw>();
        d.register_insn::<CAddw>();
        d.register_insn::<CSlli>();
        d.register_insn::<CFldsp>();
        d.register_insn::<CLwsp>();
        d.register_insn::<CLdsp>();
        d.register_insn::<CJr>();
        d.register_insn::<CMv>();
        d.register_insn::<CEbreak>();
        d.register_insn::<CJalr>();
        d.register_insn::<CAdd>();
        d.register_insn::<CFsdsp>();
        d.register_insn::<CSwsp>();
        d.register_insn::<CSdsp>();
    }

    /// 注册 Zba 扩展（地址计算，RV64）的 op
    fn zba(d: &mut Riscv<Self>) {
        d.register_insn::<AddUw>();
        d.register_insn::<Sh1add>();
        d.register_insn::<Sh2add>();
        d.register_insn::<Sh3add>();
        d.register_insn::<Sh1addUw>();
        d.register_insn::<Sh2addUw>();
        d.register_insn::<Sh3addUw>();
        d.register_insn::<SlliUw>();
    }

    /// 注册 Zbb 扩展（基本位操作，RV64）的 op
    fn zbb(d: &mut Riscv<Self>) {
        d.register_insn::<Andn>();
        d.register_insn::<Orn>();
        d.register_insn::<Xnor>();
        d.register_insn::<Clz>();
        d.register_insn::<Clzw>();
        d.register_insn::<Ctz>();
        d.register_insn::<Ctzw>();
        d.register_insn::<Cpop>();
        d.register_insn::<Cpopw>();
        d.register_insn::<Max>();
        d.register_insn::<Maxu>();
        d.register_insn::<Min>();
        d.register_insn::<Minu>();
        d.register_insn::<SextB>();
        d.register_insn::<SextH>();
        d.register_insn::<ZextH>();
        d.register_insn::<Rol>();
        d.register_insn::<Rolw>();
        d.register_insn::<Ror>();
        d.register_insn::<Rorw>();
        d.register_insn::<Rori>();
        d.register_insn::<Roriw>();
        d.register_insn::<OrcB>();
        d.register_insn::<Rev8>();
    }

    /// 注册 Zbs 扩展（单个位操作，RV64）的 op
    fn zbs(d: &mut Riscv<Self>) {
        d.register_insn::<Bclr>();
        d.register_insn::<Bext>();
        d.register_insn::<Binv>();
        d.register_insn::<Bset>();
        d.register_insn::<Bclri>();
        d.register_insn::<Bexti>();
        d.register_insn::<Binvi>();
        d.register_insn::<Bseti>();
    }

    /// 注册 Zfh 扩展（半精度浮点，RV64）的 op
    fn zfh(d: &mut Riscv<Self>) {
        d.register_insn::<Flh>();
        d.register_insn::<Fsh>();
        d.register_insn::<FaddH>();
        d.register_insn::<FsubH>();
        d.register_insn::<FmulH>();
        d.register_insn::<FdivH>();
        d.register_insn::<FsqrtH>();
        d.register_insn::<FsgnjH>();
        d.register_insn::<FsgnjnH>();
        d.register_insn::<FsgnjxH>();
        d.register_insn::<FminH>();
        d.register_insn::<FmaxH>();
        d.register_insn::<FeqH>();
        d.register_insn::<FltH>();
        d.register_insn::<FleH>();
        d.register_insn::<FclassH>();
        d.register_insn::<FcvtWH>();
        d.register_insn::<FcvtWuH>();
        d.register_insn::<FcvtLH>();
        d.register_insn::<FcvtLuH>();
        d.register_insn::<FmaddH>();
        d.register_insn::<FmsubH>();
        d.register_insn::<FnmsubH>();
        d.register_insn::<FnmaddH>();
        d.register_insn::<FcvtHW>();
        d.register_insn::<FcvtHWu>();
        d.register_insn::<FcvtHL>();
        d.register_insn::<FcvtHLu>();
        d.register_insn::<FmvXH>();
        d.register_insn::<FmvHX>();
        d.register_insn::<FcvtDH>();
        d.register_insn::<FcvtSH>();
        d.register_insn::<FcvtHD>();
        d.register_insn::<FcvtHS>();
    }

    /// 注册 Q 扩展（四精度浮点，RV64）的 op
    fn q(d: &mut Riscv<Self>) {
        d.register_insn::<FaddQ>();
        d.register_insn::<FsubQ>();
        d.register_insn::<FmulQ>();
        d.register_insn::<FdivQ>();
        d.register_insn::<FsqrtQ>();
        d.register_insn::<FsgnjQ>();
        d.register_insn::<FsgnjnQ>();
        d.register_insn::<FsgnjxQ>();
        d.register_insn::<FminQ>();
        d.register_insn::<FmaxQ>();
        d.register_insn::<FeqQ>();
        d.register_insn::<FltQ>();
        d.register_insn::<FleQ>();
        d.register_insn::<FclassQ>();
        d.register_insn::<FcvtWQ>();
        d.register_insn::<FcvtWuQ>();
        d.register_insn::<FcvtLQ>();
        d.register_insn::<FcvtLuQ>();
        d.register_insn::<FmaddQ>();
        d.register_insn::<FmsubQ>();
        d.register_insn::<FnmsubQ>();
        d.register_insn::<FnmaddQ>();
        d.register_insn::<FcvtQW>();
        d.register_insn::<FcvtQWu>();
        d.register_insn::<FcvtQL>();
        d.register_insn::<FcvtQLu>();
        d.register_insn::<FcvtSQ>();
        d.register_insn::<FcvtDQ>();
        d.register_insn::<FcvtQS>();
        d.register_insn::<FcvtQD>();
        d.register_insn::<Flq>();
        d.register_insn::<Fsq>();
    }

    /// 注册 Zfa 扩展里四精度的 op（`fli.q` …，另有 RV64 独有的 `fmvh.x.q`、`fmvp.q.x`；须有 Q）
    fn zfa_q(d: &mut Riscv<Self>) {
        d.register_insn::<FminmQ>();
        d.register_insn::<FmaxmQ>();
        d.register_insn::<FroundQ>();
        d.register_insn::<FroundnxQ>();
        d.register_insn::<FleqQ>();
        d.register_insn::<FltqQ>();
        d.register_insn::<FliQ>();
        d.register_insn::<FmvhXQ>();
        d.register_insn::<FmvpQX>();
    }

    fn zfa(_d: &mut Riscv<Self>) {}
}

impl mlircontext::BitWide for Rv32 {
    const BITS: u32 = 32;
}

impl Xlen for Rv32 {
    fn base(d: &mut Riscv<Self>) {
        d.register_insn::<CsrrwRv32>();
        d.register_insn::<CsrrsRv32>();
        d.register_insn::<CsrrcRv32>();
        d.register_insn::<CsrrwiRv32>();
        d.register_insn::<CsrrsiRv32>();
        d.register_insn::<CsrrciRv32>();
        d.register_insn::<SlliRv32>();
        d.register_insn::<SrliRv32>();
        d.register_insn::<SraiRv32>();
    }

    /// 注册 C 扩展（压缩指令，RV32）的 op：没有 `c.addiw` / `c.ld` … ，有 `c.jal`、`c.flw` …；移位量 5 位
    fn c(d: &mut Riscv<Self>) {
        d.register_insn::<CJ>();
        d.register_insn::<CBcond>();
        d.register_insn::<CAddi4spn>();
        d.register_insn::<CFld>();
        d.register_insn::<CLw>();
        d.register_insn::<CFlw>();
        d.register_insn::<CFsd>();
        d.register_insn::<CSw>();
        d.register_insn::<CFsw>();
        d.register_insn::<CNop>();
        d.register_insn::<CAddi>();
        d.register_insn::<CJal>();
        d.register_insn::<CLi>();
        d.register_insn::<CAddi16sp>();
        d.register_insn::<CLui>();
        d.register_insn::<CSrliRv32>();
        d.register_insn::<CSraiRv32>();
        d.register_insn::<CAndi>();
        d.register_insn::<CSub>();
        d.register_insn::<CXor>();
        d.register_insn::<COr>();
        d.register_insn::<CAnd>();
        d.register_insn::<CSlliRv32>();
        d.register_insn::<CFldsp>();
        d.register_insn::<CLwsp>();
        d.register_insn::<CFlwsp>();
        d.register_insn::<CJr>();
        d.register_insn::<CMv>();
        d.register_insn::<CEbreak>();
        d.register_insn::<CJalr>();
        d.register_insn::<CAdd>();
        d.register_insn::<CFsdsp>();
        d.register_insn::<CSwsp>();
        d.register_insn::<CFswsp>();
    }

    /// 注册 Zba 扩展（地址计算，RV32：只有 `sh1add` … ）的 op
    fn zba(d: &mut Riscv<Self>) {
        d.register_insn::<Sh1add>();
        d.register_insn::<Sh2add>();
        d.register_insn::<Sh3add>();
    }

    /// 注册 Zbb 扩展（基本位操作，RV32：没有 `*w`，`rev8` / `zext.h` / `rori` 编码不同）的 op
    fn zbb(d: &mut Riscv<Self>) {
        d.register_insn::<Andn>();
        d.register_insn::<Orn>();
        d.register_insn::<Xnor>();
        d.register_insn::<Clz>();
        d.register_insn::<Ctz>();
        d.register_insn::<Cpop>();
        d.register_insn::<Max>();
        d.register_insn::<Maxu>();
        d.register_insn::<Min>();
        d.register_insn::<Minu>();
        d.register_insn::<SextB>();
        d.register_insn::<SextH>();
        d.register_insn::<ZextHRv32>();
        d.register_insn::<Rol>();
        d.register_insn::<Ror>();
        d.register_insn::<RoriRv32>();
        d.register_insn::<OrcB>();
        d.register_insn::<Rev8Rv32>();
    }

    /// 注册 Zbs 扩展（单个位操作，RV32：立即数形式的位号 5 位）的 op
    fn zbs(d: &mut Riscv<Self>) {
        d.register_insn::<Bclr>();
        d.register_insn::<Bext>();
        d.register_insn::<Binv>();
        d.register_insn::<Bset>();
        d.register_insn::<BclriRv32>();
        d.register_insn::<BextiRv32>();
        d.register_insn::<BinviRv32>();
        d.register_insn::<BsetiRv32>();
    }

    /// 注册 Zfh 扩展（半精度浮点，RV32：没有 `fcvt.l.h` / `fcvt.h.l` …）的 op
    fn zfh(d: &mut Riscv<Self>) {
        d.register_insn::<Flh>();
        d.register_insn::<Fsh>();
        d.register_insn::<FaddH>();
        d.register_insn::<FsubH>();
        d.register_insn::<FmulH>();
        d.register_insn::<FdivH>();
        d.register_insn::<FsqrtH>();
        d.register_insn::<FsgnjH>();
        d.register_insn::<FsgnjnH>();
        d.register_insn::<FsgnjxH>();
        d.register_insn::<FminH>();
        d.register_insn::<FmaxH>();
        d.register_insn::<FeqH>();
        d.register_insn::<FltH>();
        d.register_insn::<FleH>();
        d.register_insn::<FclassH>();
        d.register_insn::<FcvtWH>();
        d.register_insn::<FcvtWuH>();
        d.register_insn::<FmaddH>();
        d.register_insn::<FmsubH>();
        d.register_insn::<FnmsubH>();
        d.register_insn::<FnmaddH>();
        d.register_insn::<FcvtHW>();
        d.register_insn::<FcvtHWu>();
        d.register_insn::<FmvXH>();
        d.register_insn::<FmvHX>();
        d.register_insn::<FcvtDH>();
        d.register_insn::<FcvtSH>();
        d.register_insn::<FcvtHD>();
        d.register_insn::<FcvtHS>();
    }

    /// 注册 Q 扩展（四精度浮点，RV32：没有 `fcvt.l.q` / `fcvt.q.l` …）的 op
    fn q(d: &mut Riscv<Self>) {
        d.register_insn::<FaddQ>();
        d.register_insn::<FsubQ>();
        d.register_insn::<FmulQ>();
        d.register_insn::<FdivQ>();
        d.register_insn::<FsqrtQ>();
        d.register_insn::<FsgnjQ>();
        d.register_insn::<FsgnjnQ>();
        d.register_insn::<FsgnjxQ>();
        d.register_insn::<FminQ>();
        d.register_insn::<FmaxQ>();
        d.register_insn::<FeqQ>();
        d.register_insn::<FltQ>();
        d.register_insn::<FleQ>();
        d.register_insn::<FclassQ>();
        d.register_insn::<FcvtWQ>();
        d.register_insn::<FcvtWuQ>();
        d.register_insn::<FmaddQ>();
        d.register_insn::<FmsubQ>();
        d.register_insn::<FnmsubQ>();
        d.register_insn::<FnmaddQ>();
        d.register_insn::<FcvtQW>();
        d.register_insn::<FcvtQWu>();
        d.register_insn::<FcvtSQ>();
        d.register_insn::<FcvtDQ>();
        d.register_insn::<FcvtQS>();
        d.register_insn::<FcvtQD>();
        d.register_insn::<Flq>();
        d.register_insn::<Fsq>();
    }

    /// 注册 Zfa 扩展里四精度的 op（RV32：没有 `fmvh.x.q`、`fmvp.q.x`；须有 Q）
    fn zfa_q(d: &mut Riscv<Self>) {
        d.register_insn::<FminmQ>();
        d.register_insn::<FmaxmQ>();
        d.register_insn::<FroundQ>();
        d.register_insn::<FroundnxQ>();
        d.register_insn::<FleqQ>();
        d.register_insn::<FltqQ>();
        d.register_insn::<FliQ>();
    }

    fn zfa(d: &mut Riscv<Self>) {
        d.register_insn::<FmvhXD>();
        d.register_insn::<FmvpDX>();
    }
}
