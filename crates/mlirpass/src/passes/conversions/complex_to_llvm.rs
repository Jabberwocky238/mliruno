//! `ComplexToLlvm`：complex 方言 → llvm 方言（对应 MLIR 的 `-convert-complex-to-llvm`）。
//!
//! `complex<T>` 换成 `!llvm.struct<(T, T)>`（实部、虚部）。规则与 MLIR `populateComplexToLLVMConversionPatterns`
//! 一致：`abs` `add` `constant` `create` `div` `im` `mul` `re` `sub`；`div` 按选项 `complex-range` 用代数公式
//! （`basic` / `none`，缺省）或 Smith 的范围缩放（`improved`，同 MLIR `convertDivToLLVMUsingRangeReduction`）。
//! 其余 complex op 转不了就报错（同 MLIR：complex 是非法方言）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`super::Split`]）。

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{complex, llvm};
use StaticSingleAssignment;

use super::positions;
use super::{Cast, Lowering, LlvmTypes, rename_flags};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 复数除法的算法（MLIR 选项 `complex-range`）
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ComplexRange {
    /// Smith 的范围缩放，处理零、无穷、NaN 的特殊情形
    Improved,
    /// 代数公式（缺省）
    #[default]
    Basic,
    /// 同 `Basic`
    None,
}

/// complex → llvm
pub struct ComplexToLlvm {
    lowering: Lowering,
}

impl Default for ComplexToLlvm {
    fn default() -> Self {
        Self::new(LlvmTypes::default(), ComplexRange::default())
    }
}

impl ComplexToLlvm {
    /// 按 `types` 转换类型；`range` 是除法用的算法
    pub fn new(types: LlvmTypes, range: ComplexRange) -> Self {
        let mut rules = RuleTable::new();
        rules.add(Abs(types)).add(Add(types)).add(Constant(types)).add(Create(types)).add(Im(types)).add(Mul(types)).add(Re(types)).add(Sub(types));
        rules.add(Div(types, range));
        Self { lowering: Lowering::new(rules, &["complex"]) }
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl Pass for ComplexToLlvm {
    fn name(&self) -> &str {
        "convert-complex-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

/// 在 `op` 之前建 llvm 浮点运算（元素类型 `ty`，快速数学标志 `fm`）
struct Emit<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    op: OpId,
    ty: Ty,
    fm: Option<Attr>,
}

impl Emit<'_, '_, '_> {
    fn new<'r, 's, 'a>(rw: &'r mut Rewriter<'s, 'a>, op: OpId, ty: Ty, fm: &Option<Attr>) -> Emit<'r, 's, 'a> {
        Emit { rw, op, ty, fm: rename_flags(fm, "llvm.fastmath") }
    }

    fn fadd(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::FAddOp { lhs, rhs, fastmath_flags: self.fm.clone(), res: h_res, ..Default::default() })
    }

    fn fsub(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::FSubOp { lhs, rhs, fastmath_flags: self.fm.clone(), res: h_res, ..Default::default() })
    }

    fn fmul(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::FMulOp { lhs, rhs, fastmath_flags: self.fm.clone(), res: h_res, ..Default::default() })
    }

    fn fdiv(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::FDivOp { lhs, rhs, fastmath_flags: self.fm.clone(), res: h_res, ..Default::default() })
    }

    fn fneg(&mut self, operand: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::FNegOp { operand, fastmath_flags: self.fm.clone(), res: h_res, ..Default::default() })
    }

    fn fma(&mut self, a: ValueId, b: ValueId, c: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::FMAOp { a, b, c, fastmath_flags: self.fm.clone(), res: h_res, ..Default::default() })
    }

    fn fabs(&mut self, in_: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::FAbsOp { in_, fastmath_flags: self.fm.clone(), res: h_res, ..Default::default() })
    }

    /// `copysign` 不带快速数学标志（同 MLIR）
    fn copysign(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&self.ty);
        Cast::make(self.rw, self.op, &llvm::CopySignOp { a, b, res: h_res, ..Default::default() })
    }

    fn fcmp(&mut self, predicate: llvm::FCmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::FCmpOp { lhs, rhs, predicate, res: mlircontext::Ty::I1, ..Default::default() })
    }

    fn or(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::OrOp { lhs, rhs, res: mlircontext::Ty::I1, ..Default::default() })
    }

    fn and(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.op, &llvm::AndOp { lhs, rhs, res: mlircontext::Ty::I1, ..Default::default() })
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let res = self.ty.clone();
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::make(self.rw, self.op, &llvm::SelectOp { condition, true_value, false_value, res: h_res, ..Default::default() })
    }

    /// 元素类型的浮点常量（`lit` 照 MLIR 打印的写）
    fn constant(&mut self, lit: &str) -> ValueId {
        let ty = self.ty.clone();
        let value = mlirformat::Scalar::parse(lit, &ty).expect("浮点字面量").into_attr(ty.clone());
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&ty);
        Cast::make(self.rw, self.op, &llvm::ConstantOp { value, res: h_res, ..Default::default() })
    }
}

