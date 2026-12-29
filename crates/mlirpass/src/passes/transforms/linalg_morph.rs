//! `LinalgMorph`：linalg op 在三种形态间互换（对应 MLIR 的 `-linalg-morph-ops`）：命名 op（`linalg.add`、
//! `linalg.matmul` ..）、类别 op（`linalg.elementwise`、`linalg.contract`）、`linalg.generic`。
//! `LinalgSpecialize`（`-linalg-specialize-generic-ops`）是其中 generic → 命名 op 一个方向。
//!
//! - 命名 → 类别：逐元素的命名 op 换成 `linalg.elementwise`（同 `NamedToElementwise.cpp`）。
//! - 类别 → 命名：maps 全是恒等的 `linalg.elementwise` 按 kind 换成命名 op（同 `CategoryToNamedOp.cpp`）。
//! - 命名 / 类别 → generic：见 [`LinalgGeneralize`](super::LinalgGeneralize)。
//! - generic → 命名 / 类别（同 `Specialize.cpp` 的 `specializeGenericOp`）：函数体只有一个运算的逐元素 generic
//!   （二元时操作数次序反了就把输入对调；类别形态下一元加外部标量的写成带广播 map 的二元）；乘加的缩并
//!   （matmul、batch_matmul，类别形态为 `linalg.contract`；`cast` 看函数体里转换的有无符号）；copy；fill
//!   （函数体交出常量，或交出标量输入）；broadcast；transpose。卷积还没有。
//!
//! 改写都在一轮里按先序做，之后同上游的贪心驱动跑一遍没有规则的规范化（折叠、删死代码、常量提到入口）。
//! 改写前先跑一遍，使函数体里的常量先提出去（fill 的值要在 op 外面）。新的命名 op 沿用原来的函数体
//! （语义相同；只有二元次序对调、标量变输入时改函数体的操作数 / 块参数），`fill` 等函数体另造。

use crate::consts::CtxBuild;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, Sym, Op, Operation, OpId, RegionId, Traits, Ty, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::linalg;
use mlircontext::{At, Def, StaticSingleAssignment};

use super::Canonicalize;
use super::linalg_generalize::{GeneralizeTable, generalize};
use crate::{Pass, PassCx, PassError, RuleTable};

/// 改写的方向（`-linalg-morph-ops` 的各个选项）
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MorphDirections {
    pub named_to_category: bool,
    pub category_to_generic: bool,
    pub named_to_generic: bool,
    pub generic_to_named: bool,
    pub generic_to_category: bool,
    pub category_to_named: bool,
}

/// linalg op 形态互换
pub struct LinalgMorph {
    dirs: MorphDirections,
    /// 先把带转置 / 广播输入的 generic 拆开（`-linalg-specialize-generic-ops` 才有，上游
    /// `populateDecomposeProjectedPermutationPatterns`）
    decompose: bool,
    name: &'static str,
    table: GeneralizeTable,
    driver: Canonicalize,
}

impl LinalgMorph {
    pub fn new(dirs: MorphDirections) -> Self {
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = RuleTable::new();
        Self { dirs, decompose: false, name: "linalg-morph-ops", table: GeneralizeTable::upstream(), driver }
    }

    /// `-linalg-specialize-generic-ops`：generic → 命名 op
    pub fn specialize() -> Self {
        Self { name: "linalg-specialize-generic-ops", decompose: true, ..Self::new(MorphDirections { generic_to_named: true, ..Default::default() }) }
    }
}

impl Pass for LinalgMorph {
    fn name(&self) -> &str {
        self.name
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let d = self.dirs;
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| o != root && ssa.op(o).name().starts_with("linalg.")).collect();
        for op in work {
            if !ssa.op(op).exists() {
                continue;
            }
            let name = String::from(ssa.op(op).name());
            if d.named_to_category && named_kind(&name).is_some() {
                named_to_category(cx, ssa, &self.table, op);
            } else if d.category_to_named && name == "linalg.elementwise" && category_to_named(cx, ssa, op) {
            } else if (d.named_to_generic || d.category_to_generic) && name != "linalg.generic" {
                if let Some(parts) = self.table.parts(ssa, op) {
                    generalize(cx, ssa, op, parts);
                }
            } else if (d.generic_to_named || d.generic_to_category) && name == "linalg.generic" {
                let op = if self.decompose { decompose_projected_permutation(cx, ssa, op).unwrap_or(op) } else { op };
                specialize(cx, ssa, op, d.generic_to_category);
            }
        }
        self.driver.run(cx, ssa, root, exec)
    }
}

// ---- 共用 ----

