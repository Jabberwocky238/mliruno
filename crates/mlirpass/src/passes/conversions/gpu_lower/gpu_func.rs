//! `gpu.func` → `func.func`（随后由 func-to-llvm 转成 `llvm.func`），`gpu.return` → `func.return`
//! （上游 `GPUFuncOpLowering`、`GPUReturnOpLowering`）。
//!
//! - workgroup 附属内存：模块里补 `llvm.mlir.global internal @__wg_<函数>_<i>() {addr_space = 3}`，入口处
//!   `llvm.mlir.addressof` + `llvm.getelementptr [0, 0]` 后按静态形状包成 memref 描述符；
//! - private 附属内存：入口处 `llvm.alloca`（rocdl 地址空间 5，nvvm 0）后同样包成描述符；
//! - 属性：`gpu.known_block_size` / `gpu.known_grid_size` / `gpu.known_cluster_size`；kernel 再加 `gpu.kernel`，rocdl 加
//!   `rocdl.kernel`、`rocdl.reqd_work_group_size`（= known_block_size）与 `rocdl.flat_work_group_size`（各维乘积），nvvm 加
//!   `nvvm.kernel`、`nvvm.maxntid`（= known_block_size）与 `nvvm.cluster_dim`（= known_cluster_size）；
//! - 参数属性：func-to-llvm 之后由 [`fix_arg_attrs`] 把展开成多项的 memref 参数上的指针类属性抄到各个指针项上。

use crate::consts::{CtxBuild, Signature};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, Sym, OpId, Ty, ValueId, Context};
use mlirformat::{Shaped, Printer};
use mlirformat::dialects::{builtin, func, gpu, llvm};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::Cursor;

use crate::passes::conversions::{Build, FuncToLlvm, LlvmTypes};
use super::Vendor;
use crate::PassCx;

/// rocdl 的 private 地址空间（nvvm 为 0）
const ROCDL_PRIVATE_SPACE: u32 = 5;
const WORKGROUP_SPACE: u32 = 3;

/// 展开成多项时要抄到指针项上的属性（同上游 `copyPointerAttribute` 的列表，noalias 除外）
const POINTER_ATTRS: &[&str] = &[
    "llvm.nocapture",
    "llvm.nofree",
    "llvm.align",
    "llvm.readonly",
    "llvm.writeonly",
    "llvm.readnone",
    "llvm.nonnull",
    "llvm.dereferenceable",
    "llvm.dereferenceable_or_null",
    "llvm.workgroup_attribution",
];

/// 展开成多项时抄到每一项上的属性（`copyAttribute`）
const ALL_ATTRS: &[&str] = &["llvm.returned", "llvm.noundef", "llvm.inreg"];

/// 一个转过的 gpu.func：名字、原参数类型与原参数属性
pub(super) struct Lowered {
    name: String,
    inputs: Vec<Ty>,
    arg_attrs: Option<Attr>,
}

fn ints(ctx: &Context, a: Attr) -> Vec<i64> {
    match ctx.attr_data(a) {
        AttrData::DenseArray { values, .. } => values.to_vec(),
        _ => Vec::new(),
    }
}

fn unit(ctx: &Context, name: &str) -> (Sym, Attr) {
    (ctx.sym(&name), ctx.attr(AttrData::Unit))
}

fn named(ctx: &Context, name: &str, v: Attr) -> (Sym, Attr) {
    (ctx.sym(&name), v)
}

