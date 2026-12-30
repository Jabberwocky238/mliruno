//! `IndexToLlvm`：index 方言 → llvm 方言（对应 MLIR 的 `-convert-index-to-llvm`）。`index` 按 [`LlvmTypes`] 换成整数。
//!
//! 一对一的：加减乘、有 / 无符号除余、与或异或、移位、`maxs` / `mins` 等 → 同义的 llvm op 或 intrinsic；
//! `cmp` → `llvm.icmp`；`constant` / `bool.constant` → `llvm.mlir.constant`；`sizeof` → `index` 位宽的常量；
//! `casts` / `castu` → `sext` / `zext` / `trunc`（位宽相同时不变）。
//! 展开的：`ceildivs` / `ceildivu` / `floordivs`（与 MLIR 相同的式子，见各规则）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`super::Split`]）。

use functable::Executor;
use mlircontext::{AttrData, Op, OpId, Ty, ValueId};
use mlirformat::dialects::{index, llvm};
use mlircontext::StaticSingleAssignment;

use super::arith_to_llvm::Expand;
use crate::behaviors::op_rule;
use super::{Cast, Lowering, LlvmTypes};
use crate::{Pass, PassCx, PassError, RuleRewriter, Rule, RuleTable};

/// index → llvm
pub struct IndexToLlvm {
    lowering: Lowering,
}

impl Default for IndexToLlvm {
    fn default() -> Self {
        Self::new(LlvmTypes::default())
    }
}

impl IndexToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        let mut rules = RuleTable::new();
        register(&mut rules, types);
        Self { lowering: Lowering::new(rules, &["index"]) }
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl<E: Executor + Sync> Pass<E> for IndexToLlvm {
    fn name(&self) -> &str {
        "convert-index-to-llvm"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        self.lowering.run((exec, cx), Pass::<E>::name(self), ssa, op)
    }
}

