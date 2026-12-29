//! `ArithToEmitC`：arith 方言 → emitc 方言（MLIR 的 `-convert-arith-to-emitc`，`ArithToEmitC.cpp`）。
//!
//! 类型按 [`EmitcTypes`] 转（`index` → `!emitc.size_t`）。整数运算按 C 的语义调整有无符号：没有 `nsw` 的加减乘、
//! 位运算、无符号除余与无符号移位在无符号类型上做，前后用 `emitc.cast` 转；移位另外判断移位量不超过位宽（超过给 0，
//! 包在一个 `emitc.expression` 里）。浮点比较按有序 / 无序补上 NaN 判断。转不了的 op 报错（arith 是非法方言）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Signedness, Ty, TypeData, ValueId};
use mlirformat::dialects::{arith, emitc};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::OverflowFlags;

use super::emitc_lower::{EmitcTypes, adapt, is_pointer_wide, is_supported_float, is_supported_int, with_signedness};
use super::{Cast, Lowering};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// arith → emitc
pub struct ArithToEmitC {
    lowering: Lowering,
}

impl Default for ArithToEmitC {
    fn default() -> Self {
        let mut t = RuleTable::new();
        add_rules(&mut t);
        Self { lowering: Lowering::new(t, &["arith"]).target("emitc") }
    }
}

impl ArithToEmitC {
    pub fn new() -> Self {
        Self::default()
    }

    /// 转换规则表：外部扩展在这里登记自己的规则
    pub fn rules_mut(&mut self) -> &mut RuleTable {
        self.lowering.rules_mut()
    }
}