/// 复数结构体的实部 / 虚部
fn part(rw: &mut Rewriter<'_, '_>, s: ValueId, i: i64, elem: Ty, op: OpId) -> ValueId {
    let h_res = rw.ssa().cfg().interners().legacy_ty(&elem);
    Cast::make(rw, op, &llvm::ExtractValueOp { container: s, position: positions(&[i]), res: h_res, ..Default::default() })
}

/// 复数操作数转成结构体，取出（实部, 虚部）
fn unpack(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, v: ValueId, elem: Ty, op: OpId) -> (ValueId, ValueId) {
    let s = Cast::operand(rw, t, v, op);
    let re = part(rw, s, 0, elem, op);
    let im = part(rw, s, 1, elem, op);
    (re, im)
}

/// `complex<T>` 的元素类型（转好的）与结构体类型
fn types_of(t: &LlvmTypes, ty: Ty) -> Option<(Ty, Ty)> {
    let TypeData::Complex(e) = ty else { return None };
    Some((t.convert(e), t.convert(ty)))
}

/// 拼复数结构体并替换 `op`（同 MLIR `ComplexStructBuilder::poison` + `setReal` + `setImaginary`）
fn pack(rw: &mut Rewriter<'_, '_>, st: Ty, re: ValueId, im: ValueId, op: OpId) -> bool {
    let p = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&st), ..Default::default() });
    let h_res = rw.ssa().cfg().interners().legacy_ty(&st);
    let s = Cast::make(rw, op, &llvm::InsertValueOp { container: p, value: re, position: positions(&[0]), res: h_res, ..Default::default() });
    let h_res = rw.ssa().cfg().interners().legacy_ty(&st);
    let s = Cast::make(rw, op, &llvm::InsertValueOp { container: s, value: im, position: positions(&[1]), res: h_res, ..Default::default() });
    Cast::replace(rw, op, &[s]);
    true
}

struct Abs(LlvmTypes);
impl<'a> Rule<'a> for Abs {
    type Root = complex::AbsOp;
    fn rewrite(&self, r: &complex::AbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(elem) = (match rw.ssa().value(r.complex).ty() {
            TypeData::Complex(e) => Some(self.0.convert(e)),
            _ => None,
        }) else {
            return false;
        };
        let (re, im) = unpack(rw, &self.0, r.complex, &elem, op);
        let mut e = Emit::new(rw, op, elem.clone(), &r.fastmath);
        let rr = e.fmul(re, re);
        let ii = e.fmul(im, im);
        let sq = e.fadd(rr, ii);
        // `llvm.intr.sqrt` 不带快速数学标志（同 MLIR `replaceOpWithNewOp<LLVM::SqrtOp>(op, sqNorm)`）
        let h_res = rw.ssa().cfg().interners().legacy_ty(&elem);
        Cast::replace_with(rw, op, &llvm::SqrtOp { in_: sq, res: h_res, ..Default::default() })
    }
}

struct Constant(LlvmTypes);
impl<'a> Rule<'a> for Constant {
    type Root = complex::ConstantOp;
    fn rewrite(&self, r: &complex::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        Cast::replace_with(rw, op, &llvm::ConstantOp { value: r.value.clone(), res: rw.ssa().cfg().interners().legacy_ty(&self.0.convert(rw.ssa().cfg().interners().legacy_type(r.complex))), ..Default::default() })
    }
}

