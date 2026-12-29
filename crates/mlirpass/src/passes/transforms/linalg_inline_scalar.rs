//! `LinalgInlineScalarOperands`：`linalg.generic` 中 indexing map 为常量的输入（标量、取固定元素的张量）
//! 不再作为操作数，改在函数体开头直接取用（对应 MLIR 的 `-linalg-inline-scalar-operands`）。
//!
//! - 只处理纯张量语义的 generic（输出都是张量）。
//! - 张量输入在函数体里 `tensor.extract`，下标是 map 的常量结果（`arith.constant .. : index`）；标量输入直接替换块参数。
//! - 之后同上游的贪心驱动：常量去重并提到入口块等（没有规则的 [`Canonicalize`]）。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Op as _, Operation, OpId, Ty, TypeData, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{arith, linalg, tensor};
use mlircontext::{At, StaticSingleAssignment};

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, RuleTable};

pub struct LinalgInlineScalarOperands {
    driver: Canonicalize,
}

impl Default for LinalgInlineScalarOperands {
    fn default() -> Self {
        Self::new()
    }
}

impl LinalgInlineScalarOperands {
    pub fn new() -> Self {
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = RuleTable::new();
        Self { driver }
    }
}

impl Pass for LinalgInlineScalarOperands {
    fn name(&self) -> &str {
        "linalg-inline-scalar-operands"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| o != root && ssa.op(o).is::<linalg::Generic>()).collect();
        for op in work {
            inline_scalars(cx, ssa, op);
        }
        self.driver.run(cx, ssa, root, exec)
    }
}

/// map 的结果都是常量时，各结果的值
fn constant_results(m: &AffineMap) -> Option<Vec<i64>> {
    m.results.iter().map(|r| if let AffineExpr::Const(c) = r { Some(*c) } else { None }).collect()
}

/// 在 `at` 建 op `name`，返回它
fn put<'a>(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, name: &str, mut st: Operation, loc_of: OpId, at: At) -> OpId {
    st.loc = ssa.op(loc_of).data().loc();
    cx.dialects().create_state(ssa, String::from(name), st, at)
}

fn inline_scalars(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
    let ctx = cx.ctx();
    let Some(g) = ssa.op(op).get::<linalg::Generic>() else { return };
    if g.inputs.iter().chain(&g.outputs).any(|&v| Shaped::memref(ssa.value(v).ty(), ctx).is_some()) {
        return;
    }
    let Some(maps) = linalg::NamedParts::maps_of(ctx, &g.indexing_maps) else { return };
    let n = g.inputs.len();
    // （输入序号, 常量下标）
    let scalars: Vec<(usize, Vec<i64>)> = (0..n).filter_map(|i| constant_results(&maps[i]).map(|c| (i, c))).collect();
    if scalars.is_empty() {
        return;
    }
    let &[block] = ssa.region(g.region).blocks() else { return };
    let inputs: Vec<_> = (0..n).filter(|i| !scalars.iter().any(|(s, _)| s == i)).map(|i| g.inputs[i]).collect();
    let new_maps: Vec<Attr> = maps.iter().enumerate().filter(|(i, _)| !scalars.iter().any(|(s, _)| s == i)).map(|(_, m)| m.attr(ctx)).collect();
    let new = linalg::Generic { inputs, outputs: g.outputs.clone(), indexing_maps: ctx.attr(AttrData::Array(new_maps.into())), iterator_types: g.iterator_types.clone(), result_tensors: g.result_tensors.clone(), ..Default::default() };
    let new = put(cx, ssa, "linalg.generic", new.state(ssa.ctx()), op, At::Before(op));
    let r = ssa.op(new).regions()[0];
    ssa.region_mut(g.region).splice(r, 0);
    // 新建的 op 都放在函数体原来的第一个 op 前（同上游：插入点设在块首）
    let first = ssa.block(block).ops().next();
    let at = first.map_or(At::End(block), At::Before);
    // 从后往前删块参数，序号不乱
    for (i, idx) in scalars.iter().rev() {
        let value = g.inputs[*i];
        let arg = ssa.block(block).args()[*i];
        let scalar = if Shaped::tensor(ssa.value(value).ty(), ctx).is_some() {
            let mut indices = Vec::new();
            for &c in idx {
                let value = ctx.attr(AttrData::int(c as i128, Some(Ty::INDEX)));
                let k = put(cx, ssa, "arith.constant", arith::Constant { value, result: Ty::INDEX, ..Default::default() }.state(ssa.ctx()), op, at);
                indices.push(ssa.op(k).results()[0]);
            }
            let elem = ctx.elem(ssa.value(value).ty());
            let e = put(cx, ssa, "tensor.extract", tensor::ExtractOp { tensor: value, indices, result: elem, ..Default::default() }.state(ssa.ctx()), op, at);
            ssa.op(e).results()[0]
        } else {
            value
        };
        ssa.value_mut(arg).replace_all_uses(scalar);
        ssa.block_mut(block).erase_arg(*i);
    }
    let (from, to) = (ssa.op(op).results().to_vec(), ssa.op(new).results().to_vec());
    for (o, n) in from.into_iter().zip(to) {
        ssa.value_mut(o).replace_all_uses(n);
    }
    ssa.op_mut(op).erase();
}
