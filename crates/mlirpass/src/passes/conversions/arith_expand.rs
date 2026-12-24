//! `ArithExpandOps`：把 arith 里没有直接对应指令的 op 展开成更基本的 arith op（MLIR 的 `-arith-expand`，`ExpandOps.cpp`）。
//!
//! - 总是展开：`ceildivsi` / `ceildivui` / `floordivsi`、整数 `max*` / `min*`、浮点 `maximumf` / `minimumf` / `maxnumf` /
//!   `minnumf`、`scaling_extf` / `scaling_truncf`；
//! - 按选项：`include-bf16`（bf16 ↔ f32 的 `extf` / `truncf` 用移位实现）、`include-f8e8m0`、`include-f4e2m1`、
//!   `include-flush-denormals`（`flush_denormals` 按位清掉非规格数的尾数）。
//!
//! 同上游是部分转换（arith 合法，只动上面这些 op；新建的这些 op 接着展开），不顺带折叠。

use functable::MultiThreadExecutor;
use mlircontext::{ApFloat, ApInt, Attribute, Const, FloatKind, IntoStatic, OpId, Scalar, Type, ValueId};
use mlirformat::dialects::arith::{self, CmpFPredicate, CmpIPredicate};
use mlirformat::{FastMathFlags, SsaCfg};

use super::Lowering;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// arith 的展开
pub struct ArithExpand {
    lowering: Lowering,
    options: ExpandOptions,
}

impl Default for ArithExpand {
    fn default() -> Self {
        Self::new(ExpandOptions::default())
    }
}

/// `-arith-expand` 的选项（缺省都关）
#[derive(Clone, Copy, Default)]
pub struct ExpandOptions {
    pub bf16: bool,
    pub f8e8m0: bool,
    pub f4e2m1: bool,
    pub flush_denormals: bool,
}

impl ArithExpand {
    pub fn new(o: ExpandOptions) -> Self {
        let mut t = RuleTable::new();
        t.add(CeilDivUIExpand).add(CeilDivSIExpand).add(FloorDivSIExpand);
        t.add(ScalingExtFExpand(o)).add(ScalingTruncFExpand(o));
        t.add(MaxSIExpand).add(MaxUIExpand).add(MinSIExpand).add(MinUIExpand);
        t.add(MaximumFExpand).add(MinimumFExpand).add(MaxNumFExpand).add(MinNumFExpand);
        if o.bf16 || o.f8e8m0 || o.f4e2m1 {
            t.add(ExtFExpand(o)).add(TruncFExpand(o));
        }
        if o.flush_denormals {
            t.add(FlushDenormalsExpand);
        }
        Self { lowering: Lowering::partial(t, &["arith"]).target("arith"), options: o }
    }

    /// 转完还非法的 op（上游 `ConversionTarget` 的非法 op 与动态合法性）
    fn illegal(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        let o = ssa.op(op);
        let name = o.name();
        if ILLEGAL.contains(&name) {
            return true;
        }
        let elem = |v: ValueId| ssa.value(v).ty().elem_float_kind();
        let (inp, out) = match (o.operands().first(), o.results().first()) {
            (Some(&i), Some(&r)) => (elem(i), elem(r)),
            _ => return false,
        };
        let x = self.options;
        match name {
            "arith.flush_denormals" => x.flush_denormals && inp.and_then(ieee_like).is_some(),
            "arith.extf" => (x.bf16 && inp == Some(FloatKind::BF16) && out == Some(FloatKind::F32)) || (x.f8e8m0 && inp == Some(FloatKind::F8E8M0FNU)) || (x.f4e2m1 && inp == Some(FloatKind::F4E2M1FN)),
            "arith.truncf" => (x.bf16 && inp == Some(FloatKind::F32) && out == Some(FloatKind::BF16)) || (x.f8e8m0 && out == Some(FloatKind::F8E8M0FNU)) || (x.f4e2m1 && out == Some(FloatKind::F4E2M1FN)),
            _ => false,
        }
    }
}

