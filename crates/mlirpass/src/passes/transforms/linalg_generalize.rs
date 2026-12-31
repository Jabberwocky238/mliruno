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
use mlircontext::At;

use super::Canonicalize;
use crate::{Pass, PassError, PassRewriter, RuleTable};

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

    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let (ssa, named) = (rw.ssa(), rw.behaviors().generalize());
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| o != root && named.contains(ssa, o)).collect();
        for op in work {
            generalize(rw, op);
        }
        self.driver.run(exec, rw, root)
    }
}

/// 把登记过的命名 op `op` 换成 `linalg.generic`；没登记的不动
pub(super) fn generalize(rw: &mut PassRewriter<'_, '_>, op: OpId) {
    let ctx = rw.ctx();
    let Some(p) = rw.behaviors().generalize().parts(rw.ssa(), op) else { return };
    let maps = p.maps_of(rw.ssa());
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
    let mut st = g.to_op(ctx);
    // 同 MLIR：属性字典按名字有序
    *st.attrs_mut() = rw.ssa().op(op).data().attrs().to_vec();
    st.sort_attrs(ctx);
    st.set_loc(rw.ssa().op(op).data().loc());
    let new = rw.create_state(st, At::Before(op));
    let body = rw.ssa().op(new).regions()[0];
    rw.splice_region(p.region, body, 0);
    // 函数体少了输出的入口参数（`linalg.map`）：按输出的元素类型补在后面
    if let Some(&entry) = rw.ssa().region(body).blocks().first() {
        let operands: Vec<ValueId> = rw.ssa().op(new).operands().to_vec();
        for &v in &operands[rw.ssa().block(entry).args().len().min(operands.len())..] {
            let ty = ctx.elem(rw.ssa().value(v).ty());
            rw.add_arg(entry, ty);
        }
    }
    let (old, made) = (rw.ssa().op(op).results().to_vec(), rw.ssa().op(new).results().to_vec());
    for (o, n) in old.into_iter().zip(made) {
        rw.replace_all_uses(o, n);
    }
    rw.erase(op);
}
