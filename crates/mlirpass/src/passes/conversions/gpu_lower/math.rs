//! math（及 `arith.remf` 等）→ 调设备库函数：rocdl 调 `__ocml_*`（上游 `populateMathToROCDLConversionPatterns`），nvvm 调
//! libdevice `__nv_*`（`populateLibDeviceConversionPatterns`）；都是 `OpToFuncCallLowering` + `ScalarizeVectorOpLowering`。
//!
//! nvvm：f16 / bf16 提升到 f32 调用；fastmath 含 `afn` 时 f32 调 `__nv_fast_*`；`math.absi` 调 i32 版。
//!
//! rocdl：`f16` 调 `_f16` 版本，`bf16` 先 `llvm.fpext` 到 `f32` 调用再 `llvm.fptrunc` 回去；一维向量逐元素
//! `llvm.extractelement` 调用后 `llvm.insertelement` 进 `llvm.mlir.poison`。`f32` 名字为空的（`exp`、`log`）留给
//! math-to-llvm 转成 intrinsic。声明 `llvm.func @__ocml_*` 插在第一次用到它的函数前（同上游 `appendOrGetFuncOp`）。

use crate::consts::CtxBuild;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, FloatKind, OpId, Ty, TypeData, ValueId, Context, AttrTrait, TypeTrait};
use mlirformat::Shaped;
use mlirformat::dialects::{builtin, func, gpu, llvm};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::{Build, LlvmTypes};
use super::Vendor;
use crate::PassCx;

/// op 名 → ocml 名的词干；`f32` 为否时 `f32` 不转（交给 math-to-llvm）
const TABLE: &[(&str, &str, bool)] = &[
    ("math.acos", "acos", true),
    ("math.acosh", "acosh", true),
    ("math.asin", "asin", true),
    ("math.asinh", "asinh", true),
    ("math.atan", "atan", true),
    ("math.atanh", "atanh", true),
    ("math.atan2", "atan2", true),
    ("math.cbrt", "cbrt", true),
    ("math.ceil", "ceil", true),
    ("math.cos", "cos", true),
    ("math.cosh", "cosh", true),
    ("math.sinh", "sinh", true),
    ("math.exp", "exp", false),
    ("math.exp2", "exp2", true),
    ("math.expm1", "expm1", true),
    ("math.floor", "floor", true),
    ("math.log", "log", false),
    ("math.log10", "log10", true),
    ("math.log1p", "log1p", true),
    ("math.log2", "log2", true),
    ("math.powf", "pow", true),
    ("math.rsqrt", "rsqrt", true),
    ("math.sin", "sin", true),
    ("math.tanh", "tanh", true),
    ("math.tan", "tan", true),
    ("math.erf", "erf", true),
    ("math.erfc", "erfc", true),
    ("math.fpowi", "pown", true),
    ("arith.remf", "fmod", true),
];

