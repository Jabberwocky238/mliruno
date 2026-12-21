//! 按值的聚合（结构体、数组）：放不进寄存器，按叶子（标量，见 [`abi::leaves`]）拆开。不是 pass。
//!
//! - 拼（[`assemble`]）：各叶子在寄存器里的值转回叶子的 llvm 类型，从 `llvm.mlir.undef` 起用 `insertvalue` 链拼成
//!   聚合值。`load` 与调用结果这样拼；链只给还没转换的使用者拆，用完没人用了，转换结束时删掉（见 `mod.rs`）。
//! - 拆（[`split`]）：沿 `insertvalue` 链找各叶子（[`leaf_value`]）。`store`、调用的实参、返回值、`extractvalue` 这样拆。
//! - 入口块的聚合参数换成各叶子的参数（[`flatten_entry`]），再拼回聚合值：同 LLVM 把一等聚合实参按叶子逐个传。

use crate::passes::RvXlen;
use alloc::vec::Vec;

use mlircontext::{Attribute, OpId, Type, ValueId};
use mlirformat::dialects::builtin::UnrealizedConversionCast;
use mlirformat::dialects::llvm;
use mlirformat::{At, SsaCfg};

use crate::passes::conversions::llvm_lower::{Ty, leaf_value};
use crate::passes::conversions::{Build, Cast};
use super::{abi, is_aggregate};
use crate::{Rewriter, Rule};

/// 一个叶子：（`insertvalue` / `extractvalue` 的位置，类型，字节偏移）
pub(super) type Leaf = (Vec<i64>, Ty, u64);

/// 聚合类型 `t` 的各叶子；不是聚合为 `None`
pub(super) fn leaves_of<X: crate::passes::RvXlen>(t: &Type<'_>) -> Option<Vec<Leaf>> {
    let ty = Ty::of_xlen::<X::Ptr>(t)?;
    is_aggregate(&ty).then(|| abi::leaves(&ty))
}

/// 聚合值 `v` 的各叶子（llvm 值，`None` 为没填过）；不是 `insertvalue` 链拼出来的为 `None`
pub(super) fn split(ssa: &SsaCfg<'_>, v: ValueId, leaves: &[Leaf]) -> Option<Vec<Option<ValueId>>> {
    leaves.iter().map(|(path, _, _)| leaf_value(ssa, v, path)).collect()
}

/// 同 [`split`]，各叶子都得填过
pub(super) fn split_all(ssa: &SsaCfg<'_>, v: ValueId, leaves: &[Leaf]) -> Option<Vec<ValueId>> {
    split(ssa, v, leaves)?.into_iter().collect()
}

/// `insertvalue` 的位置
fn position(path: &[i64]) -> Attribute<'static> {
    Attribute::dense_array(64, &path[..])
}

/// 各叶子在寄存器里的部分（`parts[i]` 为第 i 个叶子的，见 `Class::parts`）拼成 `ty` 类型的聚合值，插在 `before` 前
pub(super) fn assemble(rw: &mut Rewriter<'_, '_>, before: OpId, ty: &Type<'static>, leaves: &[Leaf], parts: &[Vec<ValueId>]) -> Option<ValueId> {
    let h_res = rw.ssa().interners().legacy_ty(&ty);
    let undef = rw.create(&llvm::UndefOp { res: h_res, ..Default::default() }, before);
    let mut cur = rw.ssa().op(undef).result(0);
    for ((path, lt, _), xs) in leaves.iter().zip(parts) {
        let lty = lt.ir()?;
        let x = match xs[..] {
            [x] => Cast::to(rw, x, &lty, before),
            _ => {
                let h_outputs = alloc::vec![rw.ssa().interners().legacy_ty(&lty)];
                let c = rw.create(&UnrealizedConversionCast { inputs: xs.clone(), outputs: h_outputs, ..Default::default() }, before);
                rw.ssa().op(c).result(0)
            }
        };
        let h_res = rw.ssa().interners().legacy_ty(&ty);
        let ins = rw.create(&llvm::InsertValueOp { container: cur, value: x, position: position(path), res: h_res, ..Default::default() }, before);
        cur = rw.ssa().op(ins).result(0);
    }
    Some(cur)
}

/// 入口块 `entry` 里聚合类型的参数换成各叶子的参数（插在原位置），块开头拼回聚合值顶替原参数
pub(super) fn flatten_entry<X: RvXlen>(b: &mut Build<'_, '_>, entry: mlircontext::BlockId) -> Option<()> {
    let first = b.ssa.block(entry).first_op()?;
    let mut i = 0;
    while i < b.ssa.block(entry).args().len() {
        let a = b.ssa.block(entry).args()[i];
        let ty = b.ty(a);
        let Some(leaves) = leaves_of::<X>(&ty) else {
            i += 1;
            continue;
        };
        let h_res = b.ssa.interners().legacy_ty(&ty);
        let mut cur = b.value(&llvm::UndefOp { res: h_res, ..Default::default() }, At::Before(first));
        for (k, (path, lt, _)) in leaves.iter().enumerate() {
            let h_ty = b.ssa.interners().legacy_ty(&lt.ir()?);
            let x = b.ssa.block_mut(entry).insert_arg(i + 1 + k, h_ty, None);
            cur = b.value(&llvm::InsertValueOp { container: cur, value: x, position: position(path), res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, At::Before(first));
        }
        b.ssa.value_mut(a).replace_uses_if(cur, |_| true);
        b.ssa.block_mut(entry).erase_arg(i);
        i += leaves.len();
    }
    Some(())
}

/// llvm.extractvalue：取到叶子时换成叶子（聚合是 `insertvalue` 链拼出来的）
struct ExtractValue<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for ExtractValue<X> {
    type Root = llvm::ExtractValueOp;

    fn rewrite(&self, r: &llvm::ExtractValueOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 取出的得是叶子：取子聚合时链上更深处的 `insertvalue` 不算数
        if Ty::of_xlen::<X::Ptr>(rw.ssa().interners().legacy_type(r.res)).is_none_or(|t| is_aggregate(&t)) {
            return false;
        }
        let Some(pos) = r.position.ints() else { return false };
        let Some(Some(x)) = leaf_value(rw.ssa(), r.container, &pos) else { return false };
        rw.replace(op, &[x]);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register<X: RvXlen>(t: &mut crate::RuleTable) {
    t.add(ExtractValue::<X> { _x: core::marker::PhantomData });
}
