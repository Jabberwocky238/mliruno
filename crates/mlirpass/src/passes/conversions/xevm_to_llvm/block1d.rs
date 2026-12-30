//! 一维块读写：`xevm.blockload` / `blockstore` → `intel_sub_group_block_{read,write}_u<元素>[<个数>]`
//! （上游 `BlockLoadStore1DToOCLPattern`）；名字后接 `PU3AS<地址空间>` 与无符号的元素（写再接值的）改编

use mlirformat::Shaped;
use super::cache::Levels;
use mlirformat::dialects::llvm::LlvmPtr;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{Dim, OpId, Ty, Context, TypeTrait};
use mlirformat::dialects::xevm;

use crate::passes::conversions::Build;
use super::cache::Annotator;
use super::{FuncAttrs, device_call, type_mangling};

/// 指针类型的地址空间（`!llvm.ptr<n>`）
fn space(ctx: &Context, t: Ty) -> u32 {
    LlvmPtr::of(t, ctx).map(|p| p.space).unwrap_or(0)
}

/// 换掉了就返回 `true`
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId, ann: &mut Annotator) -> bool {
    let ctx = &b.ssa.ctx().clone();
    let (ptr, val, ty, cc) = if let Some(r) = b.ssa.op(o).get::<xevm::BlockLoadOp>() {
        (r.ptr, None, r.res, r.cache_control.map_or_else(Levels::default, Levels::load))
    } else if let Some(r) = b.ssa.op(o).get::<xevm::BlockStoreOp>() {
        (r.ptr, Some(r.val), b.ty(r.val), r.cache_control.map_or_else(Levels::default, Levels::store))
    } else {
        return false;
    };
    let (elem, n) = match Shaped::of(ty, ctx).and_then(|s| s.shape) {
        Some(&[Dim::Static(n)]) => (ctx.elem(ty).clone(), Some(n)),
        _ => (ty.clone(), None),
    };
    let mut base = String::from(if val.is_some() { "intel_sub_group_block_write_u" } else { "intel_sub_group_block_read_u" });
    base.push_str(&type_mangling(ctx, elem, false));
    if let Some(n) = n {
        base.push_str(&format!("{n}"));
    }
    let pty = b.ty(ptr);
    let mut name = format!("_Z{}{base}PU3AS{}{}", base.len(), space(ctx, pty), type_mangling(ctx, elem, true));
    let mut args = vec![ann.annotate(b, o, ptr, cc, val.is_none(), mlircontext::At::Before(o))];
    let mut tys = vec![pty];
    if let Some(v) = val {
        name.push_str(&type_mangling(ctx, ty, true));
        args.push(v);
        tys.push(ty.clone());
    }
    let ret = val.is_none().then(|| ty.clone());
    let fa = FuncAttrs { no_unwind: true, will_return: true, ..Default::default() };
    let Some(call) = device_call(b, o, &name, ret, &tys, args, &[], fa, false) else { return false };
    if val.is_some() {
        b.ssa.op_mut(o).erase();
    } else {
        let r = b.ssa.op(call).results()[0];
        b.ssa.op_mut(o).replace(&[r]);
    }
    true
}
