//! `MathToLibm`：math op → libm 调用（对应 MLIR 的 `-convert-math-to-libm`）。
//!
//! 同 MLIR `populateMathToLibmConversionPatterns`：标量 `f32` / `f64` 的 math op 换成 `func.call @<名字>`（`f32` 用带
//! `f` 后缀的名字，如 `sinf`），模块里补上带 `llvm.readnone` 的 `func.func private` 声明（已有同名符号则不补）；
//! `f16` / `bf16` 先 `arith.extf` 到 `f32` 调用再 `arith.truncf` 回去；向量逐元素 `vector.extract` 后调用再
//! `vector.insert` 进全 0 的向量。跑完还剩 math op 就报错（同 MLIR：math 方言整个非法）。
//!
//! 任务拆分：每个函数一个任务，经 `exec` 并行（[`Split::run_with`]）；各任务交回自己用到的 libm 函数，
//! 外层合并后统一往模块里加声明——任务之间不共享可变状态，不用锁。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, FloatKind, TypeData, Sym, OpId, Ty, ValueId};
use mlirformat::Shaped;
use mlirformat::dialects::{arith, func, vector};
use mlircontext::{At, StaticSingleAssignment};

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
    ("math.rsqrt", "rsqrt"),
    ("math.sin", "sin"),
    ("math.sinh", "sinh"),
    ("math.sqrt", "sqrt"),
    ("math.tan", "tan"),
    ("math.tanh", "tanh"),
    ("math.trunc", "trunc"),
];

/// 用到的 libm 函数（名字、签名），按第一次用到的先后（同名只记第一次）
type Needed = Vec<(String, FunctionType<'static>)>;

impl Pass for MathToLibm {
    fn name(&self) -> &str {
        "convert-math-to-libm"
    }

    /// 要往模块里加声明 / 全局，须在模块上跑（同 mlir-opt 的隐式 module）
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let name = self.name();
        let needed = Split::run_with(name, cx, ssa, op, exec, &|ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId], kids: Vec<Needed>| {
            let mut need = Self::work(cx, ssa, root, skip);
            // 子任务（各函数，按出现先后）在前，本层的在后
            let mut all: Needed = kids.into_iter().flatten().collect();
            all.append(&mut need);
            Ok(all)
        })?;
        Self::declare(cx, ssa, op, needed);
        if let Some(o) = Split::ops_within(ssa, op, &[]).into_iter().find(|&o| ssa.op(o).name().starts_with("math.")) {
            return Err(PassError::new(name, alloc::format!("`{}` 没能转换", ssa.op(o).name())).at(o));
        }
        Ok(())
    }
}