impl Pass for ArithToEmitC {
    fn name(&self) -> &str {
        "convert-arith-to-emitc"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

/// 登记上游 `populateArithToEmitCPatterns` 的全部规则
pub(super) fn add_rules(t: &mut RuleTable) {
    t.add(ConstantRule)
        .add(AddFRule)
        .add(DivFRule)
        .add(DivSIRule)
        .add(MulFRule)
        .add(RemSIRule)
        .add(SubFRule)
        .add(DivUIRule)
        .add(RemUIRule)
        .add(AddIRule)
        .add(MulIRule)
        .add(SubIRule)
        .add(AndIRule)
        .add(OrIRule)
        .add(XOrIRule)
        .add(ShLIRule)
        .add(ShRSIRule)
        .add(ShRUIRule)
        .add(CmpFRule)
        .add(CmpIRule)
        .add(NegFRule)
        .add(SelectRule)
        .add(TruncIRule)
        .add(ExtSIRule)
        .add(ExtUIRule)
        .add(IndexCastRule)
        .add(IndexCastUIRule)
        .add(SIToFPRule)
        .add(UIToFPRule)
        .add(FPToSIRule)
        .add(FPToUIRule)
        .add(ExtFRule)
        .add(TruncFRule);
}

/// arith 的类型转换带 `index` → `!emitc.size_t`
fn convert(t: Ty) -> Option<Ty> {
    EmitcTypes::SIZE_T.convert(t)
}

/// 操作数换成转换后的类型（上游 adaptor 的操作数）
fn operand(rw: &mut Rewriter<'_, '_>, v: ValueId, before: OpId) -> Option<ValueId> {
    let t = convert(rw.ssa().value(v).ty())?;
    Some(Cast::to(rw, v, &t, before))
}

/// 第一个结果转换后的类型
fn result_ty(rw: &Rewriter<'_, '_>, op: OpId) -> Option<Ty> {
    convert(rw.ssa().value(rw.ssa().op(op).result(0)).ty())
}

fn value(rw: &Rewriter<'_, '_>, o: OpId) -> ValueId {
    rw.ssa().op(o).result(0)
}

fn is_i1(t: Ty) -> bool {
    matches!(t, TypeData::Integer { width: 1, .. })
}

fn constant(rw: &mut Rewriter<'_, '_>, attr: Attr, result: Ty, before: OpId) -> ValueId {
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&result);
    let c = rw.create(&emitc::ConstantOp { value: attr, result: result_ty, ..Default::default() }, before);
    value(rw, c)
}


/// 上游 `ArithOpConversion`：结果类型转换后建同样的 emitc 二元 op
fn plain(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, make: impl FnOnce(&mut Rewriter<'_, '_>, ValueId, ValueId, Ty) -> OpId) -> bool {
    let Some(ty) = result_ty(rw, op) else { return false };
    let (Some(l), Some(r)) = (operand(rw, lhs, op), operand(rw, rhs, op)) else { return false };
    let n = make(rw, l, r, ty);
    let v = value(rw, n);
    Cast::replace(rw, op, &[v]);
    true
}

/// 在 `arith_ty` 上算（操作数与结果按需 `emitc.cast`），结果转回 `ty`
fn in_type(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, arith_ty: Ty, ty: Ty, make: impl FnOnce(&mut Rewriter<'_, '_>, ValueId, ValueId) -> OpId) -> bool {
    let l = adapt(rw, lhs, arith_ty, op);
    let r = adapt(rw, rhs, arith_ty, op);
    let n = make(rw, l, r);
    let res = value(rw, n);
    let res = adapt(rw, res, ty, op);
    Cast::replace(rw, op, &[res]);
    true
}

/// 上游 `IntegerOpConversion`：没有 `nsw` 的有符号 / 无符号性不定的整数在无符号类型上算
fn integer(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, flags: OverflowFlags, make: impl FnOnce(&mut Rewriter<'_, '_>, ValueId, ValueId, Ty) -> OpId) -> bool {
    let Some(ty) = result_ty(rw, op) else { return false };
    if !(matches!(&ty, TypeData::Integer { .. }) || is_pointer_wide(&ty)) || is_i1(&ty) {
        return false;
    }
    let (Some(l), Some(r)) = (operand(rw, lhs, op), operand(rw, rhs, op)) else { return false };
    let arith_ty = match &ty {
        TypeData::Integer { signedness: Signedness::Signless | Signedness::Signed, width } if !flags.contains(OverflowFlags::NSW) => TypeData::Integer { signedness: Signedness::Unsigned, width: *width },
        t => t.clone(),
    };
    let t2 = arith_ty.clone();
    in_type(rw, op, l, r, &arith_ty, &ty, |rw, l, r| make(rw, l, r, t2))
}

/// 上游 `BitwiseOpConversion`：i1 直接做，其余在无符号类型上做
fn bitwise(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, make: impl FnOnce(&mut Rewriter<'_, '_>, ValueId, ValueId, Ty) -> OpId) -> bool {
    let Some(ty) = result_ty(rw, op) else { return false };
    if !matches!(&ty, TypeData::Integer { .. }) {
        return false;
    }
    let (Some(l), Some(r)) = (operand(rw, lhs, op), operand(rw, rhs, op)) else { return false };
    if is_i1(&ty) {
        let n = make(rw, l, r, ty);
        let v = value(rw, n);
        Cast::replace(rw, op, &[v]);
        return true;
    }
    let arith_ty = with_signedness(&ty, true);
    let t2 = arith_ty.clone();
    in_type(rw, op, l, r, &arith_ty, &ty, |rw, l, r| make(rw, l, r, t2))
}

/// 上游 `BinaryUIOpConversion`：在无符号类型上做（无符号除、余）
fn binary_ui(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, make: impl FnOnce(&mut Rewriter<'_, '_>, ValueId, ValueId, Ty) -> OpId) -> bool {
    let Some(ty) = result_ty(rw, op) else { return false };
    if !matches!(&ty, TypeData::Integer { .. }) {
        return false;
    }
    let (Some(l), Some(r)) = (operand(rw, lhs, op), operand(rw, rhs, op)) else { return false };
    let arith_ty = with_signedness(&ty, true);
    let t2 = arith_ty.clone();
    in_type(rw, op, l, r, &arith_ty, &ty, |rw, l, r| make(rw, l, r, t2))
}

/// 上游 `ShiftOpConversion`：`(rhs < 位宽) ? lhs op rhs : 0`，包在一个 `emitc.expression` 里；位宽对 `size_t` 一类是
/// `8 * sizeof(8)`
fn shift(rw: &mut Rewriter<'_, '_>, op: OpId, lhs: ValueId, rhs: ValueId, unsigned: bool, make: impl FnOnce(&mut Rewriter<'_, '_>, ValueId, ValueId, Ty, At) -> OpId) -> bool {
    let Some(ty) = result_ty(rw, op) else { return false };
    if !(matches!(&ty, TypeData::Integer { .. }) || is_pointer_wide(&ty)) || is_i1(&ty) {
        return false;
    }
    let (Some(l), Some(r)) = (operand(rw, lhs, op), operand(rw, rhs, op)) else { return false };
    let arith_ty = with_signedness(&ty, unsigned);
    let l = adapt(rw, l, &arith_ty, op);
    let rhs_ty = with_signedness(rw.ty_of(r), true);
    let r = adapt(rw, r, &rhs_ty, op);
    let width = if is_pointer_wide(&ty) {
        let eight = constant(rw, Attribute::of_int(8, Ty::INDEX), rhs_ty.clone(), op);
        let result_ty: Vec<Ty> = (&vec![rhs_ty.clone()]).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let call = rw.create(&emitc::CallOpaqueOp { callee: String::from("sizeof"), arg_operands: vec![eight], result: result_ty, ..Default::default() }, op);
        let size = value(rw, call);
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&rhs_ty);
        let m = rw.create(&emitc::MulOp { lhs: eight, rhs: size, result: result_ty, ..Default::default() }, op);
        value(rw, m)
    } else {
        let TypeData::Integer { width, .. } = ty else { return false };
        constant(rw, Attribute::of_int(width.into(), rhs_ty.clone()), rhs_ty.clone(), op)
    };
    let cmp = rw.create(&emitc::CmpOp { predicate: emitc::CmpPredicate::lt, lhs: r, rhs: width, result: Ty::I1, ..Default::default() }, op);
    let excess = value(rw, cmp);
    let zero = if matches!(&arith_ty, TypeData::Integer { .. }) { Attribute::of_int(0, arith_ty.clone()) } else { Attribute::of_int(0, Ty::INDEX) };
    let poison = constant(rw, zero, arith_ty.clone(), op);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&arith_ty);
    let e = rw.create(&emitc::ExpressionOp { defs: vec![l, r, excess, poison], result: result_ty, ..Default::default() }, op);
    let region = rw.ssa().op(e).regions()[0];
    let b = rw.add_block(region);
    let args: Vec<ValueId> = [arith_ty.clone(), rhs_ty, Ty::I1, arith_ty.clone()].into_iter().map(|t| { let h_ty = rw.ssa().cfg().interners().legacy_ty(&t); rw.add_arg(b, h_ty) }).collect();
    let n = make(rw, args[0], args[1], arith_ty.clone(), At::End(b));
    let res = value(rw, n);
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&arith_ty);
    let c = rw.create_at(&emitc::ConditionalOp { condition: args[2], true_value: res, false_value: args[3], result: result_ty, ..Default::default() }, At::End(b));
    let c = value(rw, c);
    rw.create_at(&emitc::YieldOp { result: Some(c), ..Default::default() }, At::End(b));
    let ev = value(rw, e);
    let out = adapt(rw, ev, &ty, op);
    Cast::replace(rw, op, &[out]);
    true
}


