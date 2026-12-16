//! 一维块读写：`xevm.blockload` / `blockstore` → `intel_sub_group_block_{read,write}_u<元素>[<个数>]`
//! （上游 `BlockLoadStore1DToOCLPattern`）；名字后接 `PU3AS<地址空间>` 与无符号的元素（写再接值的）改编

use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{Dim, OpId, Type};
use mlirformat::dialects::xevm;

use super::super::Build;
use super::cache::Annotator;
use super::{FuncAttrs, device_call, type_mangling};

/// 指针类型的地址空间（`!llvm.ptr<n>`）
fn space(t: &Type<'_>) -> u32 {
    let s = t.to_string();
    s.strip_prefix("!llvm.ptr<").and_then(|r| r.strip_suffix('>')).and_then(|n| n.trim().parse().ok()).unwrap_or(0)
}

/// 换掉了就返回 `true`
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId, ann: &mut Annotator) -> bool {
    let (ptr, val, ty, cc) = if let Some(r) = b.ssa.op(o).get::<xevm::BlockLoadOp>() {
        (r.ptr, None, b.ssa.interners().legacy_type(r.res).clone(), r.cache_control.clone())
    } else if let Some(r) = b.ssa.op(o).get::<xevm::BlockStoreOp>() {
        (r.ptr, Some(r.val), b.ty(r.val), r.cache_control.clone())
    } else {
        return false;
    };
    let (elem, n) = match ty.shape() {
        Some(&[Dim::Static(n)]) => (ty.element_type().clone(), Some(n)),
        _ => (ty.clone(), None),
    };
    let mut base = String::from(if val.is_some() { "intel_sub_group_block_write_u" } else { "intel_sub_group_block_read_u" });
    base.push_str(&type_mangling(&elem, false));
    if let Some(n) = n {
        base.push_str(&format!("{n}"));
    }
    let pty = b.ty(ptr);
    let mut name = format!("_Z{}{base}PU3AS{}{}", base.len(), space(&pty), type_mangling(&elem, true));
    let mut args = vec![ann.annotate(b, o, ptr, cc.as_ref(), val.is_none(), mlirformat::At::Before(o))];
    let mut tys = vec![pty];
    if let Some(v) = val {
        name.push_str(&type_mangling(&ty, true));
        args.push(v);
        tys.push(ty.clone());
    }
    let ret = val.is_none().then(|| ty.clone());
    let fa = FuncAttrs { no_unwind: true, will_return: true, ..Default::default() };
    let Some(call) = device_call(b, o, &name, ret, &tys, args, &[], fa, false) else { return false };
    if val.is_some() {
        b.ssa.op_mut(o).erase();
    } else {
        let r = b.ssa.op(call).result(0);
        b.ssa.op_mut(o).replace(&[r]);
    }
    true
}