struct Create(LlvmTypes);
impl<'a> Rule<'a> for Create {
    type Root = complex::CreateOp;
    fn rewrite(&self, r: &complex::CreateOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let complex = rw.ssa().cfg().interners().legacy_type(r.complex).clone();
        let Some((_, st)) = types_of(&self.0, &complex) else { return false };
        let re = Cast::operand(rw, &self.0, r.real, op);
        let im = Cast::operand(rw, &self.0, r.imaginary, op);
        pack(rw, &st, re, im, op)
    }
}

struct Re(LlvmTypes);
impl<'a> Rule<'a> for Re {
    type Root = complex::ReOp;
    fn rewrite(&self, r: &complex::ReOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let elem = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.real));
        let s = Cast::operand(rw, &self.0, r.complex, op);
        let v = part(rw, s, 0, &elem, op);
        Cast::replace(rw, op, &[v]);
        true
    }
}

struct Im(LlvmTypes);
impl<'a> Rule<'a> for Im {
    type Root = complex::ImOp;
    fn rewrite(&self, r: &complex::ImOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let elem = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.imaginary));
        let s = Cast::operand(rw, &self.0, r.complex, op);
        let v = part(rw, s, 1, &elem, op);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 二元运算的操作数：（lhs 实, lhs 虚, rhs 实, rhs 虚），连同元素类型与结构体类型
type Binary = ((ValueId, ValueId, ValueId, ValueId), Ty, Ty);

fn binary(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, lhs: ValueId, rhs: ValueId, result: Ty, op: OpId) -> Option<Binary> {
    let (elem, st) = types_of(t, result)?;
    let (a, b) = unpack(rw, t, lhs, &elem, op);
    let (c, d) = unpack(rw, t, rhs, &elem, op);
    Some(((a, b, c, d), elem, st))
}

struct Add(LlvmTypes);
impl<'a> Rule<'a> for Add {
    type Root = complex::AddOp;
    fn rewrite(&self, r: &complex::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(((a, b, c, d), elem, st)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let p = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&st), ..Default::default() });
        let mut e = Emit::new(rw, op, elem, &r.fastmath);
        let re = e.fadd(a, c);
        let im = e.fadd(b, d);
        finish(rw, &st, p, re, im, op)
    }
}

struct Sub(LlvmTypes);
impl<'a> Rule<'a> for Sub {
    type Root = complex::SubOp;
    fn rewrite(&self, r: &complex::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(((a, b, c, d), elem, st)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let p = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&st), ..Default::default() });
        let mut e = Emit::new(rw, op, elem, &r.fastmath);
        let re = e.fsub(a, c);
        let im = e.fsub(b, d);
        finish(rw, &st, p, re, im, op)
    }
}

/// 快速数学标志里含 `contract`（`fast` 含全部标志）
fn contract(fm: &Option<Attr>) -> bool {
    let Some(AttrData::Extended { ext, .. }) = fm else { return false };
    ext.body.as_deref().is_some_and(|b| b.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "contract" || w == "fast"))
}

struct Mul(LlvmTypes);
impl<'a> Rule<'a> for Mul {
    type Root = complex::MulOp;
    fn rewrite(&self, r: &complex::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(((lre, lim, rre, rim), elem, st)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let p = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&st), ..Default::default() });
        let mut e = Emit::new(rw, op, elem, &r.fastmath);
        let (re, im) = if contract(&r.fastmath) {
            let ii = e.fmul(lim, rim);
            let nii = e.fneg(ii);
            let re = e.fma(lre, rre, nii);
            let ir = e.fmul(lim, rre);
            let im = e.fma(lre, rim, ir);
            (re, im)
        } else {
            let rr = e.fmul(rre, lre);
            let ii = e.fmul(rim, lim);
            let ir = e.fmul(lim, rre);
            let ri = e.fmul(lre, rim);
            let re = e.fsub(rr, ii);
            let im = e.fadd(ir, ri);
            (re, im)
        };
        finish(rw, &st, p, re, im, op)
    }
}