/// libdevice（nvvm）：op 名 → (f32, f64, f32 近似版, i32) 函数名（同上游 `populateLibDeviceConversionPatterns`）
const NV_TABLE: &[(&str, &str, &str, &str, &str)] = &[
    ("arith.remf", "__nv_fmodf", "__nv_fmod", "", ""),
    ("arith.maxnumf", "__nv_fmaxf", "__nv_fmax", "", ""),
    ("arith.minnumf", "__nv_fminf", "__nv_fmin", "", ""),
    ("math.absi", "", "", "", "__nv_abs"),
    ("math.absf", "__nv_fabsf", "__nv_fabs", "", ""),
    ("math.acos", "__nv_acosf", "__nv_acos", "", ""),
    ("math.acosh", "__nv_acoshf", "__nv_acosh", "", ""),
    ("math.asin", "__nv_asinf", "__nv_asin", "", ""),
    ("math.asinh", "__nv_asinhf", "__nv_asinh", "", ""),
    ("math.atan", "__nv_atanf", "__nv_atan", "", ""),
    ("math.atan2", "__nv_atan2f", "__nv_atan2", "", ""),
    ("math.atanh", "__nv_atanhf", "__nv_atanh", "", ""),
    ("math.cbrt", "__nv_cbrtf", "__nv_cbrt", "", ""),
    ("math.ceil", "__nv_ceilf", "__nv_ceil", "", ""),
    ("math.copysign", "__nv_copysignf", "__nv_copysign", "", ""),
    ("math.cos", "__nv_cosf", "__nv_cos", "__nv_fast_cosf", ""),
    ("math.cosh", "__nv_coshf", "__nv_cosh", "", ""),
    ("math.erf", "__nv_erff", "__nv_erf", "", ""),
    ("math.erfc", "__nv_erfcf", "__nv_erfc", "", ""),
    ("math.exp", "__nv_expf", "__nv_exp", "__nv_fast_expf", ""),
    ("math.exp2", "__nv_exp2f", "__nv_exp2", "", ""),
    ("math.expm1", "__nv_expm1f", "__nv_expm1", "", ""),
    ("math.floor", "__nv_floorf", "__nv_floor", "", ""),
    ("math.fma", "__nv_fmaf", "__nv_fma", "", ""),
    ("math.isfinite", "__nv_finitef", "__nv_isfinited", "", ""),
    ("math.isinf", "__nv_isinff", "__nv_isinfd", "", ""),
    ("math.isnan", "__nv_isnanf", "__nv_isnand", "", ""),
    ("math.log", "__nv_logf", "__nv_log", "__nv_fast_logf", ""),
    ("math.log10", "__nv_log10f", "__nv_log10", "__nv_fast_log10f", ""),
    ("math.log1p", "__nv_log1pf", "__nv_log1p", "", ""),
    ("math.log2", "__nv_log2f", "__nv_log2", "__nv_fast_log2f", ""),
    ("math.powf", "__nv_powf", "__nv_pow", "__nv_fast_powf", ""),
    ("math.fpowi", "__nv_powif", "__nv_powi", "", ""),
    ("math.round", "__nv_roundf", "__nv_round", "", ""),
    ("math.roundeven", "__nv_rintf", "__nv_rint", "", ""),
    ("math.rsqrt", "__nv_rsqrtf", "__nv_rsqrt", "", ""),
    ("math.sin", "__nv_sinf", "__nv_sin", "__nv_fast_sinf", ""),
    ("math.sinh", "__nv_sinhf", "__nv_sinh", "", ""),
    ("math.sqrt", "__nv_sqrtf", "__nv_sqrt", "", ""),
    ("math.tan", "__nv_tanf", "__nv_tan", "__nv_fast_tanf", ""),
    ("math.tanh", "__nv_tanhf", "__nv_tanh", "", ""),
];

/// spirv OpenCL 扩展指令集（xevm）：op 名 → 函数词干（同上游 `populateMathToScalarOCLExtSetConversionPatterns`），
/// 名字按 Itanium 规则改编成 `_Z<长度>__spirv_ocl_<词干>` 再接 `f` / `d`
const OCL_TABLE: &[(&str, &str)] = &[
    ("math.acos", "acos"),
    ("math.acosh", "acosh"),
    ("math.asin", "asin"),
    ("math.asinh", "asinh"),
    ("math.atan", "atan"),
    ("math.atan2", "atan2"),
    ("math.atanh", "atanh"),
    ("math.cbrt", "cbrt"),
    ("math.copysign", "copysign"),
    ("math.cos", "cos"),
    ("math.cosh", "cosh"),
    ("math.erf", "erf"),
    ("math.erfc", "erfc"),
    ("math.exp", "exp"),
    ("math.exp2", "exp2"),
    ("math.expm1", "expm1"),
    ("math.log", "log"),
    ("math.log10", "log10"),
    ("math.log1p", "log1p"),
    ("math.log2", "log2"),
    ("math.powf", "pow"),
    ("math.rsqrt", "rsqrt"),
    ("math.sin", "sin"),
    ("math.sinh", "sinh"),
    ("math.sqrt", "sqrt"),
    ("math.tan", "tan"),
    ("math.tanh", "tanh"),
];

/// xevm 的 native 快速版（只转 fastmath 含 `afn` 的；同上游 `populateMathToXeVMConversionPatterns`）
const NATIVE_TABLE: &[(&str, &str)] = &[
    ("math.exp", "__spirv_ocl_native_exp"),
    ("math.cos", "__spirv_ocl_native_cos"),
    ("math.exp2", "__spirv_ocl_native_exp2"),
    ("math.log", "__spirv_ocl_native_log"),
    ("math.log2", "__spirv_ocl_native_log2"),
    ("math.log10", "__spirv_ocl_native_log10"),
    ("math.powf", "__spirv_ocl_native_powr"),
    ("math.rsqrt", "__spirv_ocl_native_rsqrt"),
    ("math.sin", "__spirv_ocl_native_sin"),
    ("math.sqrt", "__spirv_ocl_native_sqrt"),
    ("math.tan", "__spirv_ocl_native_tan"),
    ("arith.divf", "__spirv_ocl_native_divide"),
];

