//! aarch64 的浮点基本指令（[`FIsel`]）；规则在 `conversions/isel/float.rs`。
//!
//! - `fcmp` 之后按条件码取值（同 LLVM `changeFPCCToAArch64CC`）：`oeq` eq、`ogt` gt、`oge` ge、`olt` mi、`ole` ls、
//!   `ord` vc、`uno` vs、`ugt` hi、`uge` pl、`ult` lt、`ule` le、`une` ne；`one` 为 mi 或 gt、`ueq` 为 eq 或 vs（两个 `cset` 相或）。
//! - 整数转浮点 `scvtf` / `ucvtf`、浮点转整数 `fcvtzs` / `fcvtzu`（向零舍入），都用 64 位形式。
//! - 常量：位放进通用寄存器再 `fmov`（0 直接用零寄存器）；选择：`cmp c, #0` + `fcsel`。
//! - `frem` 等要调库函数的不在这里（规则不匹配）。

use mlircontext::ValueId;
use mlirformat::dialects::aarch64::{self, FpSize, Fpr, Gpr, Round};
use mlirformat::dialects::llvm::FCmpPredicate;

use crate::behaviors::{FBin, FCond, FIsel, Isel as _};
use super::emit::{Emit, XV, fv};

fn size(double: bool) -> FpSize {
    if double { FpSize::D } else { FpSize::S }
}

impl<'s, 'a> FIsel<'s, 'a> for Emit<'_, 's, 'a> {
    type Flags = ValueId;

    fn fcond(p: FCmpPredicate) -> Option<FCond> {
        let (cc, second) = match p {
            FCmpPredicate::Oeq => (0, None),
            FCmpPredicate::Ogt => (12, None),
            FCmpPredicate::Oge => (10, None),
            FCmpPredicate::Olt => (4, None),
            FCmpPredicate::Ole => (9, None),
            FCmpPredicate::One => (4, Some(12)),
            FCmpPredicate::Ord => (7, None),
            FCmpPredicate::Uno => (6, None),
            FCmpPredicate::Ueq => (0, Some(6)),
            FCmpPredicate::Ugt => (8, None),
            FCmpPredicate::Uge => (5, None),
            FCmpPredicate::Ult => (11, None),
            FCmpPredicate::Ule => (13, None),
            FCmpPredicate::Une => (1, None),
            FCmpPredicate::False | FCmpPredicate::True => return None,
        };
        Some(FCond { cc, second, swap: false, and: false })
    }

    fn fbin(&mut self, k: FBin, double: bool, rn: ValueId, rm: ValueId) -> ValueId {
        let rd = fv(size(double));
        match k {
            FBin::Add => self.v(&aarch64::Fadd { rn, rm, rd, ..Default::default() }),
            FBin::Sub => self.v(&aarch64::Fsub { rn, rm, rd, ..Default::default() }),
            FBin::Mul => self.v(&aarch64::Fmul { rn, rm, rd, ..Default::default() }),
            FBin::Div => self.v(&aarch64::Fdiv { rn, rm, rd, ..Default::default() }),
        }
    }

    fn fneg(&mut self, double: bool, rn: ValueId) -> ValueId {
        self.v(&aarch64::Fneg { rn, rd: fv(size(double)), ..Default::default() })
    }

    /// 0 直接用零寄存器
    fn fbits(&mut self, double: bool, bits: i64) -> ValueId {
        let x = if bits == 0 { self.zero() } else { self.li(bits) };
        self.gp_to_fp(double, x)
    }

    fn fcmp(&mut self, double: bool, rn: ValueId, rm: ValueId) -> ValueId {
        self.v(&aarch64::Fcmp { rn, rm, size: size(double), ..Default::default() })
    }

    fn fselect(&mut self, double: bool, c: ValueId, rn: ValueId, rm: ValueId) -> ValueId {
        let flags = self.cmp_imm(c, 0);
        self.v(&aarch64::Fcsel { rn, rm, flags, rd: fv(size(double)), cond: aarch64::Cond(1), ..Default::default() })
    }

    /// 不超过 32 位的源读 W（窄的已按约定扩展过，低 32 位就是原值；`uitofp i32` 不再先零扩展，见 `CVTF_W32`）
    fn int_to_fp(&mut self, double: bool, signed: bool, w: u32, rn: ValueId) -> ValueId {
        self.v(&aarch64::Cvtf { rn, rd: Fpr { size: size(double), num: None }, wide: w > 32, signed })
    }

    /// 不超过 32 位的结果用 W 形式（越界饱和到 32 位极值，`as i32` / `as u32` 的语义，见 `SATURATING_FCVT`）
    fn fp_to_int(&mut self, double: bool, signed: bool, w: u32, rn: ValueId) -> ValueId {
        let rd = if w <= 32 { Gpr { wide: false, num: None } } else { XV };
        self.v(&aarch64::FcvtInt { rn, rd, from: size(double), round: Round::Z, signed })
    }

    fn fp_convert(&mut self, to_double: bool, rn: ValueId) -> ValueId {
        self.v(&aarch64::Fcvt { rn, rd: Fpr { size: size(to_double), num: None }, from: size(!to_double) })
    }

    fn fp_to_gp(&mut self, double: bool, rn: ValueId) -> ValueId {
        let rd = if double { XV } else { Gpr { wide: false, num: None } };
        self.v(&aarch64::FmovToGp { rn, rd, from: size(double) })
    }

    fn gp_to_fp(&mut self, double: bool, rn: ValueId) -> ValueId {
        self.v(&aarch64::FmovToFp { rn, rd: Fpr { size: size(double), num: None }, wide: double })
    }
}