/// 模块 `m` 顶层的 gpu.func 全部换成 func.func
pub(super) fn lower(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, m: OpId, t: &LlvmTypes, v: Vendor) -> Vec<Lowered> {
    let ctx = cx.ctx();
    let private_space = match v {
        Vendor::Rocdl(_) => ROCDL_PRIVATE_SPACE,
        Vendor::Nvvm => 0,
    };
    let Some(&r) = ssa.op(m).regions().first() else { return Vec::new() };
    let Some(&top) = ssa.region(r).blocks().first() else { return Vec::new() };
    let funcs: Vec<OpId> = ssa.block(top).ops().filter(|&o| ssa.op(o).is::<gpu::Func>()).collect();
    let mut out = Vec::new();
    let desc = FuncToLlvm::new(*t);
    for o in funcs {
        let g = ssa.op(o).get::<gpu::Func>().expect("上面筛过").clone();
        let name = g.attrs.iter().find(|a| a.0 == ctx.sym("sym_name")).and_then(|a| match ctx.attr_data(a.1) {
            AttrData::Str { text: lit, .. } => Some(String::from(ctx.sym_str(*lit))),
            _ => None,
        });
        let Some(name) = name else { continue };
        let Some(sig) = Signature::of(ctx, g.function_type).map(|f| f.clone()) else { continue };
        let mut b = Build::new(ssa, cx.dialects());
        if let Some(&entry) = b.ssa.region(g.body).blocks().first() {
            let args: Vec<ValueId> = b.ssa.block(entry).args().to_vec();
            let n_in = sig.inputs.len();
            let n_wg = g.workgroup_attributions.as_ref().and_then(|a| ctx.attr_data(*a).as_i64()).map_or(0, |v| v as usize);
            let at = match b.ssa.block(entry).ops().next() {
                Some(first) => At::Before(first),
                None => At::End(entry),
            };
            for (i, &a) in args.iter().enumerate().skip(n_in) {
                let ty = b.ty(a);
                if Shaped::memref(ty, ctx).is_none() {
                    continue;
                }
                let Some(shape) = Shaped::of(ty, ctx).and_then(|s| s.shape) else { continue };
                let n: i64 = shape.iter().map(|d| if let Dim::Static(n) = d { n } else { &0 }).product();
                let elem = t.convert(ctx, ctx.elem(ty));
                let ptr = if i - n_in < n_wg {
                    let idx = i - n_in;
                    let arr = Cursor::fixed_type(ctx, &format!("!llvm.array<{n} x {elem}>", elem = Printer::type_text(ctx, elem)));
                    let gname = format!("__wg_{name}_{idx}");
                    let align = attribution_align(ctx, &g.workgroup_attrib_attrs, idx);
                    b.op(
                        &llvm::GlobalOp {
                            global_type: arr.clone(),
                            sym_name: gname.clone(),
                            linkage: mlirformat::Linkage::Internal,
                            alignment: align,
                            addr_space: Some(ctx.attr(AttrData::int((WORKGROUP_SPACE as i64).into(), Some(Ty::I32)))),
                            ..Default::default()
                        },
                        At::Before(o),
                    );
                    let pty = t.ptr_in(ctx, WORKGROUP_SPACE);
                    let h_res = pty;
                    let addr = b.value(&llvm::AddressOfOp { global_name: ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&gname)]).into())), res: h_res, ..Default::default() }, at);
                    let zero = ctx.dense_array(32, &[0, 0]);
                    b.value(&llvm::GEPOp { base: addr, raw_constant_indices: zero, elem_type: ctx.attr(AttrData::Type(arr)), res: pty, ..Default::default() }, at)
                } else {
                    let idx = i - n_in - n_wg;
                    let i64t = Ty::I64;
                    let h_res = i64t;
                    let count = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(n.into(), Some(i64t.clone()))), res: h_res, ..Default::default() }, at);
                    let align = attribution_align(ctx, &g.private_attrib_attrs, idx);
                    b.value(&llvm::AllocaOp { array_size: count, alignment: align, elem_type: ctx.attr(AttrData::Type(elem)), res: t.ptr_in(ctx, private_space), ..Default::default() }, at)
                };
                let d = desc.from_static_shape(&mut b, ty, ptr, at);
                let h_outputs = alloc::vec![ty];
                let cast = b.op(&builtin::UnrealizedConversionCast { inputs: vec![d], outputs: h_outputs, ..Default::default() }, at);
                let v = b.ssa.op(cast).results()[0];
                b.ssa.value_mut(a).replace_all_uses(v);
            }
            for i in (n_in..args.len()).rev() {
                b.ssa.block_mut(entry).erase_arg(i);
            }
        }
        // gpu.return → func.return
        let rets: Vec<OpId> = b.ssa.op(o).preorder().filter(|&x| b.ssa.op(x).is::<gpu::ReturnOp>()).collect();
        for x in rets {
            let operands = b.ssa.op(x).operands().to_vec();
            b.op(&func::Return { operands, ..Default::default() }, At::Before(x));
            b.ssa.op_mut(x).erase();
        }
        let mut attrs: Vec<(Sym, Attr)> = g.attrs.iter().filter(|a| a.0 != ctx.sym("sym_name")).cloned().collect();
        let block = g.known_block_size.clone();
        if let Some(a) = &block {
            attrs.push(named(ctx, "gpu.known_block_size", a.clone()));
        }
        if let Some(a) = &g.known_grid_size {
            attrs.push(named(ctx, "gpu.known_grid_size", a.clone()));
        }
        if let Some(a) = &g.known_cluster_size {
            attrs.push(named(ctx, "gpu.known_cluster_size", a.clone()));
        }
        if g.kernel {
            attrs.push(unit(ctx, "gpu.kernel"));
            match v {
                Vendor::Rocdl(_) => {
                    attrs.push(unit(ctx, "rocdl.kernel"));
                    if let Some(a) = &block {
                        attrs.push(named(ctx, "rocdl.reqd_work_group_size", a.clone()));
                        let flat: i64 = ints(ctx, *a).iter().product();
                        attrs.push(named(ctx, "rocdl.flat_work_group_size", ctx.str_attr(&format!("{flat},{flat}"))));
                    }
                }
                Vendor::Nvvm => {
                    attrs.push(unit(ctx, "nvvm.kernel"));
                    if let Some(a) = &block {
                        attrs.push(named(ctx, "nvvm.maxntid", a.clone()));
                    }
                    if let Some(a) = &g.known_cluster_size {
                        attrs.push(named(ctx, "nvvm.cluster_dim", a.clone()));
                    }
                }
            }
        }
        let f = func::FuncOp {
            sym_name: name.clone(),
            function_type: g.function_type.clone(),
            arg_attrs: g.arg_attrs.clone(),
            res_attrs: g.res_attrs.clone(),
            attrs,
            ..Default::default()
        };
        let n = b.op(&f, At::Before(o));
        let body = b.ssa.op(n).regions()[0];
        b.ssa.region_mut(g.body).splice(body, 0);
        b.ssa.op_mut(o).erase();
        out.push(Lowered { name, inputs: sig.inputs.clone(), arg_attrs: g.arg_attrs.clone() });
    }
    out
}