/// 设备数学库
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lib {
    /// AMD `__ocml_*`
    Ocml,
    /// NVIDIA libdevice `__nv_*`
    LibDevice,
    /// spirv OpenCL 扩展指令（`spir_funccc` 调用约定）
    Ocl,
}

impl Lib {
    fn of(v: Vendor) -> Self {
        match v {
            Vendor::Rocdl(_) => Lib::Ocml,
            Vendor::Nvvm => Lib::LibDevice,
        }
    }

    /// 声明与调用的调用约定
    fn cconv(self) -> Option<llvm::CConv> {
        (self == Lib::Ocl).then_some(llvm::CConv::spir_funccc)
    }
}

/// 一个 op 按元素类型可调的库函数（同上游 `OpToFuncCallLowering` 的 f16 / f32 / f32 近似 / f64 / i32 五个名字）；
/// 没有 f16 版的 f16 与 bf16 都提升到 f32 调用
struct Funcs {
    f16: Option<String>,
    f32: Option<String>,
    approx: Option<String>,
    f64: Option<String>,
    i32: Option<String>,
}

impl Funcs {
    fn of(lib: Lib, op: &str) -> Option<Self> {
        let s = |x: &str| (!x.is_empty()).then(|| String::from(x));
        match lib {
            Lib::Ocl => {
                let &(_, stem) = OCL_TABLE.iter().find(|(n, _)| *n == op)?;
                let base = format!("_Z{}__spirv_ocl_{stem}", "__spirv_ocl_".len() + stem.len());
                Some(Self { f16: None, f32: Some(format!("{base}f")), approx: None, f64: Some(format!("{base}d")), i32: None })
            }
            Lib::Ocml => {
                let &(_, stem, f32_ok) = TABLE.iter().find(|(n, _, _)| *n == op)?;
                Some(Self { f16: Some(format!("__ocml_{stem}_f16")), f32: f32_ok.then(|| format!("__ocml_{stem}_f32")), approx: None, f64: Some(format!("__ocml_{stem}_f64")), i32: None })
            }
            Lib::LibDevice => {
                let &(_, f32, f64, approx, i32) = NV_TABLE.iter().find(|r| r.0 == op)?;
                Some(Self { f16: None, f32: s(f32), approx: s(approx), f64: s(f64), i32: s(i32) })
            }
        }
    }

    /// 标量类型 `t` 调哪个函数（是否先提升到 f32）；`None`：不转
    fn pick(&self, ctx: &Context, t: Ty, fast: bool) -> Option<(&str, bool)> {
        let f32 = || if fast { self.approx.as_deref().or(self.f32.as_deref()) } else { self.f32.as_deref() };
        match ctx.ty_data(t) {
            &TypeData::Float(mlircontext::FloatKind::F16) => match &self.f16 {
                Some(n) => Some((n.as_str(), false)),
                None => Some((f32()?, true)),
            },
            &TypeData::Float(mlircontext::FloatKind::BF16) => Some((f32()?, true)),
            &TypeData::Float(mlircontext::FloatKind::F32) => Some((f32()?, false)),
            &TypeData::Float(mlircontext::FloatKind::F64) => Some((self.f64.as_deref()?, false)),
            TypeData::Integer { width: 32, .. } => Some((self.i32.as_deref()?, false)),
            _ => None,
        }
    }
}

/// fastmath 属性的标志里有 `afn`（`fast` 含 `afn`）
fn has_afn(ctx: &Context, a: Attr) -> bool {
    mlirformat::dialects::arith::FastMathFlags::of(a, ctx).is_some_and(|f| f.contains(mlirformat::dialects::arith::FastMathFlags::afn))
}

/// op 的 fastmath 含 `afn` 或 `fast`
fn approx(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let d = ssa.op(o).data();
    let a = d.prop_or_attr(ssa.ctx(), "fastmath");
    a.is_some_and(|a| has_afn(ssa.ctx(), a))
}

fn is_func(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    op.is::<func::FuncOp>() || op.is::<llvm::LLVMFuncOp>() || op.is::<gpu::Func>()
}

/// 模块 `m` 里的 math op 换成调用
pub(super) fn lower(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, m: OpId, t: &LlvmTypes, v: Vendor) {
    lower_lib(cx, ssa, m, t, Lib::of(v));
}

