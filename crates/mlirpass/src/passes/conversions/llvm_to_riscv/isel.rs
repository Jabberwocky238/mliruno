//! riscv 的 [`ISelTarget`]：公共选指令规则（`behaviors/select`）要的基本指令。不是 pass。
//!
//! - XLEN 是类型参数（[`riscv::Rv32`] / [`riscv::Rv64`]），给 [`ISel::XLEN`]；浮点调用约定（调库函数用）是运行时的值，
//!   放在目标 [`RiscvTarget`] 里。
//! - 值的约定同 `emit.rs`：比 XLEN 窄的整数符号扩展存放；RV64 的 `i32` 运算用 `*w`（[`crate::behaviors::HighBits::W32_SEXT`]）。
//! - 没有标志寄存器：比较先记成 [`Cmp`]（两个操作数），到 `setcc` / `select` / 条件跳转时才按条件码选
//!   `slt` / `sltu` / `seqz` / `b<cond>`；浮点比较的条件码就是谓词本身（[`FISel::fcond`]），`setcc` 时按
//!   `fcmp_value` 展开（与 `float.rs` 同一段）。

use mlirformat::Reg;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{OpId, Ty, ValueId, Attr, StaticSingleAssignment, Context};
use mlircontext::At;
use mlirformat::dialects::llvm::{FCmpPredicate, ICmpPredicate};
use mlirformat::dialects::riscv::{self, Gpr, Lo12};

use crate::passes::conversions::Cast;
use crate::behaviors::LlvmTy;
use mlirformat::dialects::riscv::{FloatAbi, RiscvPsabi};
use super::ctrl::call;
use super::emit::{Class, Emit, fits12};
use super::float::{MinMax, cvt_to_fp, cvt_to_int, fbits_value, fcmp_value, min_max_value};
use super::int::{branch_cond, select_branch, select_value};
use super::intr::{clz, ctz};
use crate::RuleRewriter;
use crate::passes::RvXlen;
use crate::behaviors::{Dest, FBin, FCond, FISel, Features, FpWidth, Full, IntForm, ISel, ISelTarget, Ret, Test, VecOp, Word};

/// riscv（XLEN 为 `X`），带浮点调用约定
pub(crate) struct RiscvTarget<X> {
    float: FloatAbi,
    _x: PhantomData<fn() -> X>,
}

impl<X> RiscvTarget<X> {
    pub(super) const fn new(float: FloatAbi) -> Self {
        Self { float, _x: PhantomData }
    }
}

impl<X> Clone for RiscvTarget<X> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<X> Copy for RiscvTarget<X> {}

impl<X: RvXlen> ISelTarget for RiscvTarget<X> {
    /// 不做向量（没有 V 扩展的选指令）
    const VECTOR_BITS: u32 = 0;

    fn vector_op(_: VecOp, _: u32, _: bool) -> bool {
        false
    }

    type E<'r, 's, 'a>
        = RvISel<'r, 's, 'a, X>
    where
        's: 'r,
        'a: 's;

    fn emit<'r, 's, 'a>(&self, rw: &'r mut RuleRewriter<'s, 'a>, at: OpId) -> RvISel<'r, 's, 'a, X>
    where
        's: 'r,
        'a: 's,
    {
        RvISel { e: Emit::<X>::new(rw, at), conv: RiscvPsabi::new(self.float), _x: PhantomData }
    }
}

/// 发射器：在被转换的 op 之前生成 riscv 指令；整数原语的形式是类型参数 `W`
pub(crate) struct RvISel<'r, 's, 'a, X, W = Full> {
    e: Emit<'r, 's, 'a, X>,
    conv: RiscvPsabi<X>,
    _x: PhantomData<fn() -> (X, W)>,
}

/// 还没定成指令的比较
#[derive(Clone, Copy)]
pub(crate) enum Cmp {
    /// 整数：左边，右边（寄存器或常量）
    Int(ValueId, Result<ValueId, i64>),
    /// 浮点（宽度）：两边
    Float(FpWidth, ValueId, ValueId),
}