/// 第 `idx` 个附属内存的 `llvm.align`
fn attribution_align(ctx: &Context, attrs: &Option<Attr>, idx: usize) -> Option<Attr> {
    let Some(AttrData::Array(ds)) = attrs.map(|x| ctx.attr_data(x)) else { return None };
    let Some(AttrData::Dict(d)) = ds.get(idx).map(|x| ctx.attr_data(*x)) else { return None };
    let v = ctx.attr_data(d.iter().find(|a| a.0 == ctx.sym("llvm.align"))?.1).as_i64().map(i128::from)?;
    Some(ctx.attr(AttrData::int(v, Some(Ty::I64))))
}

/// 参数 `ty` 转成几项（memref 描述符逐字段展开）
fn expanded(ctx: &Context, t: &LlvmTypes, ty: Ty) -> usize {
    if t.is_unranked_memref(ctx, ty) {
        2
    } else {
        t.memref_rank(ctx, ty).map_or(1, |r| 3 + 2 * r)
    }
}

/// func-to-llvm 之后：展开成多项的参数，把原属性里指针类的抄到指针项上、`returned` / `noundef` / `inreg` 抄到每一项
pub(super) fn fix_arg_attrs(ssa: &mut StaticSingleAssignment<'_>, m: OpId, t: &LlvmTypes, lowered: &[Lowered]) {
    let ctx = &ssa.ctx().clone();
    let Some(&r) = ssa.op(m).regions().first() else { return };
    let Some(&top) = ssa.region(r).blocks().first() else { return };
    let funcs: Vec<OpId> = ssa.block(top).ops().filter(|&o| ssa.op(o).is::<llvm::LLVMFuncOp>()).collect();
    for l in lowered {
        let Some(AttrData::Array(dicts)) = l.arg_attrs.map(|x| ctx.attr_data(x)) else { continue };
        if l.inputs.iter().all(|ty| expanded(ctx, t, *ty) == 1) {
            continue;
        }
        let Some(&o) = funcs.iter().find(|&&o| matches!(ctx.attr_data(ssa.op(o).get::<llvm::LLVMFuncOp>().expect("上面筛过").sym_name), AttrData::Str { text: lit, .. } if ctx.sym_str(*lit) == l.name)) else { continue };
        let f = ssa.op(o).get::<llvm::LLVMFuncOp>().expect("上面筛过").clone();
        let mut out: Vec<Attr> = Vec::new();
        let mut pos = 0;
        for (ty, d) in l.inputs.iter().zip(dicts) {
            let n = expanded(ctx, t, *ty);
            let AttrData::Dict(items) = ctx.attr_data(*d) else { continue };
            if n == 1 {
                out.push(match f.arg_attrs.map(|x| ctx.attr_data(x)) {
                    Some(AttrData::Array(cur)) => cur.get(pos).cloned().unwrap_or(ctx.attr(AttrData::Dict(Vec::new().into()))),
                    _ => ctx.attr(AttrData::Dict(Vec::new().into())),
                });
            } else {
                for k in 0..n {
                    // 有秩描述符前两项（分配、对齐）是指针，无秩的第二项是指针
                    let is_ptr = if t.is_unranked_memref(ctx, *ty) { k == 1 } else { k < 2 };
                    let keep: Vec<(Sym, Attr)> = items.iter().filter(|a| ALL_ATTRS.contains(&ctx.sym_str(a.0)) || (is_ptr && POINTER_ATTRS.contains(&ctx.sym_str(a.0)))).cloned().collect();
                    out.push(ctx.attr(AttrData::Dict(keep.into())));
                }
            }
            pos += n;
        }
        let mut nf = f.clone();
        nf.arg_attrs = Some(ctx.attr(AttrData::Array(out.into())));
        let _ = ssa.op_mut(o).update(&nf);
    }
}
