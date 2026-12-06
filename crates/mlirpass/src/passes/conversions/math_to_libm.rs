//! `MathToLibm`：math op → libm 调用（对应 MLIR 的 `-convert-math-to-libm`）。
//!
//! 标量 `f32` / `f64` 的 math op 换成 `func.call @<名字>`（`f32` 用带 `f` 后缀的名字，如 `sinf`），模块里补上
//! `func.func private` 声明（已有同名符号则不补）。向量与其他浮点类型不转（留下报错）。
//!
//! 任务拆分：每个函数一个任务，经 `exec` 并行（[`Split::run_with`]）；各任务交回自己用到的 libm 函数，
//! 外层合并后统一往模块里加声明——任务之间不共享可变状态，不用锁。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, FloatKind, FunctionType, OpId, Str, Type};
use mlirformat::dialects::func;
use mlirformat::{At, Exec, SsaCfg};

use super::{Build, Split};
use crate::{Pass, PassCx, PassError};

/// math → libm 调用
#[derive(Debug, Default, Clone, Copy)]
pub struct MathToLibm;

impl MathToLibm {
    pub fn new() -> Self {
        Self
    }
}

/// math op 名 → libm 名（`f64` 版本）
const TABLE: &[(&str, &str)] = &[
    ("math.absf", "fabs"),
    ("math.acos", "acos"),
    ("math.acosh", "acosh"),
    ("math.asin", "asin"),
    ("math.asinh", "asinh"),
    ("math.atan", "atan"),
    ("math.atan2", "atan2"),
    ("math.atanh", "atanh"),
    ("math.cbrt", "cbrt"),
    ("math.ceil", "ceil"),
    ("math.copysign", "copysign"),
    ("math.cos", "cos"),
    ("math.cosh", "cosh"),
    ("math.erf", "erf"),
    ("math.erfc", "erfc"),
    ("math.exp", "exp"),
    ("math.exp2", "exp2"),
    ("math.expm1", "expm1"),
    ("math.floor", "floor"),
    ("math.fma", "fma"),
    ("math.log", "log"),
    ("math.log10", "log10"),
    ("math.log1p", "log1p"),
    ("math.log2", "log2"),
    ("math.powf", "pow"),
    ("math.round", "round"),
    ("math.roundeven", "roundeven"),
    ("math.sin", "sin"),
    ("math.sinh", "sinh"),
    ("math.sqrt", "sqrt"),
    ("math.tan", "tan"),
    ("math.tanh", "tanh"),
    ("math.trunc", "trunc"),
];

/// 用到的 libm 函数：名字 → 签名
type Needed = BTreeMap<String, FunctionType<'static>>;

impl Pass for MathToLibm {
    fn name(&self) -> &str {
        "convert-math-to-libm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        let needed = Split::run_with(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId], kids: Vec<Needed>| {
            let mut need = Self::work(cx, ssa, root, skip);
            for k in kids {
                need.extend(k);
            }
            Ok(need)
        })?;
        Self::declare(cx, ssa, op, needed);
        if let Some(o) = Split::ops_within(ssa, op, &[]).into_iter().find(|&o| TABLE.iter().any(|(n, _)| ssa.name(o) == *n)) {
            return Err(PassError::new(name, alloc::format!("`{}` 没能转换（只转标量 f32 / f64）", ssa.name(o))));
        }
        Ok(())
    }
}

impl MathToLibm {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的 math op 换成调用，交回用到的函数
    fn work(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Needed {
        let mut need = Needed::new();
        let ops = Split::ops_within(ssa, root, skip);
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            let Some(&(_, base)) = TABLE.iter().find(|(n, _)| b.ssa.name(o) == *n) else { continue };
            let [res] = b.ssa.results(o) else { continue };
            let ty = b.ty(*res);
            let name = match ty {
                Type::Float(FloatKind::F64) => String::from(base),
                Type::Float(FloatKind::F32) => alloc::format!("{base}f"),
                _ => continue,
            };
            let operands = b.ssa.operands(o).to_vec();
            if operands.iter().any(|&v| *b.ssa.value_type(v) != ty) {
                continue;
            }
            let call = b.op(
                &func::Call {
                    callee: Attribute::SymbolRef(alloc::vec![Str::from(name.clone())]),
                    operands: operands.clone(),
                    results: alloc::vec![ty.clone()],
                    ..Default::default()
                },
                At::Before(o),
            );
            let v = b.ssa.result(call, 0);
            b.ssa.replace_op(o, &[v]);
            need.insert(name, FunctionType { inputs: alloc::vec![ty.clone(); operands.len()], results: alloc::vec![ty] });
        }
        need
    }

    /// 在模块（`root`）开头补上还没有的声明
    fn declare(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, needed: Needed) {
        let Some(&r) = ssa.regions(root).first() else { return };
        let Some(&top) = ssa.blocks(r).first() else { return };
        let existing: Vec<String> = ssa.block_ops(top).filter_map(|o| ssa.get::<func::FuncOp>(o)).map(|f| f.sym_name).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for (name, sig) in needed.into_iter().rev() {
            if existing.contains(&name) {
                continue;
            }
            b.op(
                &func::FuncOp {
                    sym_name: name,
                    function_type: Type::Function(alloc::boxed::Box::new(sig)),
                    sym_visibility: Some(String::from("private")),
                    ..Default::default()
                },
                At::Start(top),
            );
        }
    }
}