/// 整数条件码里"两边对调"的位（低 3 位是 `b<cond>` 的 funct3：eq ne _ _ lt ge ltu geu）
const SWAP: u8 = 8;
/// 浮点条件码：`FLOAT + 谓词序号`（见 [`FPREDS`]）
const FLOAT: u8 = 32;
/// 浮点谓词，下标即条件码减 [`FLOAT`]
const FPREDS: [FCmpPredicate; 16] = [
    FCmpPredicate::False,
    FCmpPredicate::Oeq,
    FCmpPredicate::Ogt,
    FCmpPredicate::Oge,
    FCmpPredicate::Olt,
    FCmpPredicate::Ole,
    FCmpPredicate::One,
    FCmpPredicate::Ord,
    FCmpPredicate::Ueq,
    FCmpPredicate::Ugt,
    FCmpPredicate::Uge,
    FCmpPredicate::Ult,
    FCmpPredicate::Ule,
    FCmpPredicate::Une,
    FCmpPredicate::Uno,
    FCmpPredicate::True,
];

impl<X: RvXlen, W: IntForm> RvISel<'_, '_, '_, X, W> {
    /// 比较的右边放进寄存器（在 `at` 处；0 是 x0）
    fn rhs_at(&mut self, ctx: &Context, rhs: Result<ValueId, i64>, at: At) -> ValueId {
        match rhs {
            Ok(b) => b,
            Err(0) => self.e.zero(ctx),
            Err(k) => {
                let z = self.e.zero(ctx);
                self.e.rw.new_value(&riscv::Addi { rs1: z, imm: Lo12::Imm(k), ..Default::default() }, at)
            }
        }
    }

    /// 比较的右边放进寄存器（插在被转换的 op 前）
    fn rhs(&mut self, ctx: &Context, rhs: Result<ValueId, i64>) -> ValueId {
        match rhs {
            Ok(b) => b,
            Err(0) => self.e.zero(ctx),
            Err(k) => self.e.li(ctx, k),
        }
    }

    /// 整数比较 `a cc rhs` 的值（0 / 1）：同 `int.rs` 的 `compare`
    fn int_value(&mut self, ctx: &Context, cc: u8, a: ValueId, rhs: Result<ValueId, i64>) -> ValueId {
        let (cond, swap) = (cc & 7, cc & SWAP != 0);
        if cond <= 1 {
            let d = match rhs {
                Err(0) => a,
                Err(c) if fits12(c.wrapping_neg()) => self.e.addi(a, c.wrapping_neg()),
                Err(c) => {
                    let k = self.e.li(ctx, c);
                    self.e.xor(a, k)
                }
                Ok(b) => self.e.xor(a, b),
            };
            return if cond == 0 { self.e.seqz(d) } else { self.e.snez(ctx, d) };
        }
        let unsigned = cond >= 6;
        // `lt` 直接算；`ge` 是 `lt` 取反
        let lt = match rhs {
            Err(c) if !swap && fits12(c) => {
                if unsigned {
                    self.e.v(&riscv::Sltiu { rs1: a, imm: Lo12::Imm(c), ..Default::default() })
                } else {
                    self.e.v(&riscv::Slti { rs1: a, imm: Lo12::Imm(c), ..Default::default() })
                }
            }
            _ => {
                let b = self.rhs(ctx, rhs);
                let (x, y) = if swap { (b, a) } else { (a, b) };
                if unsigned { self.e.sltu(x, y) } else { self.e.slt(x, y) }
            }
        };
        if cond & 1 == 1 { self.e.xori(lt, 1) } else { lt }
    }

    /// 取 / 存两倍寄存器宽的一半（`off` 是 0 或一个寄存器宽）：地址是 `addi` 来的、两半的偏移都放得进 12 位时折进
    /// 访存的偏移（两半一样折，同原来 `wide.rs` 的 `address`）
    fn fold(&self, ctx: &Context, addr: ValueId, off: i32) -> (ValueId, i64) {
        let step = i64::from(X::BITS / 8);
        match self.e.rw.ssa().value(addr).defining::<riscv::Addi>() {
            Some(riscv::Addi { rs1, imm: Lo12::Imm(k), rd, .. }) if rd.num.is_none() && fits12(k + step) && super::mem::foldable_base(ctx, &self.e, rs1) => (rs1, k + i64::from(off)),
            _ => (addr, i64::from(off)),
        }
    }

    /// 32 位形式（RV64 的 `*w`）还是 XLEN 宽的
    const fn w(&self) -> bool {
        W::W32
    }
}

