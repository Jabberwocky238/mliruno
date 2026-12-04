//! MIPS64r2 machine code (n64, little-endian, the FPU's 64-bit mode) from legalized LLVM IR (`lir`), as
//! LLVM's fast instruction selector does (from `O1` its integers in registers): the patterns are `isel.gen.rs` (`scripts/isel.py`,
//! from LLVM's `Mips` TableGen), the rest MIPS32's `lower.rs`.

#[path = "../mips32/encode.rs"]
#[allow(clippy::duplicate_mod, reason = "MIPS32's encoder and lowering, compiled again against MIPS64's `isa` and tables")]
mod encode;
#[path = "isel.gen.rs"]
#[allow(clippy::upper_case_acronyms, clippy::enum_variant_names, reason = "the names are LLVM's (opcodes, registers, classes), as its TableGen spells them")]
mod isel;
#[path = "../mips32/lower.rs"]
#[allow(clippy::duplicate_mod, reason = "MIPS32's encoder and lowering, compiled again against MIPS64's `isa` and tables")]
mod lower;

use alloc::string::String;
use alloc::vec::Vec;

use super::lir::Function;
use super::machine::{Ops, Optimism};
use super::{Emit, MachineCode};
use crate::ir::Error;

/// MIPS64r2 code (n64, little-endian), LLVM's fast selector, its integers in registers from `O1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mips64Emit {
    pub optimism: Optimism,
}

impl Emit for Mips64Emit {
    fn emit<X: moremath::Executor + Sync>(&self, fs: &[Function], x: &X) -> Result<Vec<MachineCode>, Error> {
        Ops::codes(fs, x, &|f| lower::code(f, self.optimism))
    }
}

impl Mips64Emit {
    /// Every instruction the selector emits, each encoded once with sample operands: the LLVM
    /// instruction a disassembler should read back and the bytes.
    pub fn encodings() -> Vec<(String, Vec<u8>)> {
        lower::encodings()
    }
}

/// The instructions and convention `lower.rs` uses, MIPS64's: the word's instructions are the
/// 64-bit ones.
mod isa {
    use super::isel::{Class, Opcode};
    use crate::codegen::machine::Mvt;