/// 上游 `CastConversion`：整数之间（含 `size_t` 一类）的转换；`unsigned` 为零扩展一类
fn int_cast(rw: &mut Rewriter<'_, '_>, op: OpId, input: ValueId, unsigned: bool) -> bool {
    let Some(ret) = result_ty(rw, op) else { return false };
    if !(matches!(&ret, TypeData::Integer { .. }) || is_pointer_wide(&ret)) {
        return false;
    }
    let Some(input) = operand(rw, input, op) else { return false };
    let in_ty = rw.ty_of(input);
    if !(matches!(&in_ty, TypeData::Integer { .. }) || is_pointer_wide(&in_ty)) || (is_i1(&in_ty) && !unsigned) {
        return false;
    }
    if is_i1(&ret) {
        let attr_ty = if is_pointer_wide(&in_ty) { Ty::INDEX } else { in_ty.clone() };
        let one = constant(rw, Attribute::of_int(1, attr_ty), in_ty.clone(), op);
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&in_ty);
        let and = rw.create(&emitc::BitwiseAndOp { lhs: input, rhs: one, result: result_ty, ..Default::default() }, op);
        let and = value(rw, and);
        return Cast::replace_with(rw, op, &emitc::CastOp { source: and, dest: rw.ssa().cfg().interners().legacy_ty(&ret), ..Default::default() });
    }
    let trunc = matches!((&in_ty, &ret), (TypeData::Integer { width: a, .. }, TypeData::Integer { width: b, .. }) if a > b);
    let unsigned = unsigned || trunc;
    let dest = with_signedness(&ret, unsigned);
    let src = with_signedness(&in_ty, unsigned);
    let actual = adapt(rw, input, &src, op);
    let dest_ty = rw.ssa().cfg().interners().legacy_ty(&dest);
    let c = rw.create(&emitc::CastOp { source: actual, dest: dest_ty, ..Default::default() }, op);
    let c = value(rw, c);
    let out = adapt(rw, c, &ret, op);
    Cast::replace(rw, op, &[out]);
    true
}