impl<'s, 'a, X: RvXlen, W: IntForm> FISel<'s, 'a> for RvISel<'_, 's, 'a, X, W> {
    type Flags = Cmp;

    /// 条件码就是谓词本身（[`FLOAT`] + 序号），`setcc` 时展开
    fn fcond(p: FCmpPredicate) -> Option<FCond> {
        if matches!(p, FCmpPredicate::False | FCmpPredicate::True) {
            return None;
        }
        let k = FPREDS.iter().position(|&q| q == p)? as u8;
        Some(FCond { cc: FLOAT + k, second: None, swap: false, and: false })
    }

    fn fbin(&mut self, k: FBin, fw: FpWidth, rs1: ValueId, rs2: ValueId) -> ValueId {
        let e = &mut self.e;
        match (k, fw) {
            (FBin::Add, FpWidth::F32) => e.v(&riscv::FaddS { rs1, rs2, ..Default::default() }),
            (FBin::Add, FpWidth::F64) => e.v(&riscv::FaddD { rs1, rs2, ..Default::default() }),
            (FBin::Sub, FpWidth::F32) => e.v(&riscv::FsubS { rs1, rs2, ..Default::default() }),
            (FBin::Sub, FpWidth::F64) => e.v(&riscv::FsubD { rs1, rs2, ..Default::default() }),
            (FBin::Mul, FpWidth::F32) => e.v(&riscv::FmulS { rs1, rs2, ..Default::default() }),
            (FBin::Mul, FpWidth::F64) => e.v(&riscv::FmulD { rs1, rs2, ..Default::default() }),
            (FBin::Div, FpWidth::F32) => e.v(&riscv::FdivS { rs1, rs2, ..Default::default() }),
            (FBin::Div, FpWidth::F64) => e.v(&riscv::FdivD { rs1, rs2, ..Default::default() }),
        }
    }

    /// `fneg` 即 `fsgnjn a, a`
    fn fneg(&mut self, fw: FpWidth, a: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.e.v(&riscv::FsgnjnD { rs1: a, rs2: a, ..Default::default() }),
            FpWidth::F32 => self.e.v(&riscv::FsgnjnS { rs1: a, rs2: a, ..Default::default() }),
        }
    }

    fn fsqrt(&mut self, fw: FpWidth, rs1: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.e.v(&riscv::FsqrtD { rs1, ..Default::default() }),
            FpWidth::F32 => self.e.v(&riscv::FsqrtS { rs1, ..Default::default() }),
        }
    }

    fn fminimum(&mut self, max: bool, fw: FpWidth, a: ValueId, b: ValueId) -> Option<ValueId> {
        let ctx = self.e.rw.ctx();
        Some(min_max_value(ctx, &mut self.e, fw, MinMax::Imum, max, a, b))
    }

    /// 同 `float.rs` 的常量（`fmv`；RV32 的 `f64` 经 `fcvt` 或常量池）
    fn fbits(&mut self, fw: FpWidth, bits: i64) -> ValueId {
        let ctx = self.e.rw.ctx();
        // `f32` 的位按 32 位有符号数放（`lui` + `addiw` 一类，同 `float.rs` 的 `const_bits`）
        let bits = match fw {
            FpWidth::F64 => bits,
            FpWidth::F32 => i64::from(bits as i32),
        };
        fbits_value(ctx, &mut self.e, fw, bits)
    }

    fn fcmp(&mut self, fw: FpWidth, a: ValueId, b: ValueId) -> Cmp {
        Cmp::Float(fw, a, b)
    }

    fn fselect(&mut self, fw: FpWidth, c: ValueId, t: ValueId, f: ValueId) -> ValueId {
        let ctx = self.e.rw.ctx();
        let class = match fw {
            FpWidth::F64 => Class::F64,
            FpWidth::F32 => Class::F32,
        };
        select_value(ctx, &mut self.e, class, c, t, f)
    }

    /// `w` 不到 32 位的已扩展（无符号的已零扩展，在 32 位有符号的范围里）
    fn int_to_fp(&mut self, fw: FpWidth, signed: bool, w: u32, a: ValueId) -> ValueId {
        cvt_to_fp(&mut self.e, fw, w > 32, !signed && w >= 32, a)
    }

    fn fp_to_int(&mut self, fw: FpWidth, signed: bool, w: u32, a: ValueId) -> ValueId {
        cvt_to_int(&mut self.e, fw, w == 64, !signed && w >= 32, a)
    }

    fn fp_convert(&mut self, to: FpWidth, rs1: ValueId) -> ValueId {
        match to {
            FpWidth::F64 => self.e.v(&riscv::FcvtDS { rs1, ..Default::default() }),
            FpWidth::F32 => self.e.v(&riscv::FcvtSD { rs1, ..Default::default() }),
        }
    }

    /// `fmv.x.d` / `fmv.x.w`（后者结果符号扩展）
    fn fp_to_gp(&mut self, fw: FpWidth, rs1: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.e.v(&riscv::FmvXD { rs1, ..Default::default() }),
            FpWidth::F32 => self.e.v(&riscv::FmvXW { rs1, ..Default::default() }),
        }
    }

    fn gp_to_fp(&mut self, fw: FpWidth, rs1: ValueId) -> ValueId {
        match fw {
            FpWidth::F64 => self.e.v(&riscv::FmvDX { rs1, ..Default::default() }),
            FpWidth::F32 => self.e.v(&riscv::FmvWX { rs1, ..Default::default() }),
        }
    }
}