/// `root` 之下的 math op 换成 `lib` 的调用（向量逐元素）
pub(super) fn lower_lib(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, t: &LlvmTypes, lib: Lib) {
    let ctx = cx.ctx();
    let ops: Vec<OpId> = ssa.op(root).preorder().collect();
    let mut b = Build::new(ssa, cx.dialects());
    for o in ops {
        let Some(fs) = Funcs::of(lib, b.ssa.op(o).name()) else { continue };
        let fast = approx(b.ssa, o);
        let Some(parent) = b.ssa.op(o).ancestors().find(|&p| is_func(b.ssa, p)) else { continue };
        let [res] = b.ssa.op(o).results() else { continue };
        let ty = b.ty(*res);
        let operands = b.ssa.op(o).operands().to_vec();
        let at = At::Before(o);
        let v = if Shaped::vector(ty, ctx).is_some() {
            let Some(&[Dim::Static(n)]) = Shaped::of(ty, ctx).and_then(|s| s.shape) else { continue };
            let elem = ctx.elem(ty).clone();
            let Some((name, promote)) = fs.pick(ctx, elem, fast) else { continue };
            let h_res = ty;
            let mut acc = b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, at);
            for i in 0..n {
                let h_res = t.index(ctx);
                let idx = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(i.into(), Some(t.index(ctx)))), res: h_res, ..Default::default() }, at);
                let scalars: Vec<ValueId> = operands
                    .iter()
                    .map(|&v| if Shaped::vector(b.ty(v), ctx).is_some() { b.value(&llvm::ExtractElementOp { vector: v, position: idx, res: elem, ..Default::default() }, at) } else { v })
                    .collect();
                let x = call(&mut b, lib, parent, name, promote, elem, &scalars, at, t);
                acc = b.value(&llvm::InsertElementOp { vector: acc, value: x, position: idx, res: ty, ..Default::default() }, at);
            }
            acc
        } else {
            let Some((name, promote)) = fs.pick(ctx, ty, fast) else { continue };
            call(&mut b, lib, parent, name, promote, ty, &operands, at, t)
        };
        b.ssa.op_mut(o).replace(&[v]);
    }
}

/// `block` 里有没有名为 `name` 的 `llvm.func`
fn declared(ssa: &StaticSingleAssignment<'_>, block: mlircontext::BlockId, name: &str) -> bool {
    let ctx = ssa.ctx();
    ssa.block(block).ops().filter_map(|o| ssa.op(o).get::<llvm::LLVMFuncOp>()).any(|f| matches!(ctx.attr_data(f.sym_name), AttrData::Str { text: lit, .. } if ctx.sym_str(*lit) == name))
}

/// 在 `at` 处声明 `name`（`block` 里已有就不再声明）
fn declare(b: &mut Build<'_, '_>, block: mlircontext::BlockId, name: &str, fty: Ty, c_conv: Option<llvm::CConv>, at: At) {
    let ctx = &b.ssa.ctx().clone();
    if declared(b.ssa, block, name) {
        return;
    }
    b.op(&llvm::LLVMFuncOp { sym_name: ctx.str_attr(&name), function_type: ctx.attr(AttrData::Type(fty)), c_conv, ..Default::default() }, at);
}

/// 标量调用 `name`；`promote` 时 f16 / bf16 的操作数先提升到 `f32`，结果再截回
#[allow(clippy::too_many_arguments)]
fn call(b: &mut Build<'_, '_>, lib: Lib, parent: OpId, name: &str, promote: bool, ty: Ty, operands: &[ValueId], at: At, t: &LlvmTypes) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let f32 = Ty::F32;
    let cty = if promote { f32.clone() } else { ty.clone() };
    let args: Vec<ValueId> = operands
        .iter()
        .map(|&v| {
            let small = matches!(ctx.ty_data(b.ty(v)), TypeData::Float(FloatKind::F16 | FloatKind::BF16));
            if promote && small { b.value(&llvm::FPExtOp { arg: v, res: f32, ..Default::default() }, at) } else { v }
        })
        .collect();
    let name = String::from(name);
    let arg_tys: Vec<Ty> = args.iter().map(|&v| b.ty(v)).collect();
    if let Some(block) = b.ssa.op(parent).parent_block() {
        let fty = t.func_type(ctx, &arg_tys, &[cty.clone()]);
        declare(b, block, &name, fty, lib.cconv(), At::Before(parent));
    }
    let h_result: Vec<mlircontext::Ty> = alloc::vec![cty];
    let c = llvm::CallOp { callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&name)]).into()))), callee_operands: args, result: h_result, c_conv: lib.cconv(), ..Default::default() };
    let r = b.value(&c, at);
    if promote { b.value(&llvm::FPTruncOp { arg: r, res: ty, ..Default::default() }, at) } else { r }
}