/// 上游 `ItoFCastOpConversion`：`unsigned` 时先转成同宽的无符号整数
fn int_to_float(rw: &mut Rewriter<'_, '_>, op: OpId, input: ValueId, unsigned: bool) -> bool {
    let Some(input) = operand(rw, input, op) else { return false };
    let in_ty = rw.ty_of(input);
    if !is_supported_int(&in_ty) {
        return false;
    }
    let Some(dst) = result_ty(rw, op) else { return false };
    if !is_supported_float(&dst) {
        return false;
    }
    let mut v = input;
    if unsigned && let TypeData::Integer { width, .. } = in_ty {
        let actual = TypeData::Integer { signedness: Signedness::Unsigned, width: *width };
        if actual != *in_ty {
            let dest_ty = rw.ssa().cfg().interners().legacy_ty(&actual);
            let c = rw.create(&emitc::CastOp { source: v, dest: dest_ty, ..Default::default() }, op);
            v = value(rw, c);
        }
    }
    Cast::replace_with(rw, op, &emitc::CastOp { source: v, dest: rw.ssa().cfg().interners().legacy_ty(&dst), ..Default::default() })
}

/// 上游 `FtoICastOpConversion`：`unsigned` 时先转成同宽的无符号整数再转回
fn float_to_int(rw: &mut Rewriter<'_, '_>, op: OpId, input: ValueId, unsigned: bool) -> bool {
    let Some(input) = operand(rw, input, op) else { return false };
    if !is_supported_float(rw.ty_of(input)) {
        return false;
    }
    let Some(dst) = result_ty(rw, op) else { return false };
    let TypeData::Integer { width, .. } = dst else { return false };
    if !is_supported_int(&dst) || width == 1 {
        return false;
    }
    let actual = if unsigned { TypeData::Integer { signedness: Signedness::Unsigned, width } } else { dst.clone() };
    let dest_ty = rw.ssa().cfg().interners().legacy_ty(&actual);
    let c = rw.create(&emitc::CastOp { source: input, dest: dest_ty, ..Default::default() }, op);
    let mut v = value(rw, c);
    if unsigned {
        let dest_ty = rw.ssa().cfg().interners().legacy_ty(&dst);
        let c = rw.create(&emitc::CastOp { source: v, dest: dest_ty, ..Default::default() }, op);
        v = value(rw, c);
    }
    Cast::replace(rw, op, &[v]);
    true
}

/// 上游 `FpCastOpConversion`：浮点之间；带舍入方式的不转
fn float_cast(rw: &mut Rewriter<'_, '_>, op: OpId, input: ValueId) -> bool {
    let Some(input) = operand(rw, input, op) else { return false };
    if !is_supported_float(rw.ty_of(input)) {
        return false;
    }
    let Some(dst) = result_ty(rw, op) else { return false };
    if !is_supported_float(&dst) {
        return false;
    }
    Cast::replace_with(rw, op, &emitc::CastOp { source: input, dest: rw.ssa().cfg().interners().legacy_ty(&dst), ..Default::default() })
}

struct ConstantRule;

impl<'a> Rule<'a> for ConstantRule {
    type Root = arith::Constant;

    fn rewrite(&self, r: &arith::Constant, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if rw.ssa().cfg().interners().legacy_type(r.result).shaped().is_some_and(|s| s.kind == mlircontext::ShapedKind::MemRef) {
            return false;
        }
        let Some(ty) = convert(rw.ssa().cfg().interners().legacy_type(r.result)) else { return false };
        Cast::replace_with(rw, op, &emitc::ConstantOp { value: r.value.clone(), result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() })
    }
}


/// `arith.addf` → `emitc.add`
struct AddFRule;

impl<'a> Rule<'a> for AddFRule {
    type Root = arith::AddF;