fn register(t: &mut RuleTable, ty: LlvmTypes) {
    // 一个二元 index op 换成同义的 llvm op
    t.add(op_rule(move |r: &index::AddOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::AddOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::SubOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::SubOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::MulOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::MulOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::DivSOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::SDivOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::DivUOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::UDivOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::RemSOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::SRemOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::RemUOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::URemOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::AndOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::AndOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::OrOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::OrOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::XOrOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::XOrOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::ShlOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::ShlOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::ShrSOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::AShrOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::ShrUOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |lhs, rhs, res| llvm::LShrOp { lhs, rhs, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::MaxSOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |a, b, res| llvm::SMaxOp { a, b, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::MaxUOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |a, b, res| llvm::UMaxOp { a, b, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::MinSOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |a, b, res| llvm::SMinOp { a, b, res, ..Default::default() })));
    t.add(op_rule(move |r: &index::MinUOp, op, rw| binary(rw, &ty, op, r.lhs, r.rhs, |a, b, res| llvm::UMinOp { a, b, res, ..Default::default() })));
    t.add(Cmp(ty)).add(Constant(ty));
    t.add(op_rule(move |r: &index::BoolConstantOp, op, rw| {
        let ctx = rw.ctx();
        Cast::replace_with(rw, op, &llvm::ConstantOp { value: ty.convert_attr(ctx, r.value), res: Ty::I1, ..Default::default() })
    }));
    t.add(SizeOf(ty));
    t.add(op_rule(move |r: &index::CastSOp, op, rw| cast(rw, &ty, r.input, r.output, true, op)));
    t.add(op_rule(move |r: &index::CastUOp, op, rw| cast(rw, &ty, r.input, r.output, false, op)));
    t.add(CeilDivS(ty)).add(CeilDivU(ty)).add(FloorDivS(ty));
}

/// 一对一的二元运算：操作数换成 `index` 转成的整数类型，换成 `make` 给的 llvm op
fn binary<T: Op>(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, op: OpId, lhs: ValueId, rhs: ValueId, make: impl FnOnce(ValueId, ValueId, Ty) -> T) -> bool {
    let res = t.index(rw.ctx());
    let (a, b) = (Cast::to(rw, lhs, res, op), Cast::to(rw, rhs, res, op));
    Cast::replace_with(rw, op, &make(a, b, res))
}

/// index.cmp → llvm.icmp
struct Cmp(LlvmTypes);
impl<'a> Rule<'a> for Cmp {
    type Root = index::CmpOp;
    fn rewrite(&self, r: &index::CmpOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use index::IndexCmpPredicate as I;
        use llvm::ICmpPredicate as L;
        let p = match r.pred {
            I::eq => L::Eq,
            I::ne => L::Ne,
            I::slt => L::Slt,
            I::sle => L::Sle,
            I::sgt => L::Sgt,
            I::sge => L::Sge,
            I::ult => L::Ult,
            I::ule => L::Ule,
            I::ugt => L::Ugt,
            I::uge => L::Uge,
        };
        let mut e = Expand::new(rw, op, self.0.index(ctx));
        let (lhs, rhs) = (e.arg(r.lhs), e.arg(r.rhs));
        let v = e.icmp(p, lhs, rhs);
        e.done(v)
    }
}

/// index.constant → llvm.mlir.constant
struct Constant(LlvmTypes);
impl<'a> Rule<'a> for Constant {
    type Root = index::ConstantOp;
    fn rewrite(&self, r: &index::ConstantOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let res = self.0.index(ctx);
        let value = match ctx.attr_data(r.value).as_i64() {
            // 截成 index 位宽、按有符号读（同 MLIR `ConvertIndexConstant`：`value.trunc(width)`）
            Some(v) => {
                let width = ctx.bit_width(res).unwrap_or(64);
                let v = i128::from(v);
                let v = if width < 64 {
                    let m = v.rem_euclid(1i128 << width);
                    if m >= 1i128 << (width - 1) { m - (1i128 << width) } else { m }
                } else {
                    v
                };
                ctx.attr(AttrData::int(v, Some(res)))
            }
            None => self.0.convert_attr(ctx, r.value),
        };
        Cast::replace_with(rw, op, &llvm::ConstantOp { value, res, ..Default::default() })
    }
}

/// index.sizeof → `index` 位宽的常量
struct SizeOf(LlvmTypes);
impl<'a> Rule<'a> for SizeOf {
    type Root = index::SizeOfOp;
    fn rewrite(&self, _: &index::SizeOfOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut e = Expand::new(rw, op, self.0.index(ctx));
        let v = e.constant(i64::from(self.0.index_bits()));
        e.done(v)
    }
}

/// `casts` / `castu`：`index` 一侧换成整数后按位宽扩展 / 截断
fn cast(rw: &mut RuleRewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, signed: bool, op: OpId) -> bool {
    let ctx = rw.ctx();
    let arg = Cast::operand(rw, t, input, op);
    let arg_ty = rw.ssa().value(arg).ty();
    let res = t.convert(ctx, out);
    let (Some(from), Some(to)) = (ctx.bit_width(arg_ty), ctx.bit_width(res)) else { return false };
    if from == to {
        Cast::replace(rw, op, &[arg]);
        return true;
    }
    if from > to {
        return Cast::replace_with(rw, op, &llvm::TruncOp { arg, res, ..Default::default() });
    }
    if signed {
        Cast::replace_with(rw, op, &llvm::SExtOp { arg, res, ..Default::default() })
    } else {
        Cast::replace_with(rw, op, &llvm::ZExtOp { arg, res, ..Default::default() })
    }
}

/// `ceildivs(n, m)`：同号且 `n != 0` 时 `(n + x) / m + 1`（`x = m > 0 ? -1 : 1`），否则 `-((-n) / m)`
struct CeilDivS(LlvmTypes);
impl<'a> Rule<'a> for CeilDivS {
    type Root = index::CeilDivSOp;
    fn rewrite(&self, r: &index::CeilDivSOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use llvm::ICmpPredicate::{Eq, Ne, Sgt};
        let mut e = Expand::new(rw, op, self.0.index(ctx));
        let (n, m) = (e.arg(r.lhs), e.arg(r.rhs));
        let (zero, one, minus_one) = (e.constant(0), e.constant(1), e.constant(-1));
        let m_pos = e.icmp(Sgt, m, zero);
        let x = e.select(m_pos, minus_one, one);
        let n_plus_x = e.add(n, x);
        let q = e.sdiv(n_plus_x, m);
        let pos = e.add(q, one);
        let neg_n = e.sub(zero, n);
        let neg_q = e.sdiv(neg_n, m);
        let neg = e.sub(zero, neg_q);
        let n_pos = e.icmp(Sgt, n, zero);
        let same = e.icmp(Eq, n_pos, m_pos);
        let nonzero = e.icmp(Ne, n, zero);
        let c = e.and(same, nonzero);
        let v = e.select(c, pos, neg);
        e.done(v)
    }
}

/// `ceildivu(n, m)`：`n == 0 ? 0 : (n - 1) / m + 1`
struct CeilDivU(LlvmTypes);
impl<'a> Rule<'a> for CeilDivU {
    type Root = index::CeilDivUOp;
    fn rewrite(&self, r: &index::CeilDivUOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut e = Expand::new(rw, op, self.0.index(ctx));
        let (n, m) = (e.arg(r.lhs), e.arg(r.rhs));
        let (zero, one) = (e.constant(0), e.constant(1));
        let dec = e.sub(n, one);
        let q = e.udiv(dec, m);
        let inc = e.add(q, one);
        let is_zero = e.icmp(llvm::ICmpPredicate::Eq, n, zero);
        let v = e.select(is_zero, zero, inc);
        e.done(v)
    }
}

/// `floordivs(n, m)`：异号且 `n != 0` 时 `-1 - (x - n) / m`（`x = m < 0 ? 1 : -1`），否则 `n / m`
struct FloorDivS(LlvmTypes);
impl<'a> Rule<'a> for FloorDivS {
    type Root = index::FloorDivSOp;
    fn rewrite(&self, r: &index::FloorDivSOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use llvm::ICmpPredicate::{Ne, Slt};
        let mut e = Expand::new(rw, op, self.0.index(ctx));
        let (n, m) = (e.arg(r.lhs), e.arg(r.rhs));
        let (zero, one, minus_one) = (e.constant(0), e.constant(1), e.constant(-1));
        let m_neg = e.icmp(Slt, m, zero);
        let x = e.select(m_neg, one, minus_one);
        let x_minus_n = e.sub(x, n);
        let q = e.sdiv(x_minus_n, m);
        let neg = e.sub(minus_one, q);
        let pos = e.sdiv(n, m);
        let n_neg = e.icmp(Slt, n, zero);
        let opposite = e.icmp(Ne, n_neg, m_neg);
        let nonzero = e.icmp(Ne, n, zero);
        let c = e.and(opposite, nonzero);
        let v = e.select(c, neg, pos);
        e.done(v)
    }
}
