//! `IndexToLlvm`：index 方言 → llvm 方言（对应 MLIR 的 `-convert-index-to-llvm`）。`index` 按 [`LlvmTypes`] 换成整数。
//!
//! 一对一的：加减乘、有 / 无符号除余、与或异或、移位、`maxs` / `mins` 等 → 同义的 llvm op 或 intrinsic；
//! `cmp` → `llvm.icmp`；`constant` / `bool.constant` → `llvm.mlir.constant`；`sizeof` → `index` 位宽的常量；
//! `casts` / `castu` → `sext` / `zext` / `trunc`（位宽相同时不变）。
//! 展开的：`ceildivs` / `ceildivu` / `floordivs`（与 MLIR 相同的式子，见各规则）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`super::Split`]）。

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{index, llvm};
use StaticSingleAssignment;

use super::{Cast, Lowering, LlvmTypes};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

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

impl Pass for IndexToLlvm {
    fn name(&self) -> &str {
        "convert-index-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

fn register(t: &mut RuleTable, ty: LlvmTypes) {
    t.add(Add(ty)).add(Sub(ty)).add(Mul(ty)).add(DivS(ty)).add(DivU(ty)).add(RemS(ty)).add(RemU(ty));
    t.add(And(ty)).add(Or(ty)).add(XOr(ty)).add(Shl(ty)).add(ShrS(ty)).add(ShrU(ty));
    t.add(MaxS(ty)).add(MaxU(ty)).add(MinS(ty)).add(MinU(ty));
    t.add(Cmp(ty)).add(Constant(ty)).add(BoolConstant(ty)).add(SizeOf(ty)).add(CastS(ty)).add(CastU(ty));
    t.add(CeilDivS(ty)).add(CeilDivU(ty)).add(FloorDivS(ty));
}

/// 在根 op 之前出 llvm op 的小工具（整数都是 `index` 转成的类型）
struct Emit<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: OpId,
    ty: Ty,
}

impl<'r, 's, 'a> Emit<'r, 's, 'a> {
    fn new(rw: &'r mut Rewriter<'s, 'a>, t: &LlvmTypes, at: OpId) -> Self {
        Self { rw, at, ty: t.index() }
    }

    fn arg(&mut self, v: ValueId) -> ValueId {
        let ty = self.ty.clone();
        Cast::to(self.rw, v, &ty, self.at)
    }

    fn int(&mut self, v: i64) -> ValueId {
        let res = self.ty.clone();
        Cast::make(self.rw, self.at, &llvm::ConstantOp { value: Attribute::of_int(v as i128, res.clone()), res: self.rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
    }

    fn icmp(&mut self, predicate: llvm::ICmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.at, &llvm::ICmpOp { lhs, rhs, predicate, res: Ty::I1, ..Default::default() })
    }

    fn add(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.ty.clone();
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::make(self.rw, self.at, &llvm::AddOp { lhs, rhs, res: h_res, ..Default::default() })
    }

    fn sub(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.ty.clone();
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::make(self.rw, self.at, &llvm::SubOp { lhs, rhs, res: h_res, ..Default::default() })
    }

    fn sdiv(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.ty.clone();
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::make(self.rw, self.at, &llvm::SDivOp { lhs, rhs, res: h_res, ..Default::default() })
    }

    fn select(&mut self, condition: ValueId, t: ValueId, f: ValueId) -> ValueId {
        let res = self.ty.clone();
        let h_res = self.rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::make(self.rw, self.at, &llvm::SelectOp { condition, true_value: t, false_value: f, res: h_res, ..Default::default() })
    }

    fn and1(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        Cast::make(self.rw, self.at, &llvm::AndOp { lhs, rhs, res: Ty::I1, ..Default::default() })
    }

    fn done(self, v: ValueId) -> bool {
        Cast::replace(self.rw, self.at, &[v]);
        true
    }
}

/// 一个二元 index op 换成同义的 llvm op（`$op { lhs, rhs, res }`）
struct Add(LlvmTypes);
impl<'a> Rule<'a> for Add {
    type Root = index::AddOp;
    fn rewrite(&self, r: &index::AddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs) = (e.arg(r.lhs), e.arg(r.rhs));
        let v = e.add(lhs, rhs);
        e.done(v)
    }
}

struct Sub(LlvmTypes);
impl<'a> Rule<'a> for Sub {
    type Root = index::SubOp;
    fn rewrite(&self, r: &index::SubOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs) = (e.arg(r.lhs), e.arg(r.rhs));
        let v = e.sub(lhs, rhs);
        e.done(v)
    }
}

