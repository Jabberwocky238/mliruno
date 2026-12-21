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

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, IntoStatic, MemRefType, NamedAttr, OpId, Str, Type, ValueId};
use mlirformat::dialects::{builtin, func, gpu, llvm};
use mlirformat::{At, Cursor, SsaCfg};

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
    inputs: Vec<Type<'static>>,
    arg_attrs: Option<Attribute<'static>>,
}

fn ints(a: &Attribute<'_>) -> Vec<i64> {
    match a {
        Attribute::DenseArray { values, .. } => values.to_vec(),
        _ => Vec::new(),
    }
}

fn unit(name: &str) -> NamedAttr<'static> {
    NamedAttr { name: Str::from(String::from(name)), value: Some(Attribute::Unit) }
}

fn named(name: &str, v: Attribute<'static>) -> NamedAttr<'static> {
    NamedAttr { name: Str::from(String::from(name)), value: Some(v) }
}

/// 模块 `m` 顶层的 gpu.func 全部换成 func.func
pub(super) fn lower(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, m: OpId, t: &LlvmTypes, v: Vendor) -> Vec<Lowered> {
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
        let name = g.attrs.iter().find(|a| a.name == "sym_name").and_then(|a| match &a.value {
            Some(Attribute::Str { lit, .. }) => Some(String::from(&**lit)),
            _ => None,
        });
        let Some(name) = name else { continue };
        let Some(sig) = g.function_type.function().map(|f| f.clone().into_static()) else { continue };
        let mut b = Build::new(ssa, cx.dialects());
        if let Some(&entry) = b.ssa.region(g.body).blocks().first() {
            let args: Vec<ValueId> = b.ssa.block(entry).args().to_vec();
            let n_in = sig.inputs.len();
            let n_wg = g.workgroup_attributions.as_ref().and_then(|a| a.as_i64()).map_or(0, |v| v as usize);
            let at = match b.ssa.block(entry).ops().next() {
                Some(first) => At::Before(first),
                None => At::End(entry),
            };
            for (i, &a) in args.iter().enumerate().skip(n_in) {
                let ty = b.ty(a);
                if MemRefType::try_from(&ty).is_err() {
                    continue;
                }
                let Some(shape) = ty.shape() else { continue };
                let n: i64 = shape.iter().map(|d| if let Dim::Static(n) = d { *n } else { 0 }).product();
                let elem = t.convert(ty.element_type());
                let ptr = if i - n_in < n_wg {
                    let idx = i - n_in;
                    let arr = Cursor::fixed_type(&format!("!llvm.array<{n} x {elem}>"));
                    let gname = format!("__wg_{name}_{idx}");
                    let align = attribution_align(&g.workgroup_attrib_attrs, idx);
                    b.op(
                        &llvm::GlobalOp {
                            global_type: arr.clone(),
                            sym_name: gname.clone(),
                            linkage: Attribute::Extended {
                                ext: alloc::boxed::Box::new(mlircontext::Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<internal>")), params: Vec::new() }),
                                ty: None,
                            },
                            alignment: align,
                            addr_space: Some(Attribute::of_int((WORKGROUP_SPACE as i64).into(), Type::int(32))),
                            ..Default::default()
                        },
                        At::Before(o),
                    );
                    let pty = t.ptr_in(WORKGROUP_SPACE);
                    let h_res = b.ssa.interners().legacy_ty(&pty);
                    let addr = b.value(&llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![Str::from(gname)]), res: h_res, ..Default::default() }, at);
                    let zero = Attribute::dense_array(32, &[0, 0]);
                    b.value(&llvm::GEPOp { base: addr, raw_constant_indices: zero, elem_type: Attribute::Type(arr), res: b.ssa.interners().legacy_ty(&pty), ..Default::default() }, at)
                } else {
                    let idx = i - n_in - n_wg;
                    let i64t = Type::int(64);
                    let h_res = b.ssa.interners().legacy_ty(&i64t);
                    let count = b.value(&llvm::ConstantOp { value: Attribute::of_int(n.into(), i64t.clone()), res: h_res, ..Default::default() }, at);
                    let align = attribution_align(&g.private_attrib_attrs, idx);
                    b.value(&llvm::AllocaOp { array_size: count, alignment: align, elem_type: Attribute::Type(elem), res: b.ssa.interners().legacy_ty(&t.ptr_in(private_space)), ..Default::default() }, at)
                };
                let d = desc.from_static_shape(&mut b, &ty, ptr, at);
                let h_outputs = alloc::vec![b.ssa.interners().legacy_ty(&ty)];
                let cast = b.op(&builtin::UnrealizedConversionCast { inputs: vec![d], outputs: h_outputs, ..Default::default() }, at);
                let v = b.ssa.op(cast).result(0);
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
        let mut attrs: Vec<NamedAttr<'static>> = g.attrs.iter().filter(|a| a.name != "sym_name").cloned().collect();
        let block = g.known_block_size.clone();
        if let Some(a) = &block {
            attrs.push(named("gpu.known_block_size", a.clone()));
        }
        if let Some(a) = &g.known_grid_size {
            attrs.push(named("gpu.known_grid_size", a.clone()));
        }
        if let Some(a) = &g.known_cluster_size {
            attrs.push(named("gpu.known_cluster_size", a.clone()));
        }
        if g.kernel {
            attrs.push(unit("gpu.kernel"));
            match v {
                Vendor::Rocdl(_) => {
                    attrs.push(unit("rocdl.kernel"));
                    if let Some(a) = &block {
                        attrs.push(named("rocdl.reqd_work_group_size", a.clone()));
                        let flat: i64 = ints(a).iter().product();
                        attrs.push(named("rocdl.flat_work_group_size", Attribute::Str { lit: Str::from(format!("{flat},{flat}")), ty: None }));
                    }
                }
                Vendor::Nvvm => {
                    attrs.push(unit("nvvm.kernel"));
                    if let Some(a) = &block {
                        attrs.push(named("nvvm.maxntid", a.clone()));
                    }
                    if let Some(a) = &g.known_cluster_size {
                        attrs.push(named("nvvm.cluster_dim", a.clone()));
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
        let body = b.ssa.op(n).region(0);
        b.ssa.region_mut(g.body).splice(body, 0);
        b.ssa.op_mut(o).erase();
        out.push(Lowered { name, inputs: sig.inputs.clone(), arg_attrs: g.arg_attrs.clone() });
    }
    out
}

/// 第 `idx` 个附属内存的 `llvm.align`
fn attribution_align(attrs: &Option<Attribute<'static>>, idx: usize) -> Option<Attribute<'static>> {
    let Some(Attribute::Array(ds)) = attrs else { return None };
    let Some(Attribute::Dict(d)) = ds.get(idx) else { return None };
    let v = d.iter().find(|a| a.name == "llvm.align")?.value.as_ref()?.as_i64().map(i128::from)?;
    Some(Attribute::of_int(v, Type::int(64)))
}

/// 参数 `ty` 转成几项（memref 描述符逐字段展开）
fn expanded(t: &LlvmTypes, ty: &Type<'_>) -> usize {
    if t.is_unranked_memref(ty) {
        2
    } else {
        t.memref_rank(ty).map_or(1, |r| 3 + 2 * r)
    }
}

/// func-to-llvm 之后：展开成多项的参数，把原属性里指针类的抄到指针项上、`returned` / `noundef` / `inreg` 抄到每一项
pub(super) fn fix_arg_attrs(ssa: &mut SsaCfg<'_>, m: OpId, t: &LlvmTypes, lowered: &[Lowered]) {
    let Some(&r) = ssa.op(m).regions().first() else { return };
    let Some(&top) = ssa.region(r).blocks().first() else { return };
    let funcs: Vec<OpId> = ssa.block(top).ops().filter(|&o| ssa.op(o).is::<llvm::LLVMFuncOp>()).collect();
    for l in lowered {
        let Some(Attribute::Array(dicts)) = &l.arg_attrs else { continue };
        if l.inputs.iter().all(|ty| expanded(t, ty) == 1) {
            continue;
        }
        let Some(&o) = funcs.iter().find(|&&o| matches!(&ssa.op(o).get::<llvm::LLVMFuncOp>().expect("上面筛过").sym_name, Attribute::Str { lit, .. } if **lit == *l.name)) else { continue };
        let f = ssa.op(o).get::<llvm::LLVMFuncOp>().expect("上面筛过").clone();
        let mut out: Vec<Attribute<'static>> = Vec::new();
        let mut pos = 0;
        for (ty, d) in l.inputs.iter().zip(dicts) {
            let n = expanded(t, ty);
            let Attribute::Dict(items) = d else { continue };
            if n == 1 {
                out.push(match &f.arg_attrs {
                    Some(Attribute::Array(cur)) => cur.get(pos).cloned().unwrap_or(Attribute::Dict(Vec::new())),
                    _ => Attribute::Dict(Vec::new()),
                });
            } else {
                for k in 0..n {
                    // 有秩描述符前两项（分配、对齐）是指针，无秩的第二项是指针
                    let is_ptr = if t.is_unranked_memref(ty) { k == 1 } else { k < 2 };
                    let keep: Vec<NamedAttr<'static>> = items.iter().filter(|a| ALL_ATTRS.contains(&&*a.name) || (is_ptr && POINTER_ATTRS.contains(&&*a.name))).cloned().collect();
                    out.push(Attribute::Dict(keep));
                }
            }
            pos += n;
        }
        let mut nf = f.clone();
        nf.arg_attrs = Some(Attribute::Array(out));
        let _ = ssa.op_mut(o).update(&nf);
    }
}
