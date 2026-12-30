//! `LinalgGeneralize`：linalg 命名 op（matmul、conv、pooling、fill、逐元素 ..）改写成 `linalg.generic`
//! （对应 MLIR 的 `-linalg-generalize-named-ops`，`generalizeNamedOp`）。
//!
//! - indexing maps：op 写了（或定义里缺省）的；conv / pooling 取校验缓存的 maps（符号代入 strides / dilations）；
//!   逐元素 op 定义里没有 maps，各操作数按秩取恒等（标量、0 维取空）。
//! - iterator types：输出的 map 用到的维 `parallel`，其余 `reduction`（同 OpDSL 给出的）。
//! - 之后同上游的贪心驱动：折叠、删死代码、常量去重并提到入口块、区域化简（没有规则的 [`Canonicalize`]）。
//! - 函数体原样挪进 `linalg.generic`；可丢弃的属性照搬（连同 `linalg.memoized_indexing_maps`，同上游）。
//!
//! 哪些 op 是命名 op 查行为表（[`Behaviors::generalize`](crate::Behaviors::generalize)）。

use alloc::vec::Vec;

use functable::Executor;
use crate::consts::CtxBuild;
use mlircontext::{AttrData, Op, OpId, ValueId, AttrTrait};
use mlirformat::dialects::linalg;
use mlircontext::{At, StaticSingleAssignment};

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, RuleTable};

/// linalg 命名 op → `linalg.generic`
pub struct LinalgGeneralize {
    /// 上游这个 pass 走贪心改写驱动：改写之外折叠、删死代码、常量去重并提到入口、区域化简。这里先改写，再用
    /// 没有规则的规范化跑一遍同样的驱动
    driver: Canonicalize,
}

impl Default for LinalgGeneralize {
    fn default() -> Self {
        Self::new()
    }
}

impl LinalgGeneralize {
    pub fn new() -> Self {
        Self { driver: Canonicalize::with_rules(RuleTable::new()) }
    }
}

impl<E: Executor + Sync> Pass<E> for LinalgGeneralize {
    fn name(&self) -> &str {
        "linalg-generalize-named-ops"
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, root: OpId) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| o != root && cx.behaviors().generalize().contains(ssa, o)).collect();
        for op in work {
            generalize(cx, ssa, op);
        }
        self.driver.run((exec, cx), ssa, root)
    }
}

/// 把登记过的命名 op `op` 换成 `linalg.generic`；没登记的不动
pub(super) fn generalize(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
    let ctx = cx.ctx();
    let Some(p) = cx.behaviors().generalize().parts(ssa, op) else { return };
    let maps = p.maps_of(ssa);
    let dims = maps.first().map_or(0, |m| m.dims);
    let outs = &maps[p.inputs.len().min(maps.len())..];
    let iterators = (0..dims).map(|d| if outs.iter().any(|m| m.uses_dim(d)) { linalg::IteratorType::parallel } else { linalg::IteratorType::reduction }.attr(ctx)).collect();
    let g = linalg::Generic {
        inputs: p.inputs,
        outputs: p.outputs,
        indexing_maps: ctx.affine_maps(&maps),
        iterator_types: ctx.attr(AttrData::Array(iterators)),
        result_tensors: p.result_tensors,
        ..Default::default()
    };
    let mut st = g.to_op(ssa.ctx());
    // 同 MLIR：属性字典按名字有序
    *st.attrs_mut() = ssa.op(op).data().attrs().to_vec();
    st.sort_attrs(ssa.ctx());
    st.set_loc(ssa.op(op).data().loc());
    let new = cx.dialects().create_state(ssa, st, At::Before(op));
    let body = ssa.op(new).regions()[0];
    ssa.region_mut(p.region).splice(body, 0);
    // 函数体少了输出的入口参数（`linalg.map`）：按输出的元素类型补在后面
    if let Some(&entry) = ssa.region(body).blocks().first() {
        let operands: Vec<ValueId> = ssa.op(new).operands().to_vec();
        for &v in &operands[ssa.block(entry).args().len().min(operands.len())..] {
            let ty = ctx.elem(ssa.value(v).ty());
            ssa.block_mut(entry).add_arg(ty, None);
        }
    }
    let (old, made) = (ssa.op(op).results().to_vec(), ssa.op(new).results().to_vec());
    for (o, n) in old.into_iter().zip(made) {
        ssa.value_mut(o).replace_all_uses(n);
    }
    ssa.op_mut(op).erase();
}
