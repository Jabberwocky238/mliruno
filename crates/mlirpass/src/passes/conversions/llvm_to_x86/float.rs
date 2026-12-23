//! x86-64 的浮点基本指令（SSE2 标量，[`FISel`]）；规则在 `conversions/isel/float.rs`。
//!
//! - `f32` / `f64` 都在 xmm 里，指令按类挑 `ss` / `sd`。两地址：结果与第一个源同一寄存器（寄存器分配按 `tied` 处理）。
//! - `fcmp` 用 `ucomiss` / `ucomisd`：无序时 ZF = PF = CF = 1。条件码同 LLVM：`ogt` a、`oge` ae、`olt` / `ole` 对调后 a / ae、
//!   `one` ne、`ueq` e、`ult` b、`ule` be、`ugt` / `uge` 对调后 b / be、`ord` np、`uno` p；`oeq` 为 e 且 np、`une` 为 ne 或 p（两个条件）。
//! - 取负：与符号位异或；常量：位放进通用寄存器再 `movq` / `movd`。
//! - 整数转浮点 `cvtsi2s?`（64 位源），浮点转整数 `cvtts?2si`（向零舍入，64 位结果）；无符号 `i64` 的两个方向照 LLVM 拆成有符号的转换再修正。
//!   `cvtsi2s?` 只写低位、要读目标的旧值，旧值取一个清零的 xmm。
//! - 选择：条件取负成全 0 / 全 1 的掩码，`(t & m) | (f & ~m)`。

use crate::behaviors::IntForm;
use mlircontext::ValueId;
use mlirformat::dialects::llvm::FCmpPredicate;
use mlirformat::dialects::x86::{self, Gpr, Size};

use crate::behaviors::{FBin, FCond, FISel, FpWidth, ISel as _};
use super::emit::{CC_A, CC_AE, CC_B, CC_BE, CC_E, CC_NE, CC_NP, CC_P, Emit, VV, XV};

impl<W: IntForm> Emit<'_, '_, '_, W> {
    /// 清零的 xmm
    fn fzero(&mut self) -> ValueId {
        let z = self.li(0);
        self.v(&x86::MovqRg { src1: z, dst: VV, ..Default::default() })
    }

    /// `cvtsi2s?`（64 位有符号源）。宽度要写明：源可能是零扩展出来的 32 位寄存器，按 32 位转 `u32` 的 2^31 以上得负数
    fn cvt_from(&mut self, fw: FpWidth, src2: ValueId) -> ValueId {
        let (src1, width) = (self.fzero(), Some(x86::OpWidth::W64));
        match fw {
            FpWidth::F64 => self.v(&x86::Cvtsi2sdRr { src1, src2, width, dst: VV, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::Cvtsi2ssRr { src1, src2, width, dst: VV, ..Default::default() }),
        }
    }

    /// `cvtts?2si`（向零舍入，64 位结果）
    fn cvt_to(&mut self, fw: FpWidth, src1: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.v(&x86::Cvttsd2siRr { src1, dst: XV, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::Cvttss2siRr { src1, dst: XV, ..Default::default() }),
        }
    }

    /// `ucomis? a, b`
    fn ucomis(&mut self, fw: FpWidth, src1: ValueId, src2: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.v(&x86::UcomisdRr { src1, src2, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::UcomissRr { src1, src2, ..Default::default() }),
        }
    }

    /// 按掩码 `m`（xmm，全 0 / 全 1）选：`(t & m) | (f & ~m)`
    fn blend(&mut self, m: ValueId, t: ValueId, f: ValueId) -> ValueId {
        let a = self.v(&x86::AndpsRr { src1: t, src2: m, dst: VV, ..Default::default() });
        let b = self.v(&x86::AndnpsRr { src1: m, src2: f, dst: VV, ..Default::default() });
        self.v(&x86::OrpsRr { src1: a, src2: b, dst: VV, ..Default::default() })
    }

    /// 无符号 64 位转浮点（同 LLVM）：最高位为 0 时直接转；为 1 时转 `(x >> 1) | (x & 1)` 再翻倍（低位并进去保证舍入正确）。
    /// 两个都算，按 `x` 的符号用掩码选
    fn u64_to_fp(&mut self, fw: FpWidth, x: ValueId) -> ValueId {
        let a = self.cvt_from(fw, x);
        let h = self.lshr(x, 1);
        let l = self.and_imm(x, 1);
        let h = self.or(h, l);
        let b = self.cvt_from(fw, h);
        let b = self.fbin(FBin::Add, fw, b, b);
        let m = self.ashr(x, 63);
        let m = self.v(&x86::MovqRg { src1: m, dst: VV, ..Default::default() });
        self.blend(m, b, a)
    }
}

