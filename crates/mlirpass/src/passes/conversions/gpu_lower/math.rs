//! math（及 `arith.remf`）→ 调 `__ocml_*`（上游 `populateMathToROCDLConversionPatterns`：`OpToFuncCallLowering` +
//! `ScalarizeVectorOpLowering`）。
//!
//! `f16` 调 `_f16` 版本，`bf16` 先 `llvm.fpext` 到 `f32` 调用再 `llvm.fptrunc` 回去；一维向量逐元素
//! `llvm.extractelement` 调用后 `llvm.insertelement` 进 `llvm.mlir.poison`。`f32` 名字为空的（`exp`、`log`）留给
//! math-to-llvm 转成 intrinsic。声明 `llvm.func @__ocml_*` 插在第一次用到它的函数前（同上游 `appendOrGetFuncOp`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, IntoStatic, FloatKind, OpId, Str, Type, ValueId, VectorType};
use mlirformat::dialects::{func, gpu, llvm};
use mlirformat::{At, SsaCfg};

use super::super::{Build, LlvmTypes};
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

/// 标量浮点类型对应的后缀；`None`：不转
fn suffix(t: &Type<'_>, f32_ok: bool) -> Option<&'static str> {
    match t {
        Type::Float(FloatKind::F16) => Some("f16"),
        Type::Float(FloatKind::BF16 | FloatKind::F32) if f32_ok => Some("f32"),
        Type::Float(FloatKind::F64) => Some("f64"),
        _ => None,
    }
}

fn is_func(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    op.get::<func::FuncOp>().is_some() || op.get::<llvm::LLVMFuncOp>().is_some() || op.get::<gpu::Func>().is_some()
}

/// 已声明的 ocml 函数

struct Decls {
    names: Vec<String>,
}

/// 模块 `m` 里的 math op 换成调用
pub(super) fn lower(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, m: OpId, t: &LlvmTypes) {
    let ops: Vec<OpId> = ssa.op(m).preorder().collect();
    let mut decls = Decls { names: existing(ssa, m) };
    let mut b = Build::new(ssa, cx.dialects());
    for o in ops {
        let Some(&(_, stem, f32_ok)) = TABLE.iter().find(|(n, _, _)| b.ssa.op(o).name() == *n) else { continue };
        let Some(parent) = b.ssa.op(o).ancestors().find(|&p| is_func(b.ssa, p)) else { continue };
        let [res] = b.ssa.op(o).results() else { continue };
        let ty = b.ty(*res);
        let operands = b.ssa.op(o).operands().to_vec();
        let at = At::Before(o);
        let v = if VectorType::try_from(&ty).is_ok() {
            let Some(&[Dim::Static(n)]) = ty.shape() else { continue };
            let elem = ty.element_type().clone().into_static();
            if suffix(&elem, f32_ok).is_none() {
                continue;
            }
            let mut acc = b.value(&llvm::PoisonOp { res: ty.clone(), ..Default::default() }, at);
            for i in 0..n {
                let idx = b.value(&llvm::ConstantOp { value: Attribute::of_int(i.into(), t.index()), res: t.index(), ..Default::default() }, at);
                let scalars: Vec<ValueId> = operands
                    .iter()
                    .map(|&v| if VectorType::try_from(&b.ty(v)).is_ok() { b.value(&llvm::ExtractElementOp { vector: v, position: idx, res: elem.clone(), ..Default::default() }, at) } else { v })
                    .collect();
                let x = call(&mut b, &mut decls, parent, stem, &elem, &scalars, at, t);
                acc = b.value(&llvm::InsertElementOp { vector: acc, value: x, position: idx, res: ty.clone(), ..Default::default() }, at);
            }
            acc
        } else {
            if suffix(&ty, f32_ok).is_none() {
                continue;
            }
            call(&mut b, &mut decls, parent, stem, &ty, &operands, at, t)
        };
        b.ssa.op_mut(o).replace(&[v]);
    }
}

/// 模块顶层已有的 `llvm.func` 名
fn existing(ssa: &SsaCfg<'_>, m: OpId) -> Vec<String> {
    let Some(&r) = ssa.op(m).regions().first() else { return Vec::new() };
    let Some(&top) = ssa.region(r).blocks().first() else { return Vec::new() };
    ssa.block(top)
        .ops()
        .filter_map(|o| ssa.op(o).get::<llvm::LLVMFuncOp>())
        .filter_map(|f| match f.sym_name {
            Attribute::Str { lit, .. } => Some(String::from(&*lit)),
            _ => None,
        })
        .collect()
}

/// 标量调用；`bf16` 提升到 `f32`
#[allow(clippy::too_many_arguments)]
fn call(b: &mut Build<'_, '_>, decls: &mut Decls, parent: OpId, stem: &str, ty: &Type<'static>, operands: &[ValueId], at: At, t: &LlvmTypes) -> ValueId {
    let promote = matches!(ty, Type::Float(FloatKind::BF16));
    let f32 = Type::Float(FloatKind::F32);
    let cty = if promote { f32.clone() } else { ty.clone() };
    let args: Vec<ValueId> = if promote { operands.iter().map(|&v| b.value(&llvm::FPExtOp { arg: v, res: f32.clone(), ..Default::default() }, at)).collect() } else { operands.to_vec() };
    let name = format!("__ocml_{stem}_{}", suffix(&cty, true).unwrap_or("f32"));
    let arg_tys: Vec<Type<'static>> = args.iter().map(|&v| b.ty(v)).collect();
    if !decls.names.contains(&name) {
        decls.names.push(name.clone());
        let fty = t.func_type(&arg_tys, &[cty.clone()]);
        b.op(&llvm::LLVMFuncOp { sym_name: Attribute::Str { lit: Str::from(name.clone()), ty: None }, function_type: Attribute::Type(fty), ..Default::default() }, At::Before(parent));
    }
    let c = llvm::CallOp { callee: Some(Attribute::SymbolRef(alloc::vec![Str::from(name)])), callee_operands: args, result: alloc::vec![cty], ..Default::default() };
    let r = b.value(&c, at);
    if promote { b.value(&llvm::FPTruncOp { arg: r, res: ty.clone(), ..Default::default() }, at) } else { r }
}
