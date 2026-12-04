//! MIPS32r2 machine code (o32, little-endian, the FPU's 32-bit mode) from legalized LLVM IR (`lir`), as
//! LLVM's fast instruction selector does (from `O1` its integers in registers): the patterns are `isel.gen.rs` (`scripts/isel.py`,
//! from LLVM's `Mips` TableGen), the rest `lower.rs`, shared with MIPS64. Integers wider than
//! 32 bits are not supported.

mod encode;
#[path = "isel.gen.rs"]
#[allow(clippy::upper_case_acronyms, clippy::enum_variant_names, reason = "the names are LLVM's (opcodes, registers, classes), as its TableGen spells them")]
mod isel;
mod lower;

use alloc::string::String;
use alloc::vec::Vec;

use super::lir::Function;
use super::machine::{Ops, Optimism};
use super::{Emit, MachineCode};
use crate::ir::Error;

/// MIPS32r2 code (o32, little-endian), LLVM's fast selector, its integers in registers from `O1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mips32Emit {
    pub optimism: Optimism,
}

impl Emit for Mips32Emit {
    fn emit<X: moremath::Executor + Sync>(&self, fs: &[Function], x: &X) -> Result<Vec<MachineCode>, Error> {
        Ops::codes(fs, x, &|f| lower::code(f, self.optimism))
    }
}

impl Mips32Emit {
    /// Every instruction the selector emits, each encoded once with sample operands: the LLVM
    /// instruction a disassembler should read back and the bytes.
    pub fn encodings() -> Vec<(String, Vec<u8>)> {
        lower::encodings()
    }
}

/// The instructions and convention `lower.rs` uses, MIPS32's.
mod isa {
    use super::isel::{Class, Opcode};
    use crate::codegen::machine::Mvt;

    pub const NAME: &str = "mips32";
    pub const PTR: Mvt = Mvt::I32;
    pub const WORD: i32 = 4;
    pub const N64: bool = false;
    pub const GPR: Class = Class::GPR32;
    pub const F32: Class = Class::FGR32;
    pub const F64: Class = Class::AFGR64;
    pub const FCC: Class = Class::FCC;
    pub const ADDIU: Opcode = Opcode::ADDiu;
    pub const ADDU: Opcode = Opcode::ADDu;
    pub const ORI: Opcode = Opcode::ORi;
    pub const LUI: Opcode = Opcode::LUi;
    pub const ANDI: Opcode = Opcode::ANDi;
    pub const XOR: Opcode = Opcode::XOR;
    pub const XORI: Opcode = Opcode::XORi;
    pub const SLT: Opcode = Opcode::SLT;
    pub const SLTU: Opcode = Opcode::SLTu;
    pub const SLTIU: Opcode = Opcode::SLTiu;
    /// Left, logical right, arithmetic right by an immediate: below 32, and past it.
    pub const SHIFTS: [(Opcode, Opcode); 3] = [(Opcode::SLL, Opcode::SLL), (Opcode::SRL, Opcode::SRL), (Opcode::SRA, Opcode::SRA)];
    pub const SHIFTV: [Opcode; 3] = SHIFTV32;
    pub const SHIFTV32: [Opcode; 3] = [Opcode::SLLV, Opcode::SRLV, Opcode::SRAV];
    pub const LB: Opcode = Opcode::LB;
    pub const LBU: Opcode = Opcode::LBu;
    pub const LH: Opcode = Opcode::LH;
    pub const LHU: Opcode = Opcode::LHu;
    pub const LW: Opcode = Opcode::LW;
    pub const LWU: Opcode = Opcode::LW;
    /// The word's load and store.
    pub const LD: Opcode = Opcode::LW;
    pub const SB: Opcode = Opcode::SB;
    pub const SH: Opcode = Opcode::SH;
    pub const SW: Opcode = Opcode::SW;
    pub const SD: Opcode = Opcode::SW;
    pub const FMOV_D: Opcode = Opcode::FMOV_D32;
    /// The FPU registers floats live in from `O3` (o32 with the FPU's 32-bit registers: a double in an even pair; `$f20`..`$f31` kept by a call): those a call keeps, and those it
    /// may clobber that are none of the lowering's (`$f0`..`$f5`) nor an argument's.
    pub const FKEPT: &[u32] = &[20, 22, 24, 26, 28, 30];
    pub const FCLOBBERED: &[u32] = &[6, 8, 10, 16, 18];
    pub const LDC1: Opcode = Opcode::LDC1;
    pub const SDC1: Opcode = Opcode::SDC1;
    pub const MULT: Opcode = Opcode::MULT;
    pub const MFLO: Opcode = Opcode::MFLO;
    pub const MFHI: Opcode = Opcode::MFHI;
    pub const SDIV: Opcode = Opcode::SDIV;
    pub const UDIV: Opcode = Opcode::UDIV;
    pub const MOVN: Opcode = Opcode::MOVN_I_I;
    pub const MOVF: Opcode = Opcode::MOVF_I;
    pub const MOVT: Opcode = Opcode::MOVT_I;
    /// `c.cond.s`: f, un, eq, ueq, olt, ult, ole, ule.
    pub const C_S: [Opcode; 8] = [Opcode::C_F_S, Opcode::C_UN_S, Opcode::C_EQ_S, Opcode::C_UEQ_S, Opcode::C_OLT_S, Opcode::C_ULT_S, Opcode::C_OLE_S, Opcode::C_ULE_S];
    pub const C_D: [Opcode; 8] = [Opcode::C_F_D32, Opcode::C_UN_D32, Opcode::C_EQ_D32, Opcode::C_UEQ_D32, Opcode::C_OLT_D32, Opcode::C_ULT_D32, Opcode::C_OLE_D32, Opcode::C_ULE_D32];
    /// An integer word to and from a float register, converted from and to it.
    pub const MTC1: Opcode = Opcode::MTC1;
    pub const MFC1: Opcode = Opcode::MFC1;
    pub const CVT_S: Opcode = Opcode::CVT_S_W;
    pub const CVT_D: Opcode = Opcode::CVT_D32_W;
    pub const TRUNC_S: Opcode = Opcode::TRUNC_W_S;
    pub const TRUNC_D: Opcode = Opcode::TRUNC_W_D32;
    /// `or`, `subu` (`dsubu`); a float to a double and back; add and subtract of each format.
    pub const AND: Opcode = Opcode::AND;
    pub const OR: Opcode = Opcode::OR;
    pub const SUBU: Opcode = Opcode::SUBu;
    pub const CVT_DS: Opcode = Opcode::CVT_D32_S;
    pub const CVT_SD: Opcode = Opcode::CVT_S_D32;
    pub const FADD_S: Opcode = Opcode::FADD_S;
    pub const FADD_D: Opcode = Opcode::FADD_D32;
    pub const FSUB_S: Opcode = Opcode::FSUB_S;
    pub const FSUB_D: Opcode = Opcode::FSUB_D32;
    pub const BEQ: Opcode = Opcode::BEQ;
    pub const BNE: Opcode = Opcode::BNE;
    pub const JR: Opcode = Opcode::JR;
    pub const JALR: Opcode = Opcode::JALR;
}