impl<'s, 'a, W: IntForm> FISel<'s, 'a> for Emit<'_, 's, 'a, W> {
    type Flags = ValueId;

    fn fcond(p: FCmpPredicate) -> Option<FCond> {
        let (cc, second, swap) = match p {
            FCmpPredicate::Oeq => (CC_E, Some(CC_NP), false),
            FCmpPredicate::Ogt => (CC_A, None, false),
            FCmpPredicate::Oge => (CC_AE, None, false),
            FCmpPredicate::Olt => (CC_A, None, true),
            FCmpPredicate::Ole => (CC_AE, None, true),
            FCmpPredicate::One => (CC_NE, None, false),
            FCmpPredicate::Ord => (CC_NP, None, false),
            FCmpPredicate::Uno => (CC_P, None, false),
            FCmpPredicate::Ueq => (CC_E, None, false),
            FCmpPredicate::Ugt => (CC_B, None, true),
            FCmpPredicate::Uge => (CC_BE, None, true),
            FCmpPredicate::Ult => (CC_B, None, false),
            FCmpPredicate::Ule => (CC_BE, None, false),
            FCmpPredicate::Une => (CC_NE, Some(CC_P), false),
            FCmpPredicate::False | FCmpPredicate::True => return None,
        };
        Some(FCond { cc, second, swap, and: p == FCmpPredicate::Oeq })
    }

    fn fbin(&mut self, k: FBin, fw: FpWidth, src1: ValueId, src2: ValueId) -> ValueId {
        let dst = VV;
        match (k, fw) {
            (FBin::Add, FpWidth::F32) => self.v(&x86::AddssRr { src1, src2, dst, ..Default::default() }),
            (FBin::Add, FpWidth::F64) => self.v(&x86::AddsdRr { src1, src2, dst, ..Default::default() }),
            (FBin::Sub, FpWidth::F32) => self.v(&x86::SubssRr { src1, src2, dst, ..Default::default() }),
            (FBin::Sub, FpWidth::F64) => self.v(&x86::SubsdRr { src1, src2, dst, ..Default::default() }),
            (FBin::Mul, FpWidth::F32) => self.v(&x86::MulssRr { src1, src2, dst, ..Default::default() }),
            (FBin::Mul, FpWidth::F64) => self.v(&x86::MulsdRr { src1, src2, dst, ..Default::default() }),
            (FBin::Div, FpWidth::F32) => self.v(&x86::DivssRr { src1, src2, dst, ..Default::default() }),
            (FBin::Div, FpWidth::F64) => self.v(&x86::DivsdRr { src1, src2, dst, ..Default::default() }),
        }
    }

    /// 与符号位异或
    fn fneg(&mut self, fw: FpWidth, a: ValueId) -> ValueId {
        let sign = match fw {
            FpWidth::F64 => i64::MIN,
            FpWidth::F32 => 0x8000_0000,
        };
        let m = self.fbits(fw, sign);
        self.v(&x86::XorpsRr { src1: a, src2: m, dst: VV, ..Default::default() })
    }

    fn fsqrt(&mut self, fw: FpWidth, a: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.v(&x86::SqrtsdRr { src1: a, src2: a, dst: VV, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::SqrtssRr { src1: a, src2: a, dst: VV, ..Default::default() }),
        }
    }

    fn fbits(&mut self, fw: FpWidth, bits: i64) -> ValueId {
        let x = self.li(bits);
        match fw {
            FpWidth::F64 => self.v(&x86::MovqRg { src1: x, dst: VV, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::MovdRg { src1: x, dst: VV, ..Default::default() }),
        }
    }

    fn fcmp(&mut self, fw: FpWidth, a: ValueId, b: ValueId) -> ValueId {
        self.ucomis(fw, a, b)
    }

    /// 条件取负成全 0 / 全 1 的掩码再按位选
    fn fselect(&mut self, _: FpWidth, c: ValueId, t: ValueId, f: ValueId) -> ValueId {
        let m = self.neg(c);
        let m = self.v(&x86::MovqRg { src1: m, dst: VV, ..Default::default() });
        self.blend(m, t, f)
    }

    fn int_to_fp(&mut self, fw: FpWidth, signed: bool, w: u32, a: ValueId) -> ValueId {
        match (signed, w) {
            (false, 64) => self.u64_to_fp(fw, a),
            (true, 32) => {
                let a = self.sext(a, 32);
                self.cvt_from(fw, a)
            }
            _ => self.cvt_from(fw, a),
        }
    }

    /// 无符号 `i64`：≥ 2^63 的减去 2^63 再转、补回最高位（同 LLVM）；比较紧挨着 `cmov`（异或改标志）
    fn fp_to_int(&mut self, fw: FpWidth, signed: bool, w: u32, src1: ValueId) -> ValueId {
        let v = self.cvt_to(fw, src1);
        if signed || w != 64 {
            return v;
        }
        // 2^63
        let two63 = match fw {
            FpWidth::F64 => 0x43e0_0000_0000_0000,
            FpWidth::F32 => 0x5f00_0000,
        };
        let k = self.fbits(fw, two63);
        let t = self.fbin(FBin::Sub, fw, src1, k);
        let big = self.cvt_to(fw, t);
        let top = self.li(i64::MIN);
        let big = self.xor(big, top);
        let f = self.ucomis(fw, src1, k);
        self.select(f, CC_AE, big, v)
    }

    /// `cvtss2sd` / `cvtsd2ss`（目标的旧值取源本身）
    fn fp_convert(&mut self, to: FpWidth, a: ValueId) -> ValueId {
        match to {
            FpWidth::F64 => self.v(&x86::Cvtss2sdRr { src1: a, src2: a, dst: VV, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::Cvtsd2ssRr { src1: a, src2: a, dst: VV, ..Default::default() }),
        }
    }

    fn fp_to_gp(&mut self, fw: FpWidth, a: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.v(&x86::MovqGr { src1: a, dst: XV, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::MovdGr { src1: a, dst: Gpr { size: Size::D, num: None }, ..Default::default() }),
        }
    }

    fn gp_to_fp(&mut self, fw: FpWidth, a: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.v(&x86::MovqRg { src1: a, dst: VV, ..Default::default() }),
            FpWidth::F32 => self.v(&x86::MovdRg { src1: a, dst: VV, ..Default::default() }),
        }
    }
}