struct Mul(LlvmTypes);
impl<'a> Rule<'a> for Mul {
    type Root = index::MulOp;
    fn rewrite(&self, r: &index::MulOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::MulOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct DivS(LlvmTypes);
impl<'a> Rule<'a> for DivS {
    type Root = index::DivSOp;
    fn rewrite(&self, r: &index::DivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs) = (e.arg(r.lhs), e.arg(r.rhs));
        let v = e.sdiv(lhs, rhs);
        e.done(v)
    }
}

struct DivU(LlvmTypes);
impl<'a> Rule<'a> for DivU {
    type Root = index::DivUOp;
    fn rewrite(&self, r: &index::DivUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::UDivOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct RemS(LlvmTypes);
impl<'a> Rule<'a> for RemS {
    type Root = index::RemSOp;
    fn rewrite(&self, r: &index::RemSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::SRemOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct RemU(LlvmTypes);
impl<'a> Rule<'a> for RemU {
    type Root = index::RemUOp;
    fn rewrite(&self, r: &index::RemUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::URemOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct And(LlvmTypes);
impl<'a> Rule<'a> for And {
    type Root = index::AndOp;
    fn rewrite(&self, r: &index::AndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::AndOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct Or(LlvmTypes);
impl<'a> Rule<'a> for Or {
    type Root = index::OrOp;
    fn rewrite(&self, r: &index::OrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::OrOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct XOr(LlvmTypes);
impl<'a> Rule<'a> for XOr {
    type Root = index::XOrOp;
    fn rewrite(&self, r: &index::XOrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::XOrOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct Shl(LlvmTypes);
impl<'a> Rule<'a> for Shl {
    type Root = index::ShlOp;
    fn rewrite(&self, r: &index::ShlOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::ShlOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct ShrS(LlvmTypes);
impl<'a> Rule<'a> for ShrS {
    type Root = index::ShrSOp;
    fn rewrite(&self, r: &index::ShrSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::AShrOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct ShrU(LlvmTypes);
impl<'a> Rule<'a> for ShrU {
    type Root = index::ShrUOp;
    fn rewrite(&self, r: &index::ShrUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::LShrOp { lhs, rhs, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct MaxS(LlvmTypes);
impl<'a> Rule<'a> for MaxS {
    type Root = index::MaxSOp;
    fn rewrite(&self, r: &index::MaxSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (a, b, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::SMaxOp { a, b, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct MaxU(LlvmTypes);
impl<'a> Rule<'a> for MaxU {
    type Root = index::MaxUOp;
    fn rewrite(&self, r: &index::MaxUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (a, b, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::UMaxOp { a, b, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct MinS(LlvmTypes);
impl<'a> Rule<'a> for MinS {
    type Root = index::MinSOp;
    fn rewrite(&self, r: &index::MinSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (a, b, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::SMinOp { a, b, res: h_res, ..Default::default() });
        e.done(v)
    }
}

struct MinU(LlvmTypes);
impl<'a> Rule<'a> for MinU {
    type Root = index::MinUOp;
    fn rewrite(&self, r: &index::MinUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (a, b, res) = (e.arg(r.lhs), e.arg(r.rhs), e.ty.clone());
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let v = Cast::make(e.rw, op, &llvm::UMinOp { a, b, res: h_res, ..Default::default() });
        e.done(v)
    }
}

/// index.cmp → llvm.icmp
struct Cmp(LlvmTypes);
impl<'a> Rule<'a> for Cmp {
    type Root = index::CmpOp;
    fn rewrite(&self, r: &index::CmpOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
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
        let mut e = Emit::new(rw, &self.0, op);
        let (lhs, rhs) = (e.arg(r.lhs), e.arg(r.rhs));
        let v = e.icmp(p, lhs, rhs);
        e.done(v)
    }
}

/// index.constant → llvm.mlir.constant
struct Constant(LlvmTypes);
impl<'a> Rule<'a> for Constant {
    type Root = index::ConstantOp;
    fn rewrite(&self, r: &index::ConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let res = self.0.index();
        let value = match r.value.as_i64() {
            // 截成 index 位宽、按有符号读（同 MLIR `ConvertIndexConstant`：`value.trunc(width)`）
            Some(v) => {
                let width = res.bit_width().unwrap_or(64);
                let v = i128::from(v);
                let v = if width < 64 {
                    let m = v.rem_euclid(1i128 << width);
                    if m >= 1i128 << (width - 1) { m - (1i128 << width) } else { m }
                } else {
                    v
                };
                Attribute::of_int(v, res.clone())
            }
            None => self.0.convert_attr(&r.value),
        };
        Cast::replace_with(rw, op, &llvm::ConstantOp { value, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
    }
}

/// index.bool.constant → llvm.mlir.constant : i1
struct BoolConstant(LlvmTypes);
impl<'a> Rule<'a> for BoolConstant {
    type Root = index::BoolConstantOp;
    fn rewrite(&self, r: &index::BoolConstantOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        Cast::replace_with(rw, op, &llvm::ConstantOp { value: self.0.convert_attr(&r.value), res: Ty::I1, ..Default::default() })
    }
}

/// index.sizeof → `index` 位宽的常量
struct SizeOf(LlvmTypes);
impl<'a> Rule<'a> for SizeOf {
    type Root = index::SizeOfOp;
    fn rewrite(&self, _: &index::SizeOfOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let v = e.int(i64::from(self.0.index_bits()));
        e.done(v)
    }
}

/// `casts` / `castu`：`index` 一侧换成整数后按位宽扩展 / 截断
fn cast(rw: &mut Rewriter<'_, '_>, t: &LlvmTypes, input: ValueId, out: Ty, signed: bool, op: OpId) -> bool {
    let arg = Cast::operand(rw, t, input, op);
    let arg_ty = rw.ssa().value(arg).ty();
    let res = t.convert(out);
    let (Some(from), Some(to)) = (arg_ty.bit_width(), res.bit_width()) else { return false };
    if from == to {
        Cast::replace(rw, op, &[arg]);
        return true;
    }
    if from > to {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        return Cast::replace_with(rw, op, &llvm::TruncOp { arg, res: h_res, ..Default::default() });
    }
    if signed {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::SExtOp { arg, res: h_res, ..Default::default() })
    } else {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&res);
        Cast::replace_with(rw, op, &llvm::ZExtOp { arg, res: h_res, ..Default::default() })
    }
}

struct CastS(LlvmTypes);
impl<'a> Rule<'a> for CastS {
    type Root = index::CastSOp;
    fn rewrite(&self, r: &index::CastSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = rw.ssa().cfg().interners().legacy_type(r.output).clone();
        cast(rw, &self.0, r.input, &h2, true, op)
    }
}

struct CastU(LlvmTypes);
impl<'a> Rule<'a> for CastU {
    type Root = index::CastUOp;
    fn rewrite(&self, r: &index::CastUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = rw.ssa().cfg().interners().legacy_type(r.output).clone();
        cast(rw, &self.0, r.input, &h1, false, op)
    }
}

/// `ceildivs(n, m)`：同号且 `n != 0` 时 `(n + x) / m + 1`（`x = m > 0 ? -1 : 1`），否则 `-((-n) / m)`
struct CeilDivS(LlvmTypes);
impl<'a> Rule<'a> for CeilDivS {
    type Root = index::CeilDivSOp;
    fn rewrite(&self, r: &index::CeilDivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use llvm::ICmpPredicate::{Eq, Ne, Sgt};
        let mut e = Emit::new(rw, &self.0, op);
        let (n, m) = (e.arg(r.lhs), e.arg(r.rhs));
        let (zero, one, minus_one) = (e.int(0), e.int(1), e.int(-1));
        let m_pos = e.icmp(Sgt, m, zero);
        let x = e.select(m_pos, minus_one, one);
        let n_plus_x = e.add(n, x);
        let q = e.sdiv(n_plus_x, m);
        let pos = e.add(q, one);
        let neg_n = e.sub(zero, n);
        let neg_q = e.sdiv(neg_n, m);
        let neg = e.sub(zero, neg_q);
        let n_pos = e.icmp(Sgt, n, zero);
        let same = Cast::make(e.rw, op, &llvm::ICmpOp { lhs: n_pos, rhs: m_pos, predicate: Eq, res: Ty::I1, ..Default::default() });
        let nonzero = e.icmp(Ne, n, zero);
        let c = e.and1(same, nonzero);
        let v = e.select(c, pos, neg);
        e.done(v)
    }
}

/// `ceildivu(n, m)`：`n == 0 ? 0 : (n - 1) / m + 1`
struct CeilDivU(LlvmTypes);
impl<'a> Rule<'a> for CeilDivU {
    type Root = index::CeilDivUOp;
    fn rewrite(&self, r: &index::CeilDivUOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, &self.0, op);
        let (n, m) = (e.arg(r.lhs), e.arg(r.rhs));
        let (zero, one) = (e.int(0), e.int(1));
        let dec = e.sub(n, one);
        let res = e.ty.clone();
        let h_res = e.rw.ssa().cfg().interners().legacy_ty(&res);
        let q = Cast::make(e.rw, op, &llvm::UDivOp { lhs: dec, rhs: m, res: h_res, ..Default::default() });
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
    fn rewrite(&self, r: &index::FloorDivSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use llvm::ICmpPredicate::{Ne, Slt};
        let mut e = Emit::new(rw, &self.0, op);
        let (n, m) = (e.arg(r.lhs), e.arg(r.rhs));
        let (zero, one, minus_one) = (e.int(0), e.int(1), e.int(-1));
        let m_neg = e.icmp(Slt, m, zero);
        let x = e.select(m_neg, one, minus_one);
        let x_minus_n = e.sub(x, n);
        let q = e.sdiv(x_minus_n, m);
        let neg = e.sub(minus_one, q);
        let pos = e.sdiv(n, m);
        let n_neg = e.icmp(Slt, n, zero);
        let opposite = Cast::make(e.rw, op, &llvm::ICmpOp { lhs: n_neg, rhs: m_neg, predicate: Ne, res: Ty::I1, ..Default::default() });
        let nonzero = e.icmp(Ne, n, zero);
        let c = e.and1(opposite, nonzero);
        let v = e.select(c, neg, pos);
        e.done(v)
    }
}