struct Div(LlvmTypes, ComplexRange);
impl<'a> Rule<'a> for Div {
    type Root = complex::DivOp;
    fn rewrite(&self, r: &complex::DivOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result = rw.ssa().cfg().interners().legacy_type(r.result).clone();
        let Some(((lre, lim, rre, rim), elem, st)) = binary(rw, &self.0, r.lhs, r.rhs, &result, op) else { return false };
        let p = Cast::make(rw, op, &llvm::PoisonOp { res: rw.ssa().cfg().interners().legacy_ty(&st), ..Default::default() });
        let mut e = Emit::new(rw, op, elem, &r.fastmath);
        let (re, im) = match self.1 {
            ComplexRange::Basic | ComplexRange::None => algebraic(&mut e, lre, lim, rre, rim),
            ComplexRange::Improved => range_reduction(&mut e, lre, lim, rre, rim),
        };
        finish(rw, &st, p, re, im, op)
    }
}

/// 把实部虚部插进 `p`（已建好的 poison）并替换 `op`
fn finish(rw: &mut Rewriter<'_, '_>, st: Ty, p: ValueId, re: ValueId, im: ValueId, op: OpId) -> bool {
    let h_res = rw.ssa().cfg().interners().legacy_ty(&st);
    let s = Cast::make(rw, op, &llvm::InsertValueOp { container: p, value: re, position: positions(&[0]), res: h_res, ..Default::default() });
    let h_res = rw.ssa().cfg().interners().legacy_ty(&st);
    let s = Cast::make(rw, op, &llvm::InsertValueOp { container: s, value: im, position: positions(&[1]), res: h_res, ..Default::default() });
    Cast::replace(rw, op, &[s]);
    true
}

/// 正无穷的浮点字面量（MLIR 按位模式打印）
fn inf_lit(ty: Ty) -> &'static str {
    use mlircontext::FloatKind as F;
    match ty {
        TypeData::Float(F::F16) => "0x7C00",
        TypeData::Float(F::BF16) => "0x7F80",
        TypeData::Float(F::F64) => "0x7FF0000000000000",
        TypeData::Float(F::F80) => "0x7FFF8000000000000000",
        TypeData::Float(F::F128) => "0x7FFF0000000000000000000000000000",
        _ => "0x7F800000",
    }
}

/// 同 MLIR `convertDivToLLVMUsingAlgebraic`
fn algebraic(e: &mut Emit<'_, '_, '_>, lre: ValueId, lim: ValueId, rre: ValueId, rim: ValueId) -> (ValueId, ValueId) {
    let a = e.fmul(rre, rre);
    let b = e.fmul(rim, rim);
    let sq = e.fadd(a, b);
    let a = e.fmul(lre, rre);
    let b = e.fmul(lim, rim);
    let re_num = e.fadd(a, b);
    let a = e.fmul(lim, rre);
    let b = e.fmul(lre, rim);
    let im_num = e.fsub(a, b);
    let re = e.fdiv(re_num, sq);
    let im = e.fdiv(im_num, sq);
    (re, im)
}

