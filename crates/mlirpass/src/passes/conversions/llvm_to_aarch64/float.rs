//! aarch64 的浮点基本指令（[`FISel`]）；规则在 `conversions/isel/float.rs`。
//!
//! - `fcmp` 之后按条件码取值（同 LLVM `changeFPCCToAArch64CC`）：`oeq` eq、`ogt` gt、`oge` ge、`olt` mi、`ole` ls、
//!   `ord` vc、`uno` vs、`ugt` hi、`uge` pl、`ult` lt、`ule` le、`une` ne；`one` 为 mi 或 gt、`ueq` 为 eq 或 vs（两个 `cset` 相或）。
//! - 整数转浮点 `scvtf` / `ucvtf`、浮点转整数 `fcvtzs` / `fcvtzu`（向零舍入），都用 64 位形式。
//! - 常量：位放进通用寄存器再 `fmov`（0 直接用零寄存器）；选择：`cmp c, #0` + `fcsel`。
//! - `frem` 等要调库函数的不在这里（规则不匹配）。

use mlircontext::ValueId;
use mlirformat::dialects::aarch64::{self, FpSize, Fpr, Gpr, Round};
use mlirformat::dialects::llvm::FCmpPredicate;

use crate::behaviors::{FBin, FCond, FISel, FRound, FpWidth, ISel as _};
use super::emit::{Emit, Width, XV, fv};

fn size(fw: FpWidth) -> FpSize {
    match fw {
        FpWidth::F32 => FpSize::S,
        FpWidth::F64 => FpSize::D,
    }
}

impl<'s, 'a, W: Width> FISel<'s, 'a> for Emit<'_, 's, 'a, W> {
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

    fn fbin(&mut self, k: FBin, fw: FpWidth, rn: ValueId, rm: ValueId) -> ValueId {
        let rd = fv(size(fw));
        match k {
            FBin::Add => self.v(&aarch64::Fadd { rn, rm, rd, ..Default::default() }),
            FBin::Sub => self.v(&aarch64::Fsub { rn, rm, rd, ..Default::default() }),
            FBin::Mul => self.v(&aarch64::Fmul { rn, rm, rd, ..Default::default() }),
            FBin::Div => self.v(&aarch64::Fdiv { rn, rm, rd, ..Default::default() }),
        }
    }

    fn fneg(&mut self, fw: FpWidth, rn: ValueId) -> ValueId {
        self.v(&aarch64::Fneg { rn, rd: fv(size(fw)), ..Default::default() })
    }

    fn fsqrt(&mut self, fw: FpWidth, rn: ValueId) -> ValueId {
        self.v(&aarch64::Fsqrt { rn, rd: fv(size(fw)), ..Default::default() })
    }

    fn fround(&mut self, k: FRound, fw: FpWidth, rn: ValueId) -> Option<ValueId> {
        let round = match k {
            FRound::Floor => Round::M,
            FRound::Ceil => Round::P,
            FRound::Trunc => Round::Z,
            FRound::Even => Round::N,
        };
        Some(self.v(&aarch64::Frint { rn, rd: Fpr { size: size(fw), num: None }, round, ..Default::default() }))
    }

    /// `fmin` / `fmax` 就是这个语义
    fn fminimum(&mut self, max: bool, fw: FpWidth, rn: ValueId, rm: ValueId) -> Option<ValueId> {
        let rd = fv(size(fw));
        Some(if max { self.v(&aarch64::Fmax { rn, rm, rd, ..Default::default() }) } else { self.v(&aarch64::Fmin { rn, rm, rd, ..Default::default() }) })
    }

    /// 0 直接用零寄存器；8 位浮点立即数能表示的（1.0、0.5、-2.0 一类）一条 `fmov d, #imm`（同 LLVM），不经通用寄存器
    fn fbits(&mut self, fw: FpWidth, bits: i64) -> ValueId {
        if bits != 0 {
            let v = match fw {
                FpWidth::F32 => f64::from(f32::from_bits(bits as u32)),
                FpWidth::F64 => f64::from_bits(bits as u64),
            };
            if let Some(i) = aarch64::FmovImm::of(Fpr { size: size(fw), num: None }, v) {
                return self.v(&i);
            }
        }
        let x = if bits == 0 { self.zero() } else { self.li(bits) };
        self.gp_to_fp(fw, x)
    }

    fn fcmp(&mut self, fw: FpWidth, rn: ValueId, rm: ValueId) -> ValueId {
        self.v(&aarch64::Fcmp { rn, rm, size: size(fw), ..Default::default() })
    }

    fn fselect(&mut self, fw: FpWidth, c: ValueId, rn: ValueId, rm: ValueId) -> ValueId {
        let flags = self.cmp_imm(c, 0);
        self.v(&aarch64::Fcsel { rn, rm, flags, rd: fv(size(fw)), cond: aarch64::Cond(1), ..Default::default() })
    }

    /// `fcsel` 直接读比较的标志
    fn fselect_flags(&mut self, fw: FpWidth, flags: ValueId, cc: u8, rn: ValueId, rm: ValueId) -> Option<ValueId> {
        Some(self.v(&aarch64::Fcsel { rn, rm, flags, rd: fv(size(fw)), cond: aarch64::Cond(cc), ..Default::default() }))
    }

    /// 不超过 32 位的源读 W（窄的已按约定扩展过，低 32 位就是原值；`uitofp i32` 不再先零扩展，见 `CVTF_W32`）
    fn int_to_fp(&mut self, fw: FpWidth, signed: bool, w: u32, rn: ValueId) -> ValueId {
        self.v(&aarch64::Cvtf { rn, rd: Fpr { size: size(fw), num: None }, wide: w > 32, signed, ..Default::default() })
    }

    /// 不超过 32 位的结果用 W 形式（越界饱和到 32 位极值，`as i32` / `as u32` 的语义，见 `SATURATING_FCVT`）
    fn fp_to_int(&mut self, fw: FpWidth, signed: bool, w: u32, rn: ValueId) -> ValueId {
        let rd = if w <= 32 { Gpr { wide: false, num: None } } else { XV };
        self.v(&aarch64::FcvtInt { rn, rd, from: size(fw), round: Round::Z, signed, ..Default::default() })
    }

    fn fp_convert(&mut self, to: FpWidth, rn: ValueId) -> ValueId {
        self.v(&aarch64::Fcvt { rn, rd: Fpr { size: size(to), num: None }, from: size(to.other()), ..Default::default() })
    }

    fn fp_to_gp(&mut self, fw: FpWidth, rn: ValueId) -> ValueId {
        let rd = match fw {
            FpWidth::F64 => XV,
            FpWidth::F32 => Gpr { wide: false, num: None },
        };
        self.v(&aarch64::FmovToGp { rn, rd, from: size(fw), ..Default::default() })
    }

    fn gp_to_fp(&mut self, fw: FpWidth, rn: ValueId) -> ValueId {
        self.v(&aarch64::FmovToFp { rn, rd: Fpr { size: size(fw), num: None }, wide: fw == FpWidth::F64, ..Default::default() })
    }
}