    pub const NAME: &str = "mips64";
    pub const PTR: Mvt = Mvt::I64;
    pub const WORD: i32 = 8;
    pub const N64: bool = true;
    pub const GPR: Class = Class::GPR64;
    pub const F32: Class = Class::FGR32;
    pub const F64: Class = Class::FGR64;
    pub const FCC: Class = Class::FCC;
    pub const ADDIU: Opcode = Opcode::DADDiu;
    pub const ADDU: Opcode = Opcode::DADDu;
    pub const ORI: Opcode = Opcode::ORi64;
    pub const LUI: Opcode = Opcode::LUi64;
    pub const ANDI: Opcode = Opcode::ANDi64;
    pub const XOR: Opcode = Opcode::XOR64;
    pub const XORI: Opcode = Opcode::XORi64;
    pub const SLT: Opcode = Opcode::SLT64;
    pub const SLTU: Opcode = Opcode::SLTu64;
    pub const SLTIU: Opcode = Opcode::SLTiu64;
    /// Left, logical right, arithmetic right by an immediate: below 32, and past it.
    pub const SHIFTS: [(Opcode, Opcode); 3] = [(Opcode::DSLL, Opcode::DSLL32), (Opcode::DSRL, Opcode::DSRL32), (Opcode::DSRA, Opcode::DSRA32)];
    pub const SHIFTV: [Opcode; 3] = [Opcode::DSLLV, Opcode::DSRLV, Opcode::DSRAV];
    pub const SHIFTV32: [Opcode; 3] = [Opcode::SLLV, Opcode::SRLV, Opcode::SRAV];
    pub const LB: Opcode = Opcode::LB64;
    pub const LBU: Opcode = Opcode::LBu64;
    pub const LH: Opcode = Opcode::LH64;
    pub const LHU: Opcode = Opcode::LHu64;
    pub const LW: Opcode = Opcode::LW64;
    pub const LWU: Opcode = Opcode::LWu;
    /// The word's load and store.
    pub const LD: Opcode = Opcode::LD;
    pub const SB: Opcode = Opcode::SB64;
    pub const SH: Opcode = Opcode::SH64;
    pub const SW: Opcode = Opcode::SW64;
    pub const SD: Opcode = Opcode::SD;
    pub const FMOV_D: Opcode = Opcode::FMOV_D64;
    /// The FPU registers floats live in from `O3` (n64: `$f24`..`$f31` kept by a call; `$f12`..`$f19` the arguments): those a call keeps, and those it
    /// may clobber that are none of the lowering's (`$f0`..`$f5`) nor an argument's.
    pub const FKEPT: &[u32] = &[24, 25, 26, 27, 28, 29, 30, 31];
    pub const FCLOBBERED: &[u32] = &[6, 7, 8, 9, 10, 11, 20, 21, 22, 23];
    pub const LDC1: Opcode = Opcode::LDC164;
    pub const SDC1: Opcode = Opcode::SDC164;
    pub const MULT: Opcode = Opcode::DMULT;
    pub const MFLO: Opcode = Opcode::MFLO64;
    pub const MFHI: Opcode = Opcode::MFHI64;
    pub const SDIV: Opcode = Opcode::DSDIV;
    pub const UDIV: Opcode = Opcode::DUDIV;
    pub const MOVN: Opcode = Opcode::MOVN_I64_I64;
    pub const MOVF: Opcode = Opcode::MOVF_I64;
    pub const MOVT: Opcode = Opcode::MOVT_I64;
    /// `c.cond.s`: f, un, eq, ueq, olt, ult, ole, ule.
    pub const C_S: [Opcode; 8] = [Opcode::C_F_S, Opcode::C_UN_S, Opcode::C_EQ_S, Opcode::C_UEQ_S, Opcode::C_OLT_S, Opcode::C_ULT_S, Opcode::C_OLE_S, Opcode::C_ULE_S];
    pub const C_D: [Opcode; 8] = [Opcode::C_F_D64, Opcode::C_UN_D64, Opcode::C_EQ_D64, Opcode::C_UEQ_D64, Opcode::C_OLT_D64, Opcode::C_ULT_D64, Opcode::C_OLE_D64, Opcode::C_ULE_D64];
    /// An integer doubleword to and from a float register, converted from and to it.
    pub const MTC1: Opcode = Opcode::DMTC1;
    pub const MFC1: Opcode = Opcode::DMFC1;
    pub const CVT_S: Opcode = Opcode::CVT_S_L;
    pub const CVT_D: Opcode = Opcode::CVT_D64_L;
    pub const TRUNC_S: Opcode = Opcode::TRUNC_L_S;
    pub const TRUNC_D: Opcode = Opcode::TRUNC_L_D64;
    /// `or`, `subu` (`dsubu`); a float to a double and back; add and subtract of each format.
    pub const AND: Opcode = Opcode::AND64;
    pub const OR: Opcode = Opcode::OR64;
    pub const SUBU: Opcode = Opcode::DSUBu;
    pub const CVT_DS: Opcode = Opcode::CVT_D64_S;
    pub const CVT_SD: Opcode = Opcode::CVT_S_D64;
    pub const FADD_S: Opcode = Opcode::FADD_S;
    pub const FADD_D: Opcode = Opcode::FADD_D64;
    pub const FSUB_S: Opcode = Opcode::FSUB_S;
    pub const FSUB_D: Opcode = Opcode::FSUB_D64;
    pub const BEQ: Opcode = Opcode::BEQ64;
    pub const BNE: Opcode = Opcode::BNE64;
    pub const JR: Opcode = Opcode::JR64;
    pub const JALR: Opcode = Opcode::JALR64;
}