impl<'s, 'a, X: RvXlen, W: IntForm> ISel<'s, 'a> for RvISel<'_, 's, 'a, X, W> {
    type W32<'e>
        = RvISel<'e, 's, 'a, X, Word>
    where
        Self: 'e;

    fn w32(&mut self) -> RvISel<'_, 's, 'a, X, Word> {
        RvISel { e: self.e.reborrow(), conv: self.conv, _x: PhantomData }
    }

    const XLEN: u32 = X::BITS;
    type HighBits = X::HighBits;
    /// `fcvt.{s,d}.wu` 读源的低 32 位
    const FEATURES: Features = Features { cvtf_w32: true, ..Features::NONE };
    const EQ: u8 = 0;
    const NE: u8 = 1;
    const LO: u8 = 6;

    fn rw(&mut self) -> &mut RuleRewriter<'s, 'a> {
        self.e.rw
    }

    fn ir(&self) -> &StaticSingleAssignment<'_> {
        self.e.rw.ssa()
    }

    fn replace(&mut self, op: OpId, with: &[ValueId]) {
        Cast::replace(self.e.rw, op, with);
    }

    /// 两半（见 `emit.rs` 的 `replace_pair`：物理寄存器里的半先拷到虚拟寄存器）
    fn replace_many(&mut self, op: OpId, parts: &[ValueId]) {
        let ctx = self.e.rw.ctx();
        match *parts {
            [lo, hi] => self.e.replace_pair(ctx, op, lo, hi),
            _ => Cast::replace_many(self.e.rw, op, parts),
        }
    }

    fn jump(&mut self, (dest, dest_args): Dest, fall: bool, at: At) {
        if fall {
            self.e.rw.create_at(&riscv::Fallthrough { dest, dest_args, ..Default::default() }, at);
        } else {
            self.e.rw.create_at(&riscv::J { dest, dest_args, ..Default::default() }, at);
        }
    }

    /// `b<cond> rs1, rs2`：整数比较直接用两边；浮点比较先算出 0 / 1 再 `bnez`
    fn cond_jump(&mut self, test: Test<Cmp>, negate: bool, (dest, dest_args): Dest, (fall, fall_args): Dest, at: At) {
        let ctx = self.e.rw.ctx();
        let (rs1, rs2, cond) = match test {
            Test::Flags(Cmp::Int(a, rhs), cc) => {
                let b = self.rhs_at(ctx, rhs, at);
                let (x, y) = if cc & SWAP != 0 { (b, a) } else { (a, b) };
                (x, y, cc & 7)
            }
            Test::Flags(f @ Cmp::Float(..), cc) => {
                let v = self.setcc(f, cc);
                (v, self.e.zero(ctx), 1)
            }
            // `i32` 在寄存器里是符号扩展的，整个比也一样
            Test::Nonzero(c, _) => (c, self.e.zero(ctx), 1),
            // BIT_TEST 为假：通用层不会给出
            Test::Bit(..) => unreachable!("riscv 不按一位跳转"),
        };
        // 取反：eq↔ne、lt↔ge、ltu↔geu
        let cond = if negate { cond ^ 1 } else { cond };
        self.e.rw.create_at(&riscv::Bcond { rs1, rs2, cond, dest, dest_args, fall, fall_args, ..Default::default() }, at);
    }

    /// 浮点比较先算成 0 / 1（`fcmp_value` 在被转换的 op 前出指令，拆块后那里已不是跳转所在的块）；整数比较跳转时直接比两边
    fn settle(&mut self, test: Test<Cmp>) -> Test<Cmp> {
        match test {
            Test::Flags(f @ Cmp::Float(..), cc) => Test::Nonzero(self.setcc(f, cc), false),
            t => t,
        }
    }

    /// 比较记下来，跳转时在 `at` 处放右边（见 [`ISel::cond_jump`]）
    fn cmp_at(&mut self, v: ValueId, rhs: Result<ValueId, i64>, _: At) -> Cmp {
        Cmp::Int(v, rhs)
    }

    fn to_virt(&mut self, x: ValueId) -> ValueId {
        let ctx = self.e.rw.ctx();
        match Gpr::from_type(ctx, self.e.rw.ssa().value(x).ty()) {
            Ok(g) if g.num.is_some() => self.e.mv_to(x, Gpr::default()),
            _ => x,
        }
    }

    fn width_of(ctx: &Context, t: Ty) -> Option<u32> {
        Class::of_xlen::<X>(ctx, t).and_then(Class::width)
    }


    fn layout_ty(ctx: &Context, t: Ty) -> Option<LlvmTy> {
        LlvmTy::of_xlen::<X::Ptr>(ctx, t)
    }

    /// `slli` + `add`（元素大小是 2 的幂），否则乘了再加；两倍 XLEN 宽的下标（RV32 上的 `i64`）取低半：地址只有 XLEN 位
    fn gep_index(&mut self, acc: ValueId, v: ValueId, scale: i64) -> Option<ValueId> {
        let ctx = self.e.rw.ctx();
        let e = &mut self.e;
        let x = if super::emit::wide::<X>(ctx, e.rw.ssa().value(v).ty()).is_some() { e.pair(ctx, v).map(|p| p.0) } else { e.get(ctx, v) };
        let x = x?;
        let scaled = match scale {
            1 => x,
            s if s > 0 && (s as u64).is_power_of_two() => e.slli(x, s.trailing_zeros() as u8),
            s => {
                let k = e.li(ctx, s);
                e.mul(x, k)
            }
        };
        Some(e.add(acc, scaled))
    }

    fn imm_arith(k: i64) -> bool {
        fits12(k)
    }

    fn imm_logic(k: i64) -> bool {
        fits12(k)
    }

    fn get(&mut self, v: ValueId) -> Option<ValueId> {
        let ctx = self.e.rw.ctx();
        self.e.get(ctx, v)
    }

    fn pair(&mut self, v: ValueId) -> Option<(ValueId, ValueId)> {
        let ctx = self.e.rw.ctx();
        self.e.pair(ctx, v)
    }

    fn const_wide(&self, v: ValueId) -> Option<i128> {
        let ctx = self.e.rw.ctx();
        self.e.const_wide(ctx, v)
    }

    fn const_int(&self, _: &Context, v: ValueId) -> Option<i64> {
        let ctx = self.e.rw.ctx();
        self.e.const_int(ctx, v)
    }

    /// `addi x, -d`（XLEN 宽，不是 `addiw`）
    fn minus_imm(&self, v: ValueId) -> Option<(ValueId, i64)> {
        let a = self.e.rw.ssa().value(v).defining::<riscv::Addi>()?;
        match a.imm {
            Lo12::Imm(k) if k < 0 => Some((a.rs1, -k)),
            _ => None,
        }
    }

    fn li(&mut self, k: i64) -> ValueId {
        let ctx = self.e.rw.ctx();
        self.e.li(ctx, k)
    }

    fn zero(&mut self) -> ValueId {
        let ctx = self.e.rw.ctx();
        self.e.zero(ctx)
    }

    fn add(&mut self, rs1: ValueId, rs2: ValueId) -> ValueId {
        if self.w() { self.e.v(&riscv::Addw { rs1, rs2, ..Default::default() }) } else { self.e.add(rs1, rs2) }
    }

    fn add_imm(&mut self, a: ValueId, k: i64) -> ValueId {
        let ctx = self.e.rw.ctx();
        if fits12(k) {
            return if self.w() { self.e.addiw(a, k) } else { self.e.addi(a, k) };
        }
        let b = self.e.li(ctx, k);
        self.add(a, b)
    }

    fn sub(&mut self, rs1: ValueId, rs2: ValueId) -> ValueId {
        if self.w() { self.e.v(&riscv::Subw { rs1, rs2, ..Default::default() }) } else { self.e.sub(rs1, rs2) }
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.e.and(a, b)
    }

    fn and_imm(&mut self, a: ValueId, k: u64) -> ValueId {
        let ctx = self.e.rw.ctx();
        let k = k.cast_signed();
        if fits12(k) {
            return self.e.andi(a, k);
        }
        let b = self.e.li(ctx, k);
        self.e.and(a, b)
    }

    fn or_imm(&mut self, a: ValueId, k: i64) -> ValueId {
        let ctx = self.e.rw.ctx();
        if fits12(k) {
            return self.e.v(&riscv::Ori { rs1: a, imm: Lo12::Imm(k), ..Default::default() });
        }
        let b = self.e.li(ctx, k);
        self.e.or(a, b)
    }

    fn xor_imm(&mut self, a: ValueId, k: i64) -> ValueId {
        let ctx = self.e.rw.ctx();
        if fits12(k) {
            return self.e.xori(a, k);
        }
        let b = self.e.li(ctx, k);
        self.e.xor(a, b)
    }

    fn or(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.e.or(a, b)
    }

    fn xor(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.e.xor(a, b)
    }

    fn not(&mut self, a: ValueId) -> ValueId {
        self.e.xori(a, -1)
    }

    fn neg(&mut self, a: ValueId) -> ValueId {
        let ctx = self.e.rw.ctx();
        let z = self.e.zero(ctx);
        self.sub(z, a)
    }

    fn mul(&mut self, rs1: ValueId, rs2: ValueId) -> ValueId {
        if self.w() { self.e.v(&riscv::Mulw { rs1, rs2, ..Default::default() }) } else { self.e.mul(rs1, rs2) }
    }

    fn mulhu(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.e.mulhu(a, b)
    }

    /// M 扩展的 `mulh`：有符号乘的高 XLEN 位一条（i128 有符号乘取高位不再走 `mulhu` + 交叉积修正）
    fn mulhs(&mut self, a: ValueId, b: ValueId) -> Option<ValueId> {
        Some(self.e.v(&riscv::Mulh { rs1: a, rs2: b, ..Default::default() }))
    }

    /// 没有乘加指令：`mul` + `add`
    fn mul_add(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        let m = self.mul(a, b);
        self.add(m, c)
    }

    fn divrem(&mut self, signed: bool, rem: bool, rs1: ValueId, rs2: ValueId) -> ValueId {
        let e = &mut self.e;
        match (W::W32, signed, rem) {
            (true, true, false) => e.v(&riscv::Divw { rs1, rs2, ..Default::default() }),
            (true, false, false) => e.v(&riscv::Divuw { rs1, rs2, ..Default::default() }),
            (true, true, true) => e.v(&riscv::Remw { rs1, rs2, ..Default::default() }),
            (true, false, true) => e.v(&riscv::Remuw { rs1, rs2, ..Default::default() }),
            (false, true, false) => e.v(&riscv::Div { rs1, rs2, ..Default::default() }),
            (false, false, false) => e.v(&riscv::Divu { rs1, rs2, ..Default::default() }),
            (false, true, true) => e.v(&riscv::Rem { rs1, rs2, ..Default::default() }),
            (false, false, true) => e.v(&riscv::Remu { rs1, rs2, ..Default::default() }),
        }
    }

    fn shl(&mut self, a: ValueId, n: u8) -> ValueId {
        match n {
            0 => a,
            _ if self.w() => self.e.v(&riscv::Slliw { rs1: a, shamt: mlirformat::UImm(u32::from(n)), ..Default::default() }),
            _ => self.e.slli(a, n),
        }
    }

    fn lshr(&mut self, a: ValueId, n: u8) -> ValueId {
        match n {
            0 => a,
            _ if self.w() => self.e.v(&riscv::Srliw { rs1: a, shamt: mlirformat::UImm(u32::from(n)), ..Default::default() }),
            _ => self.e.srli(a, n),
        }
    }

    fn ashr(&mut self, a: ValueId, n: u8) -> ValueId {
        match n {
            0 => a,
            _ if self.w() => self.e.v(&riscv::Sraiw { rs1: a, shamt: mlirformat::UImm(u32::from(n)), ..Default::default() }),
            _ => self.e.srai(a, n),
        }
    }

    fn shl_var(&mut self, rs1: ValueId, rs2: ValueId) -> ValueId {
        if self.w() { self.e.v(&riscv::Sllw { rs1, rs2, ..Default::default() }) } else { self.e.sll(rs1, rs2) }
    }

    fn lshr_var(&mut self, rs1: ValueId, rs2: ValueId) -> ValueId {
        if self.w() { self.e.v(&riscv::Srlw { rs1, rs2, ..Default::default() }) } else { self.e.srl(rs1, rs2) }
    }

    fn ashr_var(&mut self, rs1: ValueId, rs2: ValueId) -> ValueId {
        if self.w() { self.e.v(&riscv::Sraw { rs1, rs2, ..Default::default() }) } else { self.e.sra(rs1, rs2) }
    }

    fn sext(&mut self, a: ValueId, w: u32) -> ValueId {
        self.e.sext(a, w)
    }

    fn zext(&mut self, a: ValueId, w: u32) -> ValueId {
        self.e.zext(a, w)
    }

    fn clz(&mut self, a: ValueId) -> ValueId {
        let ctx = self.e.rw.ctx();
        clz(ctx, &mut self.e, a)
    }

    fn ctz(&mut self, a: ValueId) -> ValueId {
        let ctx = self.e.rw.ctx();
        ctz(ctx, &mut self.e, a)
    }

    /// 没有 Zbb 的 `rev8`
    fn reverse(&mut self, _: ValueId, _: bool) -> Option<ValueId> {
        None
    }

    fn cmp(&mut self, a: ValueId, b: ValueId) -> Cmp {
        Cmp::Int(a, Ok(b))
    }

    fn cmp_imm(&mut self, a: ValueId, k: i64) -> Cmp {
        Cmp::Int(a, Err(k))
    }

    fn test(&mut self, a: ValueId) -> Cmp {
        Cmp::Int(a, Err(0))
    }

    fn setcc(&mut self, flags: Cmp, cc: u8) -> ValueId {
        let ctx = self.e.rw.ctx();
        match flags {
            Cmp::Int(a, rhs) => self.int_value(ctx, cc, a, rhs),
            Cmp::Float(fw, a, b) => {
                let p = FPREDS[usize::from(cc - FLOAT)];
                fcmp_value(ctx, &mut self.e, fw, p, a, b)
            }
        }
    }

    /// 整数用短的前向分支（`b<cond>` 直接比两边，见 `int.rs` 的 `select_branch`）；浮点比较先算出 0 / 1。
    /// 选出的值是汇合块的参数，`t` / `f` 是物理寄存器时先拷进虚拟寄存器
    fn select(&mut self, flags: Cmp, cc: u8, t: ValueId, f: ValueId) -> ValueId {
        let ctx = self.e.rw.ctx();
        let (rs1, rs2, cond) = match flags {
            Cmp::Int(a, rhs) => {
                let b = self.rhs(ctx, rhs);
                let (x, y) = if cc & SWAP != 0 { (b, a) } else { (a, b) };
                (x, y, cc & 7)
            }
            Cmp::Float(..) => {
                let v = self.setcc(flags, cc);
                (v, self.e.zero(ctx), 1)
            }
        };
        // 两个值经块参数传：物理寄存器（零寄存器 x0 等）先拷进虚拟寄存器
        let (t, f) = (self.to_virt(t), self.to_virt(f));
        select_branch(&mut self.e, (rs1, rs2, cond), t, f)
    }

    fn cc(p: ICmpPredicate) -> u8 {
        let (cond, swap) = branch_cond(p, 64);
        cond | if swap { SWAP } else { 0 }
    }

    /// 取 / 存一个寄存器宽（RV64 `ld` / `sd`，RV32 `lw` / `sw`）
    type MemKind = Class;
    type Addr = (ValueId, Lo12);

    fn atomic_fence(&mut self, o: mlirformat::dialects::llvm::AtomicOrdering) {
        use mlirformat::dialects::llvm::AtomicOrdering as O;
        const R: u8 = 2;
        const W: u8 = 1;
        let (pred, succ) = match o {
            O::Acquire => (R, R | W),
            O::Release => (R | W, W),
            _ => (R | W, R | W),
        };
        self.e.op(&riscv::Fence { pred: mlirformat::UImm(pred.into()), succ: mlirformat::UImm(succ.into()), ..Default::default() });
    }

    fn rmw_supported(bin: mlirformat::dialects::llvm::AtomicBinOp) -> bool {
        use mlirformat::dialects::llvm::AtomicBinOp as B;
        matches!(bin, B::Xchg | B::Add | B::Sub | B::And | B::Nand | B::Or | B::Xor | B::Max | B::Min | B::Umax | B::Umin)
    }

    fn atomic_rmw(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicRMWOp) -> bool {
        super::atomic::atomic_rmw::<X>(&mut *self.e.rw, op, r)
    }

    fn cmpxchg(&mut self, op: OpId, r: &mlirformat::dialects::llvm::AtomicCmpXchgOp) -> bool {
        super::atomic::cmpxchg::<X>(&mut *self.e.rw, op, r)
    }

    fn mem_kind(ctx: &Context, t: Ty, _load: bool) -> Option<Class> {
        super::mem::mem_kind::<X>(ctx, t)
    }

    fn symbol_addr(&mut self, name: &str) -> ValueId {
        let name = super::emit::symbol_name(name);
        self.e.lla(&name)
    }

    /// 线程局部量的地址由 `threadlocal.address` 那条规则生成（见 tls.rs）
    fn addr_of_skip(&self, op: OpId) -> bool {
        let ssa = self.e.rw.ssa();
        let uses = ssa.value(ssa.op(op).results()[0]).uses();
        !uses.is_empty() && uses.iter().all(|u| ssa.op(u.op).is::<mlirformat::dialects::llvm::ThreadlocalAddressOp>())
    }

    fn word_kind() -> Class {
        Class::X(X::BITS)
    }

    fn addr(&mut self, p: ValueId, _k: Class) -> (ValueId, Lo12) {
        let ctx = self.e.rw.ctx();
        super::mem::address(ctx, &self.e, p)
    }

    fn addr_imm(&mut self, p: ValueId, off: i32) -> (ValueId, Lo12) {
        let ctx = self.e.rw.ctx();
        let (rs1, off) = self.fold(ctx, p, off);
        (rs1, Lo12::Imm(off))
    }

    fn load(&mut self, k: Class, a: &(ValueId, Lo12), _sext: bool) -> ValueId {
        super::mem::mem_load(&mut self.e, k, a.clone())
    }

    fn store(&mut self, k: Class, a: &(ValueId, Lo12), v: ValueId) {
        super::mem::mem_store(&mut self.e, k, a.clone(), v);
    }

    fn mem_fence(&mut self, o: Option<mlirformat::dialects::llvm::AtomicOrdering>, scope: Option<Attr>, load: bool, after: bool) {
        let ctx = self.e.rw.ctx();
        super::mem::mem_fence(ctx, &mut self.e, o, scope, load, after);
    }

    /// 实参是 llvm 值（按调用约定放进参数寄存器，见 `ctrl.rs` 的 `call`）
    fn libcall(&mut self, name: String, args: &[ValueId], rets: &[Ret]) -> Option<Vec<ValueId>> {
        let rets: Vec<Vec<Class>> = rets
            .iter()
            .map(|r| {
                alloc::vec![match r {
                    Ret::X64 => Class::X(X::BITS),
                    Ret::F32 => Class::F32,
                    Ret::F64 => Class::F64,
                }]
            })
            .collect();
        let at = self.e.at();
        call(self.e.rw, at, self.conv, Ok(name), args, args.len(), &rets)
    }
}