/// 总是非法的 op
const ILLEGAL: [&str; 13] = [
    "arith.ceildivsi", "arith.ceildivui", "arith.floordivsi", "arith.maxsi", "arith.maxui", "arith.minsi", "arith.minui",
    "arith.maximumf", "arith.minimumf", "arith.maxnumf", "arith.minnumf", "arith.scaling_extf", "arith.scaling_truncf",
];

impl Pass for ArithExpand {
    fn name(&self) -> &str {
        "arith-expand"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)?;
        for o in ssa.op(op).postorder() {
            if o != op && self.illegal(ssa, o) {
                let msg = alloc::format!("failed to legalize operation '{}' that was explicitly marked illegal", ssa.op(o).name());
                return Err(PassError::new(self.name(), msg).at(o));
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- 建 op

/// 在 `at` 前建 op 的小工具（上游各 pattern 里的 `ImplicitLocOpBuilder`）
struct B<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
}

impl B<'_, '_, '_> {
    fn ty(&self, v: ValueId) -> Type<'static> {
        self.rw.ssa().value(v).ty().clone().into_static()
    }

    /// `like` 的形状、元素换成 `elem`（上游 `cloneToShapedType`）
    fn like(&self, like: &Type<'static>, elem: Type<'static>) -> Type<'static> {
        like.with_element(elem)
    }

    /// 整数常量（`v` 按元素位宽截断；形状类型为 splat）
    fn int(&mut self, ty: &Type<'static>, v: i128) -> ValueId {
        let w = ty.element_type().int_width().map_or(64, |(w, _)| w);
        let s = Scalar::Int(ApInt::new(w, v));
        self.konst(ty, s)
    }

    fn float(&mut self, ty: &Type<'static>, x: f64) -> ValueId {
        let Type::Float(k) = ty.element_type() else { unreachable!("浮点类型") };
        let s = Scalar::Float(ApFloat::from_f64(*k, x).expect("能表示"));
        self.konst(ty, s)
    }

    fn konst(&mut self, ty: &Type<'static>, s: Scalar) -> ValueId {
        let value = if ty.shaped().is_some() { Attribute::from(Const::splat(s, ty.clone())) } else { Attribute::from(Const::scalar(s, ty.clone())) };
        self.rw.create_value(&arith::Constant { value, result: self.rw.ssa().interners().legacy_ty(&ty), ..Default::default() }, self.at)
    }

    fn cmpi(&mut self, predicate: CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs).with_element(Type::I1);
        self.rw.create_value(&arith::CmpI { predicate, lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn cmpf(&mut self, predicate: CmpFPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs).with_element(Type::I1);
        self.rw.create_value(&arith::CmpF { predicate, lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let result = self.ty(true_value);
        self.rw.create_value(&arith::Select { condition, true_value, false_value, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn andi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::AndI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn ori(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::OrI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn addi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::AddI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn subi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::SubI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn muli(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::MulI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn divsi(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::DivSI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn divui(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::DivUI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn shli(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::ShLI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn shrui(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::ShRUI { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn bitcast(&mut self, out: Type<'static>, input: ValueId) -> ValueId {
        self.rw.create_value(&arith::Bitcast { input, out: self.rw.ssa().interners().legacy_ty(&out), ..Default::default() }, self.at)
    }

    fn extui(&mut self, out: Type<'static>, input: ValueId) -> ValueId {
        self.rw.create_value(&arith::ExtUI { input, out: self.rw.ssa().interners().legacy_ty(&out), ..Default::default() }, self.at)
    }

    fn trunci(&mut self, out: Type<'static>, input: ValueId) -> ValueId {
        self.rw.create_value(&arith::TruncI { input, out: self.rw.ssa().interners().legacy_ty(&out), ..Default::default() }, self.at)
    }

    fn extf(&mut self, out: Type<'static>, input: ValueId, fastmath: Option<Attribute<'static>>) -> ValueId {
        self.rw.create_value(&arith::ExtF { input, out: self.rw.ssa().interners().legacy_ty(&out), fastmath, ..Default::default() }, self.at)
    }

    fn truncf(&mut self, out: Type<'static>, input: ValueId, roundingmode: Option<arith::RoundingMode>, fastmath: Option<Attribute<'static>>) -> ValueId {
        self.rw.create_value(&arith::TruncF { input, out: self.rw.ssa().interners().legacy_ty(&out), roundingmode, fastmath, ..Default::default() }, self.at)
    }

    fn minnumf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::MinNumF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn maxnumf(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        self.rw.create_value(&arith::MaxNumF { lhs, rhs, result: self.rw.ssa().interners().legacy_ty(&result), ..Default::default() }, self.at)
    }

    fn done(self, with: ValueId) -> bool {
        self.rw.replace(self.at, &[with]);
        true
    }
}

/// fastmath 含 `nnan`（`fast` 也含）
fn no_nan(fm: &Option<Attribute<'_>>) -> bool {
    fm.as_ref().is_some_and(|a| a.fastmath_flag("nnan"))
}

// ---------------------------------------------------------------- 整数除法

struct CeilDivUIExpand;

impl<'a> Rule<'a> for CeilDivUIExpand {
    type Root = arith::CeilDivUI;

    fn rewrite(&self, r: &arith::CeilDivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut b = B { rw, at: op };
        let ty = b.ty(r.lhs);
        let zero = b.int(&ty, 0);
        let compare = b.cmpi(CmpIPredicate::eq, r.lhs, zero);
        let one = b.int(&ty, 1);
        let minus_one = b.subi(r.lhs, one);
        let quotient = b.divui(minus_one, r.rhs);
        let plus_one = b.addi(quotient, one);
        let v = b.select(compare, zero, plus_one);
        b.done(v)
    }
}

struct CeilDivSIExpand;

impl<'a> Rule<'a> for CeilDivSIExpand {
    type Root = arith::CeilDivSI;

    fn rewrite(&self, r: &arith::CeilDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().interners().legacy_type(r.result).clone();
        let mut b = B { rw, at: op };
        let zero = b.int(&ty, 0);
        let one = b.int(&ty, 1);
        let quotient = b.divsi(r.lhs, r.rhs);
        let product = b.muli(quotient, r.rhs);
        let not_equal = b.cmpi(CmpIPredicate::ne, r.lhs, product);
        let a_neg = b.cmpi(CmpIPredicate::slt, r.lhs, zero);
        let b_neg = b.cmpi(CmpIPredicate::slt, r.rhs, zero);
        let sign_equal = b.cmpi(CmpIPredicate::eq, a_neg, b_neg);
        let cond = b.andi(not_equal, sign_equal);
        let plus_one = b.addi(quotient, one);
        let v = b.select(cond, plus_one, quotient);
        b.done(v)
    }
}

struct FloorDivSIExpand;

impl<'a> Rule<'a> for FloorDivSIExpand {
    type Root = arith::FloorDivSI;

    fn rewrite(&self, r: &arith::FloorDivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ty = rw.ssa().interners().legacy_type(r.result).clone();
        let mut b = B { rw, at: op };
        let quotient = b.divsi(r.lhs, r.rhs);
        let product = b.muli(quotient, r.rhs);
        let not_equal = b.cmpi(CmpIPredicate::ne, r.lhs, product);
        let zero = b.int(&ty, 0);
        let a_neg = b.cmpi(CmpIPredicate::slt, r.lhs, zero);
        let b_neg = b.cmpi(CmpIPredicate::slt, r.rhs, zero);
        let sign_opposite = b.cmpi(CmpIPredicate::ne, a_neg, b_neg);
        let cond = b.andi(not_equal, sign_opposite);
        let minus_one = b.int(&ty, -1);
        let minus = b.addi(quotient, minus_one);
        let v = b.select(cond, minus, quotient);
        b.done(v)
    }
}

// ---------------------------------------------------------------- max / min

/// 整数 max / min：`select(cmpi pred, lhs, rhs)`
fn max_min_i(rw: &mut Rewriter<'_, '_>, op: OpId, pred: CmpIPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    let mut b = B { rw, at: op };
    let cmp = b.cmpi(pred, lhs, rhs);
    let v = b.select(cmp, lhs, rhs);
    b.done(v)
}

/// `maximumf` / `minimumf`：有 NaN 时得 NaN（看 `rhs`；`lhs` 是 NaN 时 `ugt`/`ult` 为真已选中它）
fn maximum_minimum_f(rw: &mut Rewriter<'_, '_>, op: OpId, pred: CmpFPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    let mut b = B { rw, at: op };
    let cmp = b.cmpf(pred, lhs, rhs);
    let select = b.select(cmp, lhs, rhs);
    let is_nan = b.cmpf(CmpFPredicate::uno, rhs, rhs);
    let v = b.select(is_nan, rhs, select);
    b.done(v)
}

/// `maxnumf` / `minnumf`：有一边是 NaN 时取另一边
fn max_num_min_num_f(rw: &mut Rewriter<'_, '_>, op: OpId, pred: CmpFPredicate, lhs: ValueId, rhs: ValueId) -> bool {
    let mut b = B { rw, at: op };
    let cmp = b.cmpf(pred, lhs, rhs);
    let select = b.select(cmp, lhs, rhs);
    let is_nan = b.cmpf(CmpFPredicate::uno, lhs, lhs);
    let v = b.select(is_nan, rhs, select);
    b.done(v)
}

struct MaxSIExpand;

impl<'a> Rule<'a> for MaxSIExpand {
    type Root = arith::MaxSI;

    fn rewrite(&self, r: &arith::MaxSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        max_min_i(rw, op, CmpIPredicate::sgt, r.lhs, r.rhs)
    }
}

struct MaxUIExpand;

impl<'a> Rule<'a> for MaxUIExpand {
    type Root = arith::MaxUI;

    fn rewrite(&self, r: &arith::MaxUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        max_min_i(rw, op, CmpIPredicate::ugt, r.lhs, r.rhs)
    }
}

struct MinSIExpand;

impl<'a> Rule<'a> for MinSIExpand {
    type Root = arith::MinSI;

    fn rewrite(&self, r: &arith::MinSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        max_min_i(rw, op, CmpIPredicate::slt, r.lhs, r.rhs)
    }
}

struct MinUIExpand;

impl<'a> Rule<'a> for MinUIExpand {
    type Root = arith::MinUI;

    fn rewrite(&self, r: &arith::MinUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        max_min_i(rw, op, CmpIPredicate::ult, r.lhs, r.rhs)
    }
}

struct MaximumFExpand;

impl<'a> Rule<'a> for MaximumFExpand {
    type Root = arith::MaximumF;

    fn rewrite(&self, r: &arith::MaximumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        maximum_minimum_f(rw, op, CmpFPredicate::ugt, r.lhs, r.rhs)
    }
}

struct MinimumFExpand;

impl<'a> Rule<'a> for MinimumFExpand {
    type Root = arith::MinimumF;

    fn rewrite(&self, r: &arith::MinimumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        maximum_minimum_f(rw, op, CmpFPredicate::ult, r.lhs, r.rhs)
    }
}

struct MaxNumFExpand;

impl<'a> Rule<'a> for MaxNumFExpand {
    type Root = arith::MaxNumF;

    fn rewrite(&self, r: &arith::MaxNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        max_num_min_num_f(rw, op, CmpFPredicate::ugt, r.lhs, r.rhs)
    }
}

struct MinNumFExpand;

impl<'a> Rule<'a> for MinNumFExpand {
    type Root = arith::MinNumF;

    fn rewrite(&self, r: &arith::MinNumF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        max_num_min_num_f(rw, op, CmpFPredicate::ult, r.lhs, r.rhs)
    }
}

// ---------------------------------------------------------------- 浮点格式转换

/// `extf`：bf16 → f32、f8E8M0FNU →、f4E2M1FN → 按位实现（按选项）
struct ExtFExpand(ExpandOptions);

impl<'a> Rule<'a> for ExtFExpand {
    type Root = arith::ExtF;

    fn rewrite(&self, r: &arith::ExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let out = rw.ssa().interners().legacy_type(r.out).clone();
        let mut b = B { rw, at: op };
        let in_ty = b.ty(r.input);
        let (Some(ik), Some(ok)) = (in_ty.elem_float_kind(), out.elem_float_kind()) else { return false };
        if self.0.bf16 && ik == FloatKind::BF16 && ok == FloatKind::F32 {
            let i16 = b.like(&in_ty, Type::int(16));
            let i32 = b.like(&in_ty, Type::int(32));
            let bitcast = b.bitcast(i16, r.input);
            let exti = b.extui(i32.clone(), bitcast);
            let c16 = b.int(&i32, 16);
            let shl = b.shli(exti, c16);
            let v = b.bitcast(out.clone(), shl);
            return b.done(v);
        }
        if self.0.f8e8m0 && ik == FloatKind::F8E8M0FNU {
            let i8 = b.like(&in_ty, Type::int(8));
            let i32 = b.like(&in_ty, Type::int(32));
            let f32 = b.like(&in_ty, Type::Float(FloatKind::F32));
            let bitcast = b.bitcast(i8.clone(), r.input);
            let c23 = b.int(&i32, 23);
            let exti = b.extui(i32.clone(), bitcast);
            let mut bits = b.shli(exti, c23);
            if !no_nan(&r.fastmath) {
                let f8_nan = b.int(&i8, 0xff);
                let f32_nan = b.int(&i32, 0xffff_ffff);
                let is_nan = b.cmpi(CmpIPredicate::eq, bitcast, f8_nan);
                bits = b.select(is_nan, f32_nan, bits);
            }
            let mut v = b.bitcast(f32, bits);
            let w = ok.bits();
            if w < 32 {
                v = b.truncf(out.clone(), v, None, r.fastmath.clone());
            } else if w > 32 {
                v = b.extf(out.clone(), v, r.fastmath.clone());
            }
            return b.done(v);
        }
        if self.0.f4e2m1 && ik == FloatKind::F4E2M1FN {
            let f32 = b.like(&in_ty, Type::Float(FloatKind::F32));
            let i4 = b.like(&in_ty, Type::int(4));
            let i32 = b.like(&in_ty, Type::int(32));
            let i4_bits = b.bitcast(i4.clone(), r.input);
            let c0 = b.int(&i4, 0);
            let c1 = b.int(&i4, 1);
            let c2 = b.int(&i4, 2);
            let c4 = b.int(&i4, 4);
            let c7 = b.int(&i4, 7);
            let no_sign = b.andi(i4_bits, c7);
            let c14 = b.int(&i32, 0x14);
            let mut bits1_24 = b.shli(no_sign, c2);
            let is_half = b.cmpi(CmpIPredicate::eq, no_sign, c1);
            bits1_24 = b.select(is_half, c0, bits1_24);
            bits1_24 = b.extui(i32.clone(), bits1_24);
            bits1_24 = b.shli(bits1_24, c14);
            let zero_exp = b.int(&i32, 0);
            let high_exp = b.int(&i32, 0x4000_0000);
            let low_exp = b.int(&i32, 0x3f00_0000);
            let larger = b.cmpi(CmpIPredicate::uge, no_sign, c4);
            let mut bits25_31 = b.select(larger, high_exp, low_exp);
            let is_zero = b.cmpi(CmpIPredicate::eq, no_sign, c0);
            bits25_31 = b.select(is_zero, zero_exp, bits25_31);
            let c8000 = b.int(&i32, 0x8000_0000);
            let c8 = b.int(&i4, 8);
            let negative = b.cmpi(CmpIPredicate::uge, i4_bits, c8);
            let bit32 = b.select(negative, c8000, zero_exp);
            let bits1_31 = b.addi(bits1_24, bits25_31);
            let bits1_32 = b.addi(bits1_31, bit32);
            let mut v = b.bitcast(f32, bits1_32);
            if ok != FloatKind::F32 {
                v = b.truncf(out.clone(), v, None, None);
            }
            return b.done(v);
        }
        false
    }
}

/// `truncf`：f32 → bf16、→ f8E8M0FNU、→ f4E2M1FN 按位实现（按选项）
struct TruncFExpand(ExpandOptions);

impl<'a> Rule<'a> for TruncFExpand {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let out = rw.ssa().interners().legacy_type(r.out).clone();
        let mut b = B { rw, at: op };
        let in_ty = b.ty(r.input);
        let (Some(ik), Some(ok)) = (in_ty.elem_float_kind(), out.elem_float_kind()) else { return false };
        if self.0.bf16 && ik == FloatKind::F32 && ok == FloatKind::BF16 && r.roundingmode.is_none() {
            let i16 = b.like(&in_ty, Type::int(16));
            let i32 = b.like(&in_ty, Type::int(32));
            let is_nan = b.cmpf(CmpFPredicate::une, r.input, r.input);
            let c7fff = b.int(&i32, 0x7fff);
            let c7fc0 = b.int(&i16, 0x7fc0);
            let c16 = b.int(&i32, 16);
            let c1 = b.int(&i32, 1);
            let bitcast = b.bitcast(i32, r.input);
            let shifted = b.shrui(bitcast, c16);
            let bit16 = b.andi(shifted, c1);
            let bias = b.addi(bit16, c7fff);
            let biased = b.addi(bitcast, bias);
            let biased_shifted = b.shrui(biased, c16);
            let normal = b.trunci(i16, biased_shifted);
            let select = b.select(is_nan, c7fc0, normal);
            let v = b.bitcast(out.clone(), select);
            return b.done(v);
        }
        if self.0.f8e8m0 && ok == FloatKind::F8E8M0FNU && r.roundingmode.is_none() {
            let i8 = b.like(&in_ty, Type::int(8));
            let i32 = b.like(&in_ty, Type::int(32));
            let f32 = b.like(&in_ty, Type::Float(FloatKind::F32));
            let w = ik.bits();
            let input = if w < 32 {
                b.extf(f32, r.input, r.fastmath.clone())
            } else if w > 32 {
                b.truncf(f32, r.input, None, r.fastmath.clone())
            } else {
                r.input
            };
            let bits = b.bitcast(i32.clone(), input);
            let c23 = b.int(&i32, 23);
            let sign_exp = b.shrui(bits, c23);
            let exp8 = b.trunci(i8, sign_exp);
            let v = b.bitcast(out.clone(), exp8);
            return b.done(v);
        }
        if self.0.f4e2m1 && ok == FloatKind::F4E2M1FN {
            let i4 = b.like(&in_ty, Type::int(4));
            let i8 = b.like(&in_ty, Type::int(8));
            let i32 = b.like(&in_ty, Type::int(32));
            let f32 = b.like(&in_ty, Type::Float(FloatKind::F32));
            let input = if ik == FloatKind::F32 { r.input } else { b.extf(f32.clone(), r.input, None) };
            let c1 = b.int(&i4, 1);
            let c3 = b.int(&i4, 3);
            let c22 = b.int(&i32, 22);
            let c00 = b.int(&i8, 0);
            let cff = b.int(&i8, 0xff);
            let zero_exp = b.int(&i32, 0);
            let hi = b.float(&f32, 6.0);
            let lo = b.float(&f32, -6.0);
            // 上游建的是 `minnumf(6, x)`、`maxnumf(-6, ..)`；合法化前交换律 op 先折叠，常量挪到右边
            let clamped = b.minnumf(input, hi);
            let clamped = b.maxnumf(clamped, lo);
            let bits = b.bitcast(i32.clone(), clamped);
            let c31 = b.int(&i32, 31);
            let f32_sign = b.shrui(bits, c31);
            let f4_sign = b.trunci(i4.clone(), f32_sign);
            let mut f4 = b.shli(f4_sign, c3);
            let bias_adj = b.int(&i32, 0x7e);
            let c23 = b.int(&i32, 23);
            let sign_exp = b.shrui(bits, c23);
            let adjusted = b.subi(sign_exp, bias_adj);
            let mut f4_exp = b.trunci(i4.clone(), adjusted);
            f4_exp = b.shli(f4_exp, c1);
            f4 = b.addi(f4, f4_exp);
            let first_bit = b.int(&i32, 0x40_0000);
            let mut man1 = b.andi(bits, first_bit);
            man1 = b.shrui(man1, c22);
            let f4_man = b.trunci(i4.clone(), man1);
            f4 = b.addi(f4, f4_man);
            let man_mask = b.int(&i32, 0x7f_ffff);
            let f8_exp = b.trunci(i8, adjusted);
            let is_sub = b.cmpi(CmpIPredicate::sle, f8_exp, c00);
            let is_neg_one = b.cmpi(CmpIPredicate::eq, f8_exp, cff);
            let man23 = b.andi(bits, man_mask);
            let nonzero_man = b.cmpi(CmpIPredicate::ugt, man23, zero_exp);
            let round_half = b.andi(is_neg_one, nonzero_man);
            let is_zero_exp = b.cmpi(CmpIPredicate::eq, f8_exp, c00);
            let sub_bits = b.int(&i4, 0xf);
            let half_bits = b.int(&i4, 0);
            let mut sub = b.select(is_sub, sub_bits, f4);
            sub = b.select(round_half, half_bits, sub);
            f4 = b.select(is_zero_exp, f4, sub);
            let last22 = b.int(&i32, 0x3f_ffff);
            let round = b.int(&i32, 0x20_0000);
            let man22 = b.andi(bits, last22);
            let mut should_round = b.cmpi(CmpIPredicate::uge, man22, round);
            should_round = b.ori(should_round, is_sub);
            let rounded = b.addi(f4, c1);
            f4 = b.select(should_round, rounded, f4);
            let v = b.bitcast(out.clone(), f4);
            return b.done(v);
        }
        false
    }
}

// ---------------------------------------------------------------- 带缩放的转换

/// 缩放因子位宽 ≥ 16 时先截成 f8E8M0FNU；之后必须是 f8E8M0FNU
fn scale_to_e8m0(b: &mut B<'_, '_, '_>, scale: ValueId, fastmath: &Option<Attribute<'static>>) -> Option<ValueId> {
    let ty = b.ty(scale);
    let k = ty.elem_float_kind()?;
    if k.bits() >= 16 {
        let t = b.like(&ty, Type::Float(FloatKind::F8E8M0FNU));
        return Some(b.truncf(t, scale, None, fastmath.clone()));
    }
    (k == FloatKind::F8E8M0FNU).then_some(scale)
}

/// fastmath 含 `contract`（`fast` 也含）
fn contract(fm: &Option<Attribute<'_>>) -> bool {
    fm.as_ref().is_some_and(|a| a.fastmath_flag("contract"))
}

/// 把截成 f8E8M0FNU 的缩放因子再扩回 `to`。f8E8M0 的展开打开时这个 `extf` 本身非法，上游合法化它之前先折叠：
/// `extf(truncf(x))` 在 `x` 正是 `to` 类型、两边都带 `contract` 时就是 `x`
fn scale_back(b: &mut B<'_, '_, '_>, o: ExpandOptions, orig: ValueId, scale: ValueId, to: Type<'static>, fm: &Option<Attribute<'static>>) -> ValueId {
    if o.f8e8m0 && scale != orig && b.ty(orig) == to && contract(fm) {
        return orig;
    }
    b.extf(to, scale, fm.clone())
}

struct ScalingExtFExpand(ExpandOptions);

impl<'a> Rule<'a> for ScalingExtFExpand {
    type Root = arith::ScalingExtF;

    fn rewrite(&self, r: &arith::ScalingExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let out = rw.ssa().interners().legacy_type(r.out).clone();
        let mut b = B { rw, at: op };
        let scale_ty = b.ty(r.scale);
        if scale_ty.elem_float_kind().is_none_or(|k| k.bits() < 16 && k != FloatKind::F8E8M0FNU) {
            return false;
        }
        let Some(scale) = scale_to_e8m0(&mut b, r.scale, &r.fastmath) else { return false };
        let scale_ext = scale_back(&mut b, self.0, r.scale, scale, out.clone(), &r.fastmath);
        let input_ext = b.extf(out.clone(), r.input, r.fastmath.clone());
        let result = out.clone();
        let h = b.rw.ssa().interners().legacy_ty(&result);
        let v = b.rw.create_value(&arith::MulF { lhs: input_ext, rhs: scale_ext, fastmath: r.fastmath.clone(), result: h, ..Default::default() }, op);
        b.done(v)
    }
}

struct ScalingTruncFExpand(ExpandOptions);

impl<'a> Rule<'a> for ScalingTruncFExpand {
    type Root = arith::ScalingTruncF;

    fn rewrite(&self, r: &arith::ScalingTruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let out = rw.ssa().interners().legacy_type(r.out).clone();
        let mut b = B { rw, at: op };
        let scale_ty = b.ty(r.scale);
        if scale_ty.elem_float_kind().is_none_or(|k| k.bits() < 16 && k != FloatKind::F8E8M0FNU) {
            return false;
        }
        let Some(scale) = scale_to_e8m0(&mut b, r.scale, &r.fastmath) else { return false };
        let in_ty = b.ty(r.input);
        let scale = scale_back(&mut b, self.0, r.scale, scale, in_ty.clone(), &r.fastmath);
        let h = b.rw.ssa().interners().legacy_ty(&in_ty);
        let div = b.rw.create_value(&arith::DivF { lhs: r.input, rhs: scale, fastmath: r.fastmath.clone(), result: h, ..Default::default() }, op);
        let v = b.truncf(out.clone(), div, r.roundingmode, r.fastmath.clone());
        b.done(v)
    }
}

// ---------------------------------------------------------------- flush_denormals

/// IEEE 式的浮点格式（LLVM `isIEEELikeFP`）：（总位宽，尾数位数）
fn ieee_like(k: FloatKind) -> Option<(u32, u32)> {
    match k {
        FloatKind::F16 => Some((16, 10)),
        FloatKind::BF16 => Some((16, 7)),
        FloatKind::F32 => Some((32, 23)),
        FloatKind::F64 => Some((64, 52)),
        FloatKind::F128 => Some((128, 112)),
        _ => None,
    }
}

/// 阶码全零（±0 或非规格数）时清掉尾数、保留符号，否则原样
struct FlushDenormalsExpand;

impl<'a> Rule<'a> for FlushDenormalsExpand {
    type Root = arith::FlushDenormals;

    fn rewrite(&self, r: &arith::FlushDenormals, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut b = B { rw, at: op };
        let ty = b.ty(r.operand);
        let Some((total, man)) = ty.elem_float_kind().and_then(ieee_like) else { return false };
        let exp = total - 1 - man;
        let int_ty = b.like(&ty, Type::int(total));
        let bits = b.bitcast(int_ty.clone(), r.operand);
        let exp_mask = (((1u128 << exp) - 1) << man) as i128;
        let clear_man = !((1u128 << man) - 1) as i128;
        let exp_mask = b.int(&int_ty, exp_mask);
        let clear = b.int(&int_ty, clear_man);
        let zero = b.int(&int_ty, 0);
        let field = b.andi(bits, exp_mask);
        let exp_zero = b.cmpi(CmpIPredicate::eq, field, zero);
        let cleared = b.andi(bits, clear);
        let res = b.select(exp_zero, cleared, bits);
        let v = b.bitcast(ty, res);
        b.done(v)
    }
}