    fn rewrite(&self, r: &arith::AddF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        plain(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::AddOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.divf` → `emitc.div`
struct DivFRule;

impl<'a> Rule<'a> for DivFRule {
    type Root = arith::DivF;

    fn rewrite(&self, r: &arith::DivF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        plain(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::DivOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.divsi` → `emitc.div`
struct DivSIRule;

impl<'a> Rule<'a> for DivSIRule {
    type Root = arith::DivSI;

    fn rewrite(&self, r: &arith::DivSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        plain(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::DivOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.mulf` → `emitc.mul`
struct MulFRule;

impl<'a> Rule<'a> for MulFRule {
    type Root = arith::MulF;

    fn rewrite(&self, r: &arith::MulF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        plain(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::MulOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.remsi` → `emitc.rem`
struct RemSIRule;

impl<'a> Rule<'a> for RemSIRule {
    type Root = arith::RemSI;

    fn rewrite(&self, r: &arith::RemSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        plain(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::RemOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.subf` → `emitc.sub`
struct SubFRule;

impl<'a> Rule<'a> for SubFRule {
    type Root = arith::SubF;

    fn rewrite(&self, r: &arith::SubF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        plain(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::SubOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.divui` → 无符号类型上的 `emitc.div`
struct DivUIRule;

impl<'a> Rule<'a> for DivUIRule {
    type Root = arith::DivUI;

    fn rewrite(&self, r: &arith::DivUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary_ui(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::DivOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.remui` → 无符号类型上的 `emitc.rem`
struct RemUIRule;

impl<'a> Rule<'a> for RemUIRule {
    type Root = arith::RemUI;

    fn rewrite(&self, r: &arith::RemUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        binary_ui(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::RemOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.addi` → `emitc.add`（没有 nsw 时在无符号类型上做）
struct AddIRule;

impl<'a> Rule<'a> for AddIRule {
    type Root = arith::AddI;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        integer(rw, op, r.lhs, r.rhs, r.overflow_flags, |rw, l, r, t| rw.create(&emitc::AddOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.muli` → `emitc.mul`（没有 nsw 时在无符号类型上做）
struct MulIRule;

impl<'a> Rule<'a> for MulIRule {
    type Root = arith::MulI;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        integer(rw, op, r.lhs, r.rhs, r.overflow_flags, |rw, l, r, t| rw.create(&emitc::MulOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.subi` → `emitc.sub`（没有 nsw 时在无符号类型上做）
struct SubIRule;

impl<'a> Rule<'a> for SubIRule {
    type Root = arith::SubI;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        integer(rw, op, r.lhs, r.rhs, r.overflow_flags, |rw, l, r, t| rw.create(&emitc::SubOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.andi` → `emitc.bitwise_and`
struct AndIRule;

impl<'a> Rule<'a> for AndIRule {
    type Root = arith::AndI;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::BitwiseAndOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.ori` → `emitc.bitwise_or`
struct OrIRule;

impl<'a> Rule<'a> for OrIRule {
    type Root = arith::OrI;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::BitwiseOrOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.xori` → `emitc.bitwise_xor`
struct XOrIRule;

impl<'a> Rule<'a> for XOrIRule {
    type Root = arith::XOrI;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        bitwise(rw, op, r.lhs, r.rhs, |rw, l, r, t| rw.create(&emitc::BitwiseXorOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, op))
    }
}

/// `arith.shli` → `emitc.bitwise_left_shift`（带移位量检查）
struct ShLIRule;

impl<'a> Rule<'a> for ShLIRule {
    type Root = arith::ShLI;

    fn rewrite(&self, r: &arith::ShLI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, r.lhs, r.rhs, true, |rw, l, r, t, at| rw.create_at(&emitc::BitwiseLeftShiftOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, at))
    }
}

/// `arith.shrsi` → `emitc.bitwise_right_shift`（带移位量检查）
struct ShRSIRule;

impl<'a> Rule<'a> for ShRSIRule {
    type Root = arith::ShRSI;

    fn rewrite(&self, r: &arith::ShRSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, r.lhs, r.rhs, false, |rw, l, r, t, at| rw.create_at(&emitc::BitwiseRightShiftOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, at))
    }
}

/// `arith.shrui` → `emitc.bitwise_right_shift`（带移位量检查）
struct ShRUIRule;

impl<'a> Rule<'a> for ShRUIRule {
    type Root = arith::ShRUI;

    fn rewrite(&self, r: &arith::ShRUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        shift(rw, op, r.lhs, r.rhs, true, |rw, l, r, t, at| rw.create_at(&emitc::BitwiseRightShiftOp { lhs: l, rhs: r, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, at))
    }
}

/// `arith.trunci` → `emitc.cast`
struct TruncIRule;

impl<'a> Rule<'a> for TruncIRule {
    type Root = arith::TruncI;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_cast(rw, op, r.input, true)
    }
}

/// `arith.extsi` → `emitc.cast`
struct ExtSIRule;

impl<'a> Rule<'a> for ExtSIRule {
    type Root = arith::ExtSI;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_cast(rw, op, r.input, false)
    }
}

/// `arith.extui` → `emitc.cast`
struct ExtUIRule;

impl<'a> Rule<'a> for ExtUIRule {
    type Root = arith::ExtUI;

    fn rewrite(&self, r: &arith::ExtUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_cast(rw, op, r.input, true)
    }
}

/// `arith.indexcast` → `emitc.cast`
struct IndexCastRule;

impl<'a> Rule<'a> for IndexCastRule {
    type Root = arith::IndexCast;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_cast(rw, op, r.input, false)
    }
}

/// `arith.indexcastui` → `emitc.cast`
struct IndexCastUIRule;

impl<'a> Rule<'a> for IndexCastUIRule {
    type Root = arith::IndexCastUI;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_cast(rw, op, r.input, true)
    }
}

/// `arith.sitofp` → `emitc.cast`
struct SIToFPRule;

impl<'a> Rule<'a> for SIToFPRule {
    type Root = arith::SIToFP;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_float(rw, op, r.input, false)
    }
}

/// `arith.uitofp` → `emitc.cast`
struct UIToFPRule;

impl<'a> Rule<'a> for UIToFPRule {
    type Root = arith::UIToFP;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        int_to_float(rw, op, r.input, true)
    }
}

/// `arith.fptosi` → `emitc.cast`
struct FPToSIRule;

impl<'a> Rule<'a> for FPToSIRule {
    type Root = arith::FPToSI;

    fn rewrite(&self, r: &arith::FPToSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        float_to_int(rw, op, r.input, false)
    }
}

/// `arith.fptoui` → `emitc.cast`
struct FPToUIRule;

impl<'a> Rule<'a> for FPToUIRule {
    type Root = arith::FPToUI;

    fn rewrite(&self, r: &arith::FPToUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        float_to_int(rw, op, r.input, true)
    }
}

/// `arith.extf` → `emitc.cast`
struct ExtFRule;

impl<'a> Rule<'a> for ExtFRule {
    type Root = arith::ExtF;

    fn rewrite(&self, r: &arith::ExtF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        float_cast(rw, op, r.input)
    }
}

/// `arith.truncf` → `emitc.cast`（带舍入方式的不转）
struct TruncFRule;

impl<'a> Rule<'a> for TruncFRule {
    type Root = arith::TruncF;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        r.roundingmode.is_none() && float_cast(rw, op, r.input)
    }
}

/// `arith.negf` → `emitc.unary_minus`（只转标量）
struct NegFRule;

impl<'a> Rule<'a> for NegFRule {
    type Root = arith::NegF;

    fn rewrite(&self, r: &arith::NegF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(v) = operand(rw, r.operand, op) else { return false };
        let t = rw.ty_of(v);
        if !is_supported_float(&t) {
            return false;
        }
        Cast::replace_with(rw, op, &emitc::UnaryMinusOp { operand: v, result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() })
    }
}

/// `arith.select` → `emitc.conditional`（条件须是标量 i1）
struct SelectRule;

impl<'a> Rule<'a> for SelectRule {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ty) = result_ty(rw, op) else { return false };
        let (Some(c), Some(t), Some(f)) = (operand(rw, r.condition, op), operand(rw, r.true_value, op), operand(rw, r.false_value, op)) else { return false };
        if !is_i1(rw.ty_of(c)) {
            return false;
        }
        Cast::replace_with(rw, op, &emitc::ConditionalOp { condition: c, true_value: t, false_value: f, result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() })
    }
}

/// `arith.cmpi` → `emitc.cmp`（无符号谓词在无符号类型上比）
struct CmpIRule;

impl<'a> Rule<'a> for CmpIRule {
    type Root = arith::CmpI;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use arith::CmpIPredicate as P;
        use emitc::CmpPredicate as E;
        let (Some(l), Some(rh)) = (operand(rw, r.lhs, op), operand(rw, r.rhs, op)) else { return false };
        let ty = rw.ty_of(l);
        if !(matches!(&ty, TypeData::Integer { .. }) || is_pointer_wide(&ty)) {
            return false;
        }
        let unsigned = matches!(r.predicate, P::ult | P::ule | P::ugt | P::uge);
        let predicate = match r.predicate {
            P::eq => E::eq,
            P::ne => E::ne,
            P::slt | P::ult => E::lt,
            P::sle | P::ule => E::le,
            P::sgt | P::ugt => E::gt,
            P::sge | P::uge => E::ge,
        };
        let arith_ty = with_signedness(&ty, unsigned);
        let l = adapt(rw, l, &arith_ty, op);
        let rh = adapt(rw, rh, &arith_ty, op);
        Cast::replace_with(rw, op, &emitc::CmpOp { predicate, lhs: l, rhs: rh, result: r.result, ..Default::default() })
    }
}

/// `arith.cmpf` → `emitc.cmp`，有序的再与上两边都不是 NaN，无序的或上有一边是 NaN（只转标量）
struct CmpFRule;

impl CmpFRule {
    fn cmp(rw: &mut Rewriter<'_, '_>, op: OpId, predicate: emitc::CmpPredicate, l: ValueId, r: ValueId) -> ValueId {
        let c = rw.create(&emitc::CmpOp { predicate, lhs: l, rhs: r, result: Ty::I1, ..Default::default() }, op);
        value(rw, c)
    }

    /// 两边都不是 NaN（`ordered`）或有一边是 NaN
    fn check(rw: &mut Rewriter<'_, '_>, op: OpId, l: ValueId, r: ValueId, ordered: bool) -> ValueId {
        let p = if ordered { emitc::CmpPredicate::eq } else { emitc::CmpPredicate::ne };
        let a = Self::cmp(rw, op, p, l, l);
        let b = Self::cmp(rw, op, p, r, r);
        let c = if ordered {
            rw.create(&emitc::LogicalAndOp { lhs: a, rhs: b, result: Ty::I1, ..Default::default() }, op)
        } else {
            rw.create(&emitc::LogicalOrOp { lhs: a, rhs: b, result: Ty::I1, ..Default::default() }, op)
        };
        value(rw, c)
    }
}

impl<'a> Rule<'a> for CmpFRule {
    type Root = arith::CmpF;

    fn rewrite(&self, r: &arith::CmpF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use arith::CmpFPredicate as P;
        use emitc::CmpPredicate as E;
        let (Some(l), Some(rh)) = (operand(rw, r.lhs, op), operand(rw, r.rhs, op)) else { return false };
        if !matches!(rw.ty_of(rh), TypeData::Float(_)) {
            return false;
        }
        let (unordered, predicate) = match r.predicate {
            P::AlwaysFalse | P::AlwaysTrue => {
                let v = constant(rw, AttrData::Bool(r.predicate == P::AlwaysTrue), Ty::I1, op);
                rw.replace(op, &[v]);
                return true;
            }
            P::ord | P::uno => {
                let v = Self::check(rw, op, l, rh, r.predicate == P::ord);
                rw.replace(op, &[v]);
                return true;
            }
            P::oeq => (false, E::eq),
            P::ogt => (false, E::gt),
            P::oge => (false, E::ge),
            P::olt => (false, E::lt),
            P::ole => (false, E::le),
            P::one => (false, E::ne),
            P::ueq => (true, E::eq),
            P::ugt => (true, E::gt),
            P::uge => (true, E::ge),
            P::ult => (true, E::lt),
            P::ule => (true, E::le),
            P::une => (true, E::ne),
        };
        let cmp = Self::cmp(rw, op, predicate, l, rh);
        let check = Self::check(rw, op, l, rh, !unordered);
        if unordered {
            Cast::replace_with(rw, op, &emitc::LogicalOrOp { lhs: check, rhs: cmp, result: Ty::I1, ..Default::default() })
        } else {
            Cast::replace_with(rw, op, &emitc::LogicalAndOp { lhs: check, rhs: cmp, result: Ty::I1, ..Default::default() })
        }
    }
}