/// 逐元素命名 op ↔ `linalg.elementwise` 的 kind（命名 → 类别只换这些，同上游）
const NAMED_KINDS: [(&str, &str); 20] = [
    ("linalg.select", "select"),
    ("linalg.add", "add"),
    ("linalg.sub", "sub"),
    ("linalg.mul", "mul"),
    ("linalg.div", "div"),
    ("linalg.div_unsigned", "div_unsigned"),
    ("linalg.powf", "powf"),
    ("linalg.exp", "exp"),
    ("linalg.log", "log"),
    ("linalg.abs", "abs"),
    ("linalg.ceil", "ceil"),
    ("linalg.floor", "floor"),
    ("linalg.negf", "negf"),
    ("linalg.reciprocal", "reciprocal"),
    ("linalg.round", "round"),
    ("linalg.sqrt", "sqrt"),
    ("linalg.rsqrt", "rsqrt"),
    ("linalg.square", "square"),
    ("linalg.tanh", "tanh"),
    ("linalg.erf", "erf"),
];

fn named_kind(name: &str) -> Option<&'static str> {
    NAMED_KINDS.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
}

/// kind 对应的逐元素命名 op（没有的为 `None`）：名字与状态
fn named_elementwise<'a>(kind: &str, inputs: Vec<ValueId>, outputs: Vec<ValueId>, result_tensors: Vec<Ty>, ctx: &Context) -> Option<(&'static str, Operation)> {
    let (name, st) = match kind {
        "exp" => ("exp", linalg::Exp { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "log" => ("log", linalg::Log { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "abs" => ("abs", linalg::Abs { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "ceil" => ("ceil", linalg::Ceil { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "floor" => ("floor", linalg::Floor { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "negf" => ("negf", linalg::Negf { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "reciprocal" => ("reciprocal", linalg::Reciprocal { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "round" => ("round", linalg::Round { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "sqrt" => ("sqrt", linalg::Sqrt { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "rsqrt" => ("rsqrt", linalg::Rsqrt { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "square" => ("square", linalg::Square { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "tanh" => ("tanh", linalg::Tanh { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "erf" => ("erf", linalg::Erf { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "add" => ("add", linalg::Add { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "sub" => ("sub", linalg::Sub { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "mul" => ("mul", linalg::Mul { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "div" => ("div", linalg::Div { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "div_unsigned" => ("div_unsigned", linalg::DivUnsigned { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "max_signed" => ("max", linalg::Max { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "min_signed" => ("min", linalg::Min { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "powf" => ("powf", linalg::Powf { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        "select" => ("select", linalg::Select { inputs, outputs, result_tensors, ..Default::default() }.state(ctx)),
        _ => return None,
    };
    Some((name, st))
}

/// 在 `before` 前建 linalg 的 op `name`（不带方言前缀）
pub(super) fn place<'a>(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, name: &str, mut st: Operation, before: OpId) -> OpId {
    st.loc = ssa.op(before).data().loc();
    cx.dialects().create_state(ssa, format!("linalg.{name}"), st, At::Before(before))
}

/// `new` 顶替 `old`：结果换过去，删掉 `old`
pub(super) fn replace(ssa: &mut StaticSingleAssignment<'_>, old: OpId, new: OpId) {
    let (from, to) = (ssa.op(old).results().to_vec(), ssa.op(new).results().to_vec());
    for (o, n) in from.into_iter().zip(to) {
        ssa.value_mut(o).replace_all_uses(n);
    }
    ssa.op_mut(old).erase();
}

/// 把 `from` 的块挪进 `new` 的第一个 region
pub(super) fn move_body(ssa: &mut StaticSingleAssignment<'_>, from: RegionId, new: OpId) {
    let r = ssa.op(new).regions()[0];
    ssa.region_mut(from).splice(r, 0);
}

/// 给 `new` 造函数体：块参数是各操作数的元素类型，交出第一个参数（copy / fill / broadcast 的函数体）
fn yield_first(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, new: OpId) {
    let ctx = cx.ctx();
    let r = ssa.op(new).regions()[0];
    let b = ssa.region_mut(r).add_block();
    let operands = ssa.op(new).operands().to_vec();
    let mut args = Vec::new();
    for v in operands {
        let ty = ctx.elem(ssa.value(v).ty()).clone();
        args.push({ let h_ty = ty; ssa.block_mut(b).add_arg(h_ty, None) });
    }
    cx.dialects().create_op(ssa, &linalg::Yield { values: args.into_iter().take(1).collect(), ..Default::default() }, At::End(b));
}

pub(super) fn maps_attr(ctx: &Context, maps: &[AffineMap]) -> Attr {
    ctx.attr(AttrData::Array(maps.iter().map(|m| m.attr(ctx)).collect()))
}

/// `#linalg.elementwise_kind<kind>`
fn kind_attr(ctx: &Context, kind: &str) -> Attr {
    crate::consts::raw_attr(ctx, "linalg.elementwise_kind", &format!("<{kind}>"))
}

/// `#linalg.type_fn<cast_unsigned>`
fn cast_unsigned(ctx: &Context) -> Attr {
    crate::consts::raw_attr(ctx, "linalg.type_fn", "<cast_unsigned>")
}

// ---- 命名 ↔ 类别 ----

fn named_to_category(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, table: &GeneralizeTable, op: OpId) {
    let ctx = cx.ctx();
    let Some(kind) = named_kind(ssa.op(op).name()) else { return };
    let Some(p) = table.parts(ssa, op) else { return };
    let maps = p.maps.unwrap_or_else(|| {
        let n = p.outputs.first().map_or(0, |&o| Shaped::of(ssa.value(o).ty(), ctx).and_then(|s| s.shape).map_or(0, |d| d.len() as u32));
        p.inputs.iter().chain(&p.outputs).map(|&v| if Shaped::of(ssa.value(v).ty(), ctx).and_then(|s| s.shape).map_or(0, |d| d.len() as u32) == 0 { AffineMap { dims: n, syms: 0, results: Vec::new() } } else { AffineMap::identity(n) }).collect()
    });
    let e = linalg::Elementwise { inputs: p.inputs, outputs: p.outputs, kind: kind_attr(ctx, kind), indexing_maps: Some(maps_attr(ctx, &maps)), result_tensors: p.result_tensors, ..Default::default() };
    let new = place(cx, ssa, "elementwise", e.state(ssa.ctx()), op);
    move_body(ssa, p.region, new);
    replace(ssa, op, new);
}

/// maps 全是恒等时换成命名 op；换了返回 `true`
fn category_to_named(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> bool {
    let Some(e) = ssa.op(op).get::<linalg::Elementwise>() else { return false };
    let maps = e.indexing_maps.as_ref().and_then(linalg::NamedParts::maps_of).unwrap_or_default();
    if !maps.iter().all(AffineMap::is_identity) {
        return false;
    }
    let Some(kind) = (match &e.kind {
        AttrData::Extended { ext, .. } => ext.body.as_deref().and_then(|b| b.strip_prefix('<')?.strip_suffix('>')).map(String::from),
        _ => None,
    }) else {
        return false;
    };
    let Some((name, st)) = named_elementwise(&kind, e.inputs.clone(), e.outputs.clone(), e.result_tensors.clone(), ssa.ctx()) else { return false };
    let new = place(cx, ssa, name, st, op);
    move_body(ssa, e.region, new);
    replace(ssa, op, new);
    true
}

// ---- generic → 命名 / 类别 ----

/// 要特化的 generic 的各部分
struct G {
    op: OpId,
    inputs: Vec<ValueId>,
    outputs: Vec<ValueId>,
    maps: Vec<AffineMap>,
    parallel: bool,
    region: RegionId,
    results: Vec<Ty>,
    /// 函数体（唯一的块）的参数与其中的 op（最后一个是 yield）
    args: Vec<ValueId>,
    body: Vec<OpId>,
}

impl G {
    fn of(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Self> {
        let ctx = ssa.ctx();
        let g = ssa.op(op).get::<linalg::Generic>()?;
        let maps = linalg::NamedParts::maps_of(ctx, &g.indexing_maps)?;
        let AttrData::Array(iters) = ctx.attr_data(g.iterator_types) else { return None };
        let parallel = iters.iter().all(|i| matches!(ctx.attr_data(*i), AttrData::Extended { ext, .. } if ext.body.as_deref() == Some("<parallel>")));
        let &[block] = ssa.region(g.region).blocks() else { return None };
        Some(G {
            op,
            args: ssa.block(block).args().to_vec(),
            body: ssa.block(block).ops().collect(),
            inputs: g.inputs,
            outputs: g.outputs,
            maps,
            parallel,
            region: g.region,
            results: g.result_tensors,
        })
    }

    /// 函数体用到了第 `i` 个操作数（块参数）
    fn uses(&self, ssa: &StaticSingleAssignment<'_>, i: usize) -> bool {
        self.args.get(i).is_some_and(|&a| ssa.value(a).has_uses())
    }

    /// 函数体只有 yield，交出的都是块参数（MLIR 的 `isSingleYieldOp`）
    fn single_yield(&self, ssa: &StaticSingleAssignment<'_>) -> bool {
        self.body.len() == 1 && ssa.op(self.body[0]).operands().iter().all(|v| self.args.contains(v))
    }
}

/// 输入的 map 是带转置 / 广播的投影排列时，先 `linalg.transpose` / `linalg.broadcast` 成与循环同形的张量，map 换成恒等
/// （上游 `DecomposeProjectedPermutation`）；改了返回新的 generic
fn decompose_projected_permutation(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Option<OpId> {
    let ctx = cx.ctx();
    let g = G::of(ssa, op)?;
    let tensors = g.inputs.iter().chain(&g.outputs).all(|&v| Shaped::tensor(ssa.value(v).ty(), ctx).is_some());
    if !tensors || (g.inputs.len() == 1 && g.outputs.len() == 1) || g.single_yield(ssa) || !g.parallel || !g.maps.iter().all(AffineMap::is_projected_permutation) {
        return None;
    }
    let shapes: Vec<Vec<i64>> = g.inputs.iter().chain(&g.outputs).map(|&v| Shaped::dims_of(ssa.value(v).ty(), ctx)).collect::<Option<_>>()?;
    if shapes.iter().flatten().any(|&d| d == i64::MIN) {
        return None;
    }
    // 循环的静态范围：第一个直接以该维为下标的操作数维
    let n = g.maps.first()?.dims as usize;
    let mut loops = vec![None; n];
    for (m, shape) in g.maps.iter().zip(&shapes) {
        for (i, e) in m.results.iter().enumerate() {
            if let AffineExpr::Dim(d) = e
                && loops[*d as usize].is_none()
            {
                loops[*d as usize] = Some(shape[i]);
            }
        }
    }
    let loops: Vec<i64> = loops.into_iter().collect::<Option<_>>()?;
    let dense = |v: &[i64]| ctx.dense_array(64, &v[..]);
    let mut inputs = g.inputs.clone();
    let mut maps = g.maps.clone();
    let mut changed = false;
    for i in 0..g.inputs.len() {
        if maps[i].is_identity() {
            continue;
        }
        let elem = ctx.elem(ssa.value(inputs[i]).ty());
        let minor: Vec<i64> = maps[i].results.iter().map(|e| if let AffineExpr::Dim(d) = e { i64::from(*d) } else { 0 }).collect();
        let mut sorted = minor.clone();
        sorted.sort_unstable();
        if minor != sorted {
            // 转置：先排成维序
            let mut perm = vec![0i64; minor.len()];
            for (k, m) in minor.iter().enumerate() {
                let r = sorted.iter().position(|x| x == m).unwrap_or(0);
                perm[r] = k as i64;
            }
            let src = &shapes[i];
            let tshape: Vec<i64> = perm.iter().map(|&p| src[p as usize]).collect();
            let ty = ctx.tensor(&tshape, elem.clone());
            let e = place_tensor_empty(cx, ssa, ty.clone(), op);
            let t = linalg::Transpose { input: inputs[i], init: e, permutation: dense(&perm), result: vec![ty], ..Default::default() };
            let new = place(cx, ssa, "transpose", t.state(ssa.ctx()), op);
            yield_first(cx, ssa, new);
            inputs[i] = ssa.op(new).results()[0];
            changed = true;
        }
        let bcast: Vec<i64> = (0..n as i64).filter(|d| !sorted.contains(d)).collect();
        if !bcast.is_empty() {
            let ty = ctx.tensor(&loops, elem);
            let e = place_tensor_empty(cx, ssa, ty.clone(), op);
            let b = linalg::Broadcast { input: inputs[i], init: e, dimensions: dense(&bcast), result: vec![ty], ..Default::default() };
            let new = place(cx, ssa, "broadcast", b.state(ssa.ctx()), op);
            yield_first(cx, ssa, new);
            inputs[i] = ssa.op(new).results()[0];
            changed = true;
        }
        maps[i] = AffineMap::identity(n as u32);
    }
    if !changed {
        return None;
    }
    let old = ssa.op(op).get::<linalg::Generic>()?;
    let ng = linalg::Generic { inputs, indexing_maps: maps_attr(ctx, &maps), ..old };
    let new = place(cx, ssa, "generic", ng.state(ssa.ctx()), op);
    move_body(ssa, g.region, new);
    replace(ssa, op, new);
    Some(new)
}

/// 在 `before` 前建静态形状的 `tensor.empty`
fn place_tensor_empty(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, ty: Ty, before: OpId) -> ValueId {
    let mut st = mlirformat::dialects::tensor::EmptyOp { result: ty, ..Default::default() }.state(ssa.ctx());
    st.loc = ssa.op(before).data().loc();
    let e = cx.dialects().create_state(ssa, String::from("tensor.empty"), st, At::Before(before));
    ssa.op(e).results()[0]
}

fn specialize(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, category: bool) {
    let Some(g) = G::of(ssa, op) else { return };
    if elementwise(cx, ssa, &g, category) || contraction(cx, ssa, &g, category) || category {
        return;
    }
    let _ = copy(cx, ssa, &g) || fill(cx, ssa, &g) || broadcast(cx, ssa, &g) || transpose(cx, ssa, &g);
}

/// 逐元素：函数体是一个运算加 yield
fn elementwise(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, g: &G, category: bool) -> bool {
    let ctx = cx.ctx();
    let arity = g.inputs.len();
    if !g.parallel || g.maps.first().is_none_or(|m| m.dims == 0) || !(arity == 1 || arity == 2) || g.outputs.len() != 1 {
        return false;
    }
    let identity = g.maps.iter().all(AffineMap::is_identity);
    if !identity && !category {
        return false;
    }
    if g.uses(ssa, arity) || g.body.len() != 2 {
        return false;
    }
    let (payload, yield_) = (g.body[0], g.body[1]);
    let operands = ssa.op(payload).operands().to_vec();
    if operands.len() < arity || ssa.op(payload).results().len() != 1 || ssa.op(yield_).operands() != [ssa.op(payload).results()[0]] {
        return false;
    }
    if !(0..arity).all(|i| g.uses(ssa, i)) {
        return false;
    }
    let name = String::from(ssa.op(payload).name());
    let unary = arity == 1;
    let swapped = !unary && operands[0] != g.args[0];
    let scalar = if unary && operands.len() == 2 { operands.iter().position(|v| !g.args.contains(v)) } else { None };
    // 一元
    let mut kind: Option<(&str, bool)> = None;
    if unary {
        let lhs_one = || {
            ssa.value(operands[0]).defining_op().and_then(|d| ssa.op(d).get::<mlirformat::dialects::arith::Constant>()).is_some_and(|c| matches!(ctx.attr_data(c.value), AttrData::Float { .. }) && c.value.float_at(c.result).is_some_and(|f| f.to_f64() == 1.0))
        };
        kind = match name.as_str() {
            "math.exp" => Some(("exp", true)),
            "math.log" => Some(("log", true)),
            "math.absf" => Some(("abs", true)),
            "math.ceil" => Some(("ceil", true)),
            "math.floor" => Some(("floor", true)),
            "arith.negf" => Some(("negf", true)),
            "arith.divf" if lhs_one() => Some(("reciprocal", false)),
            "math.round" => Some(("round", true)),
            "math.sqrt" => Some(("sqrt", true)),
            "math.rsqrt" => Some(("rsqrt", true)),
            "arith.mulf" if operands.len() == 2 && operands[0] == operands[1] => Some(("square", true)),
            "math.tanh" => Some(("tanh", true)),
            "math.erf" => Some(("erf", true)),
            _ if category => match name.strip_prefix("math.") {
                Some(k @ ("sin" | "cos" | "tan" | "acos" | "acosh" | "asin" | "asinh" | "atan" | "atanh" | "log10" | "log1p" | "log2")) => Some((k, true)),
                _ => None,
            },
            _ => None,
        };
        if kind.is_none() && (!category || scalar.is_none()) {
            return false;
        }
    }
    if kind.is_none() {
        let all_bool = operands.iter().all(|&v| matches!(ctx.ty_data(ssa.value(v).ty()), TypeData::Integer { width: 1, .. }));
        kind = match name.as_str() {
            "arith.addi" | "arith.addf" | "complex.add" => Some("add"),
            "arith.ori" if all_bool => Some("add"),
            "arith.subi" | "arith.subf" | "complex.sub" => Some("sub"),
            "arith.muli" | "arith.mulf" | "complex.mul" => Some("mul"),
            "arith.andi" if all_bool => Some("mul"),
            "arith.divsi" | "arith.divf" | "complex.div" => Some("div"),
            "arith.divui" => Some("div_unsigned"),
            "arith.maxsi" | "arith.maximumf" => Some("max_signed"),
            "arith.minsi" | "arith.minimumf" => Some("min_signed"),
            "arith.maxui" if category => Some("max_unsigned"),
            "arith.minui" if category => Some("min_unsigned"),
            "math.powf" => Some("powf"),
            _ => None,
        }
        .map(|k| (k, true));
    }
    let Some((kind, hoist)) = kind else { return false };
    let mut inputs = g.inputs.clone();
    let mut maps = g.maps.clone();
    if swapped {
        inputs.swap(0, 1);
        maps.swap(0, 1);
    }
    let made = if category {
        let mut extra = None;
        if let (Some(i), true) = (scalar, hoist) {
            inputs.insert(i, operands[i]);
            maps.insert(i, AffineMap { dims: g.maps[0].dims, syms: 0, results: Vec::new() });
            extra = Some(i);
        }
        let e = linalg::Elementwise { inputs, outputs: g.outputs.clone(), kind: kind_attr(ctx, kind), indexing_maps: Some(maps_attr(ctx, &maps)), result_tensors: g.results.clone(), ..Default::default() };
        let new = place(cx, ssa, "elementwise", e.state(ssa.ctx()), g.op);
        move_body(ssa, g.region, new);
        if let Some(i) = extra {
            // 外部标量成了第 i 个输入：函数体补对应的块参数并改用它
            let block = ssa.region(ssa.op(new).regions()[0]).blocks()[0];
            let ty = ssa.value(operands[i]).ty();
            let arg = ssa.block_mut(block).insert_arg(i, ty, None);
            ssa.op_mut(payload).set_operand(i, arg);
        }
        new
    } else {
        let Some((name, st)) = named_elementwise(kind, inputs, g.outputs.clone(), g.results.clone(), ssa.ctx()) else { return false };
        let new = place(cx, ssa, name, st, g.op);
        move_body(ssa, g.region, new);
        new
    };
    if swapped {
        // 输入对调了：块参数随之对调，运算的操作数改回 (arg0, arg1)
        ssa.op_mut(payload).set_operand(0, g.args[0]);
        ssa.op_mut(payload).set_operand(1, g.args[1]);
    }
    replace(ssa, g.op, made);
    true
}

/// 只有一个操作数、没有副作用的 op（转换之类）往上跳过
fn skip_unary(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, mut v: ValueId) -> ValueId {
    while let Some(d) = ssa.value(v).defining_op() {
        if ssa.op(d).operands().len() != 1 || !cx.ctx().has_trait(ssa.op(d).data(), Traits::NO_MEMORY_EFFECT) {
            break;
        }
        v = ssa.op(d).operands()[0];
    }
    v
}

/// 函数体是乘加：`yield add(arg2, mul(arg0, arg1))`（模去一元转换；同上游 `isContractionBody`）
fn contraction_body(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, g: &G) -> bool {
    let ctx = cx.ctx();
    if g.args.len() != 3 {
        return false;
    }
    let Some(&y) = g.body.last() else { return false };
    let [yielded] = ssa.op(y).operands() else { return false };
    let Some(red) = ssa.value(skip_unary(cx, ssa, *yielded)).defining_op() else { return false };
    if ssa.op(red).results().len() != 1 || ssa.op(red).operands().len() != 2 {
        return false;
    }
    let (l, r) = (skip_unary(cx, ssa, ssa.op(red).operands()[0]), skip_unary(cx, ssa, ssa.op(red).operands()[1]));
    if l != g.args[2] && r != g.args[2] {
        return false;
    }
    let contributed = skip_unary(cx, ssa, if matches!(ssa.value(l).def(), Def::Arg(..)) { r } else { l });
    let Some(mul) = ssa.value(contributed).defining_op() else { return false };
    if ssa.op(mul).results().len() != 1 || ssa.op(mul).operands().len() != 2 {
        return false;
    }
    let pair = matches!(
        (ssa.op(mul).name(), ssa.op(red).name()),
        ("arith.mulf", "arith.addf") | ("arith.muli", "arith.addi") | ("complex.mul", "complex.add")
    ) || (ssa.op(mul).is::<mlirformat::dialects::arith::AndI>() && ssa.op(red).is::<mlirformat::dialects::arith::OrI>() && matches!(ctx.ty_data(ssa.value(ssa.op(mul).results()[0]).ty()), TypeData::Integer { width: 1, .. }));
    if !pair {
        return false;
    }
    let (a, b) = (skip_unary(cx, ssa, ssa.op(mul).operands()[0]), skip_unary(cx, ssa, ssa.op(mul).operands()[1]));
    (a == g.args[0] && b == g.args[1]) || (a == g.args[1] && b == g.args[0])
}

/// 函数体里转换的有无符号（上游 `getCastTypeForMatmulLikeOp`）：`Some(true)` 无符号；转换的结果流不到乘法、
/// 或有无符号不一致时为 `None`
fn cast_kind(ssa: &StaticSingleAssignment<'_>, g: &G) -> Option<bool> {
    let mut kinds = Vec::new();
    for &o in &g.body {
        let name = ssa.op(o).name();
        let is_cast = matches!(
            name,
            "arith.extf" | "arith.extsi" | "arith.extui" | "arith.truncf" | "arith.trunci" | "arith.sitofp" | "arith.uitofp" | "arith.fptosi" | "arith.fptoui" | "arith.index_cast" | "arith.index_castui" | "arith.bitcast"
        );
        if !is_cast {
            continue;
        }
        // 前向切片里要有乘法
        let mut stack = vec![o];
        let mut seen = Vec::new();
        let mut reaches_mul = false;
        while let Some(x) = stack.pop() {
            for &r in ssa.op(x).results() {
                for u in ssa.value(r).uses() {
                    if seen.contains(&u.op) {
                        continue;
                    }
                    seen.push(u.op);
                    if matches!(ssa.op(u.op).name(), "arith.muli" | "arith.mulf" | "complex.mul") {
                        reaches_mul = true;
                    }
                    stack.push(u.op);
                }
            }
        }
        if !reaches_mul {
            return None;
        }
        match name {
            "arith.extui" | "arith.uitofp" | "arith.fptoui" => kinds.push(true),
            "arith.extsi" | "arith.sitofp" | "arith.fptosi" => kinds.push(false),
            _ => {}
        }
    }
    match kinds.first() {
        Some(&k) if kinds.iter().all(|&x| x == k) => Some(k),
        Some(_) => None,
        None => Some(false),
    }
}

/// map 里只出现一次、迭代类型为 `parallel` / 非 `parallel` 的维（上游 `findPermutationsIndexingOperand`）
fn dims_of(m: &AffineMap, parallel: &[bool], want: bool) -> Vec<u32> {
    let mut out: Vec<u32> = m
        .results
        .iter()
        .filter_map(|r| match r {
            AffineExpr::Dim(d) if parallel[*d as usize] == want && m.results.iter().filter(|x| x.is_function_of_dim(*d)).count() == 1 => Some(*d),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// 第 `row` 与 `row + 1` 个结果是不是 `(want_row, want_col)`：`Some(false)` 原样，`Some(true)` 转置
fn match_operand(m: &AffineMap, row: usize, want_row: u32, want_col: u32) -> Option<bool> {
    match (m.results.get(row)?, m.results.get(row + 1)?) {
        (AffineExpr::Dim(r), AffineExpr::Dim(c)) if (*r, *c) == (want_row, want_col) => Some(false),
        (AffineExpr::Dim(r), AffineExpr::Dim(c)) if (*r, *c) == (want_col, want_row) => Some(true),
        _ => None,
    }
}

/// 乘加的缩并：matmul / batch_matmul（类别形态为 `linalg.contract`）
fn contraction(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, g: &G, category: bool) -> bool {
    let ctx = cx.ctx();
    if g.inputs.len() != 2 || g.outputs.len() != 1 || g.parallel || !g.maps.iter().all(AffineMap::is_projected_permutation) || !contraction_body(cx, ssa, g) {
        return false;
    }
    let Some(unsigned) = cast_kind(ssa, g) else { return false };
    let cast = unsigned.then(cast_unsigned);
    let dims = g.maps[2].dims;
    let parallel: Vec<bool> = (0..dims).map(|d| g.maps[2].uses_dim(d)).collect();
    let (a, b, c) = (dims_of(&g.maps[0], &parallel, true), dims_of(&g.maps[1], &parallel, true), dims_of(&g.maps[2], &parallel, true));
    // 同上游 `inferContractionDims`：各组维按序号排
    let sorted = |mut v: Vec<u32>| {
        v.sort_unstable();
        v
    };
    let m = sorted(a.iter().filter(|d| c.contains(d) && !b.contains(d)).copied().collect());
    let n = sorted(b.iter().filter(|d| c.contains(d) && !a.contains(d)).copied().collect());
    let batch = sorted(a.iter().filter(|d| b.contains(d) && c.contains(d)).copied().collect());
    let ra = dims_of(&g.maps[0], &parallel, false);
    let k = sorted(dims_of(&g.maps[1], &parallel, false).into_iter().filter(|d| ra.contains(d)).collect());
    let (st, name) = if category {
        let c = linalg::Contract { inputs: g.inputs.clone(), outputs: g.outputs.clone(), indexing_maps: Some(maps_attr(ctx, &g.maps)), cast, result_tensors: g.results.clone(), ..Default::default() };
        (c.state(ssa.ctx()), "contract")
    } else if m.len() == 2 && n.len() == 2 && k.len() == 2 {
        // mmt4d：外层 (m0, k0) 与内层 (m1, k1) 两组都能对上（可转置）；保留原 maps，作为附加属性
        if g.maps.iter().any(|x| x.results.len() != 4 || x.dims != 6) {
            return false;
        }
        let ok = [(0, m[0], k[0], n[0]), (2, m[1], k[1], n[1])]
            .iter()
            .all(|&(at, m, k, n)| match_operand(&g.maps[0], at, m, k).is_some() && match_operand(&g.maps[1], at, k, n).is_some() && match_operand(&g.maps[2], at, m, n).is_some());
        if !ok {
            return false;
        }
        let mut attrs = Vec::new();
        if let Some(c) = cast {
            attrs.push((ctx.sym("cast"), c));
        }
        attrs.push((ctx.sym("indexing_maps"), maps_attr(ctx, &g.maps)));
        (linalg::Mmt4D { inputs: g.inputs.clone(), outputs: g.outputs.clone(), attrs, result_tensors: g.results.clone(), ..Default::default() }.state(ssa.ctx()), "mmt4d")
    } else {
        if m.len() != 1 || n.len() != 1 || k.len() != 1 {
            return false;
        }
        let nb = batch.len();
        if g.maps.iter().any(|x| x.results.len() != nb + 2) || g.maps[0].dims as usize != nb + 3 {
            return false;
        }
        if g.maps.iter().any(|x| (0..nb).any(|i| x.results[i] != AffineExpr::Dim(i as u32))) {
            return false;
        }
        let (Some(ta), Some(tb), Some(tc)) = (match_operand(&g.maps[0], nb, m[0], k[0]), match_operand(&g.maps[1], nb, k[0], n[0]), match_operand(&g.maps[2], nb, m[0], n[0])) else {
            return false;
        };
        let loops = nb as u32 + 3;
        let (mi, ni, ki) = (nb as u32, nb as u32 + 1, nb as u32 + 2);
        let make = |t: bool, row: u32, col: u32| {
            let mut results: Vec<AffineExpr> = (0..nb as u32).map(AffineExpr::Dim).collect();
            let (x, y) = if t { (col, row) } else { (row, col) };
            results.push(AffineExpr::Dim(x));
            results.push(AffineExpr::Dim(y));
            AffineMap { dims: loops, syms: 0, results }
        };
        let maps = Some(maps_attr(ctx, &[make(ta, mi, ki), make(tb, ki, ni), make(tc, mi, ni)]));
        if nb > 0 {
            (linalg::BatchMatmul { inputs: g.inputs.clone(), outputs: g.outputs.clone(), indexing_maps: maps, cast, result_tensors: g.results.clone(), ..Default::default() }.state(ssa.ctx()), "batch_matmul")
        } else {
            (linalg::Matmul { inputs: g.inputs.clone(), outputs: g.outputs.clone(), indexing_maps: maps, cast, result_tensors: g.results.clone(), ..Default::default() }.state(ssa.ctx()), "matmul")
        }
    };
    let new = place(cx, ssa, name, st, g.op);
    move_body(ssa, g.region, new);
    replace(ssa, g.op, new);
    true
}

/// 一进一出、全并行（copy / broadcast / transpose 共同的前提）
fn unary_parallel(g: &G) -> bool {
    g.parallel && g.inputs.len() == 1 && g.outputs.len() == 1 && g.maps.len() == 2
}

fn copy(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, g: &G) -> bool {
    if !unary_parallel(g) || !g.maps.iter().all(AffineMap::is_identity) || g.body.len() != 1 || ssa.op(g.body[0]).operands() != [g.args[0]] {
        return false;
    }
    let c = linalg::Copy { inputs: g.inputs.clone(), outputs: g.outputs.clone(), result_tensors: g.results.clone(), ..Default::default() };
    let new = place(cx, ssa, "copy", c.state(ssa.ctx()), g.op);
    move_body(ssa, g.region, new);
    replace(ssa, g.op, new);
    true
}

fn fill(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, g: &G) -> bool {
    let ctx = cx.ctx();
    if !g.parallel || g.outputs.len() != 1 || g.body.len() != 1 {
        return false;
    }
    let value = match (g.inputs.len(), ssa.op(g.body[0]).operands()) {
        // 交出 op 外面的常量
        (0, &[v]) if !g.uses(ssa, 0) && ssa.value(v).defining_op().is_some_and(|d| matches!(ssa.op(d).name(), "arith.constant" | "complex.constant") && ssa.op(d).parent_op() != Some(g.op)) => v,
        // 交出标量输入
        (1, &[v]) if v == g.args[0] && !g.uses(ssa, 1) && Shaped::dims_of(ssa.value(g.inputs[0]).ty(), ctx).is_none() => g.inputs[0],
        _ => return false,
    };
    let f = linalg::Fill { inputs: vec![value], outputs: g.outputs.clone(), result_tensors: g.results.clone(), ..Default::default() };
    let new = place(cx, ssa, "fill", f.state(ssa.ctx()), g.op);
    yield_first(cx, ssa, new);
    replace(ssa, g.op, new);
    true
}

fn broadcast(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, g: &G) -> bool {
    let ctx = cx.ctx();
    if !unary_parallel(g) || !g.single_yield(ssa) || Shaped::dims_of(ssa.value(g.inputs[0]).ty(), ctx).is_none() || Shaped::dims_of(ssa.value(g.outputs[0]).ty(), ctx).is_none() {
        return false;
    }
    let (src, dst) = (&g.maps[0], &g.maps[1]);
    if !dst.is_identity() || src.results.len() >= dst.results.len() {
        return false;
    }
    let mut kept = Vec::new();
    for r in &src.results {
        match r {
            AffineExpr::Dim(d) if kept.last().is_none_or(|l| d > l) => kept.push(*d),
            _ => return false,
        }
    }
    let dims: Vec<i64> = (0..src.dims).filter(|d| !kept.contains(d)).map(i64::from).collect();
    let b = linalg::Broadcast { input: g.inputs[0], init: g.outputs[0], dimensions: ctx.attr(AttrData::DenseArray { elem: Ty::I64, values: dims.into() }), result: g.results.clone(), ..Default::default() };
    let new = place(cx, ssa, "broadcast", b.state(ssa.ctx()), g.op);
    move_body(ssa, g.region, new);
    replace(ssa, g.op, new);
    true
}

fn transpose(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, g: &G) -> bool {
    let ctx = cx.ctx();
    if !unary_parallel(g) || !g.single_yield(ssa) {
        return false;
    }
    let (src, dst) = (&g.maps[0], &g.maps[1]);
    if !dst.is_identity() || src.results.len() != src.dims as usize || !src.is_projected_permutation() {
        return false;
    }
    let mut perm = vec![0i64; src.dims as usize];
    for (i, r) in src.results.iter().enumerate() {
        if let AffineExpr::Dim(d) = r {
            perm[*d as usize] = i as i64;
        }
    }
    let values: Vec<i64> = perm;
    let t = linalg::Transpose { input: g.inputs[0], init: g.outputs[0], permutation: ctx.attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() }), result: g.results.clone(), ..Default::default() };
    let new = place(cx, ssa, "transpose", t.state(ssa.ctx()), g.op);
    move_body(ssa, g.region, new);
    replace(ssa, g.op, new);
    true
}