/// 同 MLIR `convertDivToLLVMUsingRangeReduction`（Smith 算法加零、无穷、NaN 的特殊情形）
fn range_reduction(e: &mut Emit<'_, '_, '_>, lre: ValueId, lim: ValueId, rre: ValueId, rim: ValueId) -> (ValueId, ValueId) {
    use llvm::FCmpPredicate as P;
    let ri_ratio = e.fdiv(rre, rim);
    let t = e.fmul(ri_ratio, rre);
    let ri_denom = e.fadd(rim, t);
    let t = e.fmul(lre, ri_ratio);
    let re_num1 = e.fadd(t, lim);
    let re1 = e.fdiv(re_num1, ri_denom);
    let t = e.fmul(lim, ri_ratio);
    let im_num1 = e.fsub(t, lre);
    let im1 = e.fdiv(im_num1, ri_denom);

    let ir_ratio = e.fdiv(rim, rre);
    let t = e.fmul(ir_ratio, rim);
    let ir_denom = e.fadd(rre, t);
    let t = e.fmul(lim, ir_ratio);
    let re_num2 = e.fadd(lre, t);
    let re2 = e.fdiv(re_num2, ir_denom);
    let t = e.fmul(lre, ir_ratio);
    let im_num2 = e.fsub(lim, t);
    let im2 = e.fdiv(im_num2, ir_denom);

    // 情形 1：分母为零，分子至多一个 NaN
    let zero = e.constant("0.000000e+00");
    let rre_abs = e.fabs(rre);
    let rre_zero = e.fcmp(P::Oeq, rre_abs, zero);
    let rim_abs = e.fabs(rim);
    let rim_zero = e.fcmp(P::Oeq, rim_abs, zero);
    let lre_not_nan = e.fcmp(P::Ord, lre, zero);
    let lim_not_nan = e.fcmp(P::Ord, lim, zero);
    let lhs_not_nan = e.or(lre_not_nan, lim_not_nan);
    let both_zero = e.and(rre_zero, rim_zero);
    let is_inf = e.and(lhs_not_nan, both_zero);
    let inf = e.constant(inf_lit(&e.ty));
    let inf_signed = e.copysign(inf, rre);
    let inf_re = e.fmul(inf_signed, lre);
    let inf_im = e.fmul(inf_signed, lim);

    // 情形 2：分子无穷，分母有限
    let rre_fin = e.fcmp(P::One, rre_abs, inf);
    let rim_fin = e.fcmp(P::One, rim_abs, inf);
    let rhs_fin = e.and(rre_fin, rim_fin);
    let lre_abs = e.fabs(lre);
    let lre_inf = e.fcmp(P::Oeq, lre_abs, inf);
    let lim_abs = e.fabs(lim);
    let lim_inf = e.fcmp(P::Oeq, lim_abs, inf);
    let lhs_inf = e.or(lre_inf, lim_inf);
    let inf_num = e.and(lhs_inf, rhs_fin);
    let one = e.constant("1.000000e+00");
    let s = e.select(lre_inf, one, zero);
    let lre_sign = e.copysign(s, lre);
    let s = e.select(lim_inf, one, zero);
    let lim_sign = e.copysign(s, lim);
    let a = e.fmul(lre_sign, rre);
    let b = e.fmul(lim_sign, rim);
    let t = e.fadd(a, b);
    let re3 = e.fmul(inf, t);
    let a = e.fmul(lre_sign, rim);
    let b = e.fmul(lim_sign, rre);
    let t = e.fsub(b, a);
    let im3 = e.fmul(inf, t);

    // 情形 3：分子有限，分母无穷
    let lre_fin = e.fcmp(P::One, lre_abs, inf);
    let lim_fin = e.fcmp(P::One, lim_abs, inf);
    let lhs_fin = e.and(lre_fin, lim_fin);
    let rre_inf = e.fcmp(P::Oeq, rre_abs, inf);
    let rim_inf = e.fcmp(P::Oeq, rim_abs, inf);
    let rhs_inf = e.or(rre_inf, rim_inf);
    let inf_den = e.and(lhs_fin, rhs_inf);
    let s = e.select(rre_inf, one, zero);
    let rre_sign = e.copysign(s, rre);
    let s = e.select(rim_inf, one, zero);
    let rim_sign = e.copysign(s, rim);
    let a = e.fmul(lre, rre_sign);
    let b = e.fmul(lim, rim_sign);
    let t = e.fadd(a, b);
    let re4 = e.fmul(zero, t);
    let a = e.fmul(lim, rre_sign);
    let b = e.fmul(lre, rim_sign);
    let t = e.fsub(a, b);
    let im4 = e.fmul(zero, t);

    let smaller = e.fcmp(P::Olt, rre_abs, rim_abs);
    let re5 = e.select(smaller, re1, re2);
    let im5 = e.select(smaller, im1, im2);
    let re_c3 = e.select(inf_den, re4, re5);
    let im_c3 = e.select(inf_den, im4, im5);
    let re_c2 = e.select(inf_num, re3, re_c3);
    let im_c2 = e.select(inf_num, im3, im_c3);
    let re_c1 = e.select(is_inf, inf_re, re_c2);
    let im_c1 = e.select(is_inf, inf_im, im_c2);
    let re_nan = e.fcmp(P::Uno, re5, zero);
    let im_nan = e.fcmp(P::Uno, im5, zero);
    let nan = e.and(re_nan, im_nan);
    let re = e.select(nan, re_c1, re5);
    let im = e.select(nan, im_c1, im5);
    (re, im)
}