impl MathToLibm {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的 math op 换成调用，交回用到的函数
    fn work(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, skip: &[OpId]) -> Needed {
        let mut need = Needed::new();
        let ops = Split::ops_within(ssa, root, skip);
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            let Some(&(_, base)) = TABLE.iter().find(|(n, _)| b.ssa.op(o).name() == *n) else { continue };
            let [res] = b.ssa.op(o).results() else { continue };
            let ty = b.ty(*res);
            let operands = b.ssa.op(o).operands().to_vec();
            if operands.iter().any(|&v| *b.ssa.value(v).ty() != ty) {
                continue;
            }
            let at = At::Before(o);
            let v = match &ty {
                // VecOpToScalarOp：逐元素拆开
                TypeData::Shaped(sh) if Shaped::vector(&ty).is_ok() => {
                    let Some(shape) = sh.shape.as_ref().and_then(|d| d.iter().map(|x| if let Dim::Static(n) = x { Some(*n) } else { None }).collect::<Option<Vec<i64>>>()) else { continue };
                    let elem = (*sh.elem).clone().into_static();
                    if !matches!(elem, TypeData::Float(FloatKind::F16 | FloatKind::BF16 | FloatKind::F32 | FloatKind::F64)) {
                        continue;
                    }
                    let zero = AttrData::Builtin { name: Str::from("dense"), body: Str::from("<0.000000e+00>"), ty: Some(ty.clone()) };
                    let h_result = b.ssa.cfg().interners().legacy_ty(&ty);
                    let mut acc = b.value(&arith::Constant { value: zero, result: h_result, ..Default::default() }, at);
                    let n: i64 = shape.iter().product();
                    for lin in 0..n {
                        let mut pos = alloc::vec![0i64; shape.len()];
                        let mut r = lin;
                        for d in (0..shape.len()).rev() {
                            pos[d] = r % shape[d];
                            r /= shape[d];
                        }
                        let static_position = Attribute::dense_array(64, &pos[..]);
                        let scalars: Vec<ValueId> = operands
                            .iter()
                            .map(|&v| b.value(&vector::ExtractOp { source: v, static_position: static_position.clone(), result: b.ssa.cfg().interners().legacy_ty(&elem), ..Default::default() }, at))
                            .collect();
                        let Some(x) = scalar(&mut b, base, &elem, &scalars, at, &mut need) else { break };
                        let h1 = b.ssa.cfg().interners().legacy_ty(&ty);
                        acc = b.value(&vector::InsertOp { value_to_store: x, dest: acc, static_position, result: h1, ..Default::default() }, at);
                    }
                    acc
                }
                _ => match scalar(&mut b, base, &ty, &operands, at, &mut need) {
                    Some(v) => v,
                    None => continue,
                },
            };
            b.ssa.op_mut(o).replace(&[v]);
        }
        need
    }

    /// 在模块（`root`）开头补上还没有的声明：按第一次用到的先后逐个插在开头（同 MLIR，结果是倒序）
    fn declare(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, needed: Needed) {
        let Some(&r) = ssa.op(root).regions().first() else { return };
        let Some(&top) = ssa.region(r).blocks().first() else { return };
        let mut existing: Vec<String> = ssa.block(top).ops().filter_map(|o| ssa.op(o).get::<func::FuncOp>()).map(|f| f.sym_name).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for (name, sig) in needed {
            if existing.contains(&name) {
                continue;
            }
            existing.push(name.clone());
            b.op(
                &func::FuncOp {
                    sym_name: name,
                    function_type: TypeData::Function(alloc::boxed::Box::new(sig)),
                    sym_visibility: Some(String::from("private")),
                    attrs: alloc::vec![NamedAttr { name: Str::from("llvm.readnone"), value: Some(AttrData::Unit) }],
                    ..Default::default()
                },
                At::Start(top),
            );
        }
    }
}

/// 标量调用（ScalarOpToLibmCall）；`f16` / `bf16` 先提升到 `f32`（PromoteOpToF32）；其他类型为 `None`
fn scalar(b: &mut Build<'_, '_>, base: &str, ty: Ty, operands: &[ValueId], at: At, need: &mut Needed) -> Option<ValueId> {
    match ty {
        Ty::F64 => Some(call(b, String::from(base), ty, operands, at, need)),
        Ty::F32 => Some(call(b, alloc::format!("{base}f"), ty, operands, at, need)),
        TypeData::Float(FloatKind::F16 | FloatKind::BF16) => {
            let f32 = Ty::F32;
            let out_ty = b.ssa.cfg().interners().legacy_ty(&f32);
            let ext: Vec<ValueId> = operands.iter().map(|&v| b.value(&arith::ExtF { input: v, out: out_ty, ..Default::default() }, at)).collect();
            let r = call(b, alloc::format!("{base}f"), &f32, &ext, at, need);
            Some(b.value(&arith::TruncF { input: r, out: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, at))
        }
        _ => None,
    }
}

fn call(b: &mut Build<'_, '_>, name: String, ty: Ty, operands: &[ValueId], at: At, need: &mut Needed) -> ValueId {
    let c = b.op(
        &func::Call {
            callee: AttrData::SymbolRef(alloc::vec![Str::from(name.clone())]),
            operands: operands.to_vec(),
            results: alloc::vec![b.ssa.cfg().interners().legacy_ty(&ty)],
            ..Default::default()
        },
        at,
    );
    if !need.iter().any(|(n, _)| *n == name) {
        need.push((name, FunctionType { inputs: alloc::vec![ty.clone(); operands.len()], results: alloc::vec![ty.clone()] }));
    }
    b.ssa.op(c).result(0)
}