/// native 快速版要求的类型：浮点，或 2 / 3 / 4 / 8 / 16 个浮点的一维向量（同上游 `isSPIRVCompatibleFloatOrVec`）
fn native_ok(ctx: &Context, t: Ty) -> bool {
    match ctx.ty_data(t) {
        TypeData::Float(_) => true,
        _ if Shaped::vector(t, ctx).is_some() => matches!(ctx.ty_data(ctx.elem(t)), TypeData::Float(_)) && matches!(Shaped::of(t, ctx).and_then(|s| s.shape), Some(&[Dim::Static(2 | 3 | 4 | 8 | 16)])),
        _ => false,
    }
}

/// 类型的 Itanium 改编：f32 `f`、f16 `Dh`、f64 `d`，向量 `Dv<n>_<元素>`
fn mangle(ctx: &Context, t: Ty) -> String {
    let scalar = |e: Ty| match e {
        Ty::F32 => "f",
        Ty::F16 => "Dh",
        Ty::F64 => "d",
        _ => "",
    };
    match Shaped::of(t, ctx).and_then(|s| s.shape) {
        Some(&[Dim::Static(n)]) if Shaped::vector(t, ctx).is_some() => format!("Dv{n}_{}", scalar(ctx.elem(t))),
        _ => String::from(scalar(t)),
    }
}

/// fastmath 属性（`#arith.fastmath<..>`）
fn fastmath(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<Attr> {
    let d = ssa.op(o).data();
    let a = d.prop_or_attr(ssa.ctx(), "fastmath")?;
    Some(a.clone())
}

/// xevm：fastmath 含 `afn` 的 math（及 `convert_arith` 时的 `arith.divf`）→ 调 `__spirv_ocl_native_*`
/// （上游 `ConvertNativeFuncPattern`）：不拆向量，声明在最近的符号表开头，调用带上 llvm 的 fastmath
pub(super) fn lower_native(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, convert_arith: bool) {
    let ctx = cx.ctx();
    let ops: Vec<OpId> = ssa.op(root).preorder().collect();
    let mut b = Build::new(ssa, cx.dialects());
    for o in ops {
        let name = b.ssa.op(o).name();
        let Some(&(_, native)) = NATIVE_TABLE.iter().find(|(n, _)| *n == name) else { continue };
        if name == "arith.divf" && !convert_arith {
            continue;
        }
        let fm = fastmath(b.ssa, o);
        if !fm.is_some_and(|a| has_afn(ctx, a)) {
            continue;
        }
        let [res] = b.ssa.op(o).results() else { continue };
        let ty = b.ty(*res);
        let operands = b.ssa.op(o).operands().to_vec();
        let tys: Vec<Ty> = operands.iter().map(|&v| b.ty(v)).collect();
        if !native_ok(ctx, ty) || !tys.iter().all(|&t| native_ok(ctx, t)) {
            continue;
        }
        let mut fname = format!("_Z{}{native}", native.len());
        for t in &tys {
            fname.push_str(&mangle(ctx, *t));
        }
        let Some(table) = b.ssa.op(o).ancestors().find(|&p| b.ssa.op(p).is::<builtin::ModuleOp>() || b.ssa.op(p).is::<gpu::GPUModuleOp>()) else { continue };
        let Some(&r) = b.ssa.op(table).regions().first() else { continue };
        let Some(&top) = b.ssa.region(r).blocks().first() else { continue };
        let fty = llvm::LlvmFunc { inputs: tys.clone(), result: Some(ty), variadic: false }.ty(ctx);
        declare(&mut b, top, &fname, fty, None, At::Start(top));
        let flags = crate::passes::conversions::llvm_fastmath(fm.and_then(|a| mlirformat::dialects::arith::FastMathFlags::of(a, ctx)));
        let h_result: Vec<mlircontext::Ty> = alloc::vec![ty];
        let c = llvm::CallOp { callee: Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&fname)]).into()))), callee_operands: operands, fastmath_flags: flags, result: h_result, ..Default::default() };
        let v = b.value(&c, At::Before(o));
        b.ssa.op_mut(o).replace(&[v]);
    }
}
