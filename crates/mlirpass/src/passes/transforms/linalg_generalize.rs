//! `LinalgGeneralize`：linalg 命名 op（matmul、conv、pooling、fill、逐元素 ..）改写成 `linalg.generic`
//! （对应 MLIR 的 `-linalg-generalize-named-ops`，`generalizeNamedOp`）。
//!
//! - indexing maps：op 写了（或定义里缺省）的；conv / pooling 取校验缓存的 maps（符号代入 strides / dilations）；
//!   逐元素 op 定义里没有 maps，各操作数按秩取恒等（标量、0 维取空）。
//! - iterator types：输出的 map 用到的维 `parallel`，其余 `reduction`（同 OpDSL 给出的）。
//! - 之后同上游的贪心驱动：折叠、删死代码、常量去重并提到入口块、区域化简（没有规则的 [`Canonicalize`]）。
//! - 函数体原样挪进 `linalg.generic`；可丢弃的属性照搬（连同 `linalg.memoized_indexing_maps`，同上游）。
//!
//! 哪些 op 是命名 op 由 [`GeneralizeTable`] 按 op 结构体登记（`#[mlir::linalg_named]` 给出 [`NamedStructured`]）。

use alloc::boxed::Box;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, Op, OpId, RegionId, Sym, Ty, ValueId, Context, AttrTrait};
use mlirformat::{AffineMap, Shaped};
use mlirformat::dialects::linalg::{self, NamedStructured};
use mlircontext::{At, StaticSingleAssignment};

use super::Canonicalize;
use mlirformat::{Entry, Table, Typed};
use crate::{Pass, PassCx, PassError, RuleTable};

/// 命名 op 的部件（取出时拷贝成自有的）
pub struct Parts {
    pub(super) inputs: Vec<ValueId>,
    pub(super) outputs: Vec<ValueId>,
    pub(super) maps: Option<Vec<AffineMap>>,
    pub(super) region: RegionId,
    pub(super) result_tensors: Vec<Ty>,
}

/// 表里的一项：知道具体类型 `T`，取出结构体后读部件
pub trait Handler: Send + Sync {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Parts>;
}

impl<T: Op + NamedStructured> Handler for Typed<T> {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Parts> {
        let t = ssa.op(op).get::<T>()?;
        let p = t.parts(ssa);
        Some(Parts { inputs: p.inputs.to_vec(), outputs: p.outputs.to_vec(), maps: p.maps, region: p.region, result_tensors: p.result_tensors.to_vec() })
    }
}

/// 能改写成 `linalg.generic` 的命名 op：完整 op 名 → 实现
#[derive(Default)]
pub struct GeneralizeTable {
    table: Table<dyn Handler>,
}

impl<T: Op + NamedStructured + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

impl core::ops::Deref for GeneralizeTable {
    type Target = Table<dyn Handler>;

    fn deref(&self) -> &Table<dyn Handler> {
        &self.table
    }
}

impl core::ops::DerefMut for GeneralizeTable {
    fn deref_mut(&mut self) -> &mut Table<dyn Handler> {
        &mut self.table
    }
}

impl GeneralizeTable {

    /// `op` 是登记过的命名 op 时取出它的部件
    pub(super) fn parts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Parts> {
        self.handler(ssa, op)?.parts(ssa, op)
    }

    /// 命名 op `op` 的（输入, 输出, 各操作数的 indexing map），推结果形状用（`passes/reify.rs`）
    pub(crate) fn operand_maps(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Vec<ValueId>, Vec<ValueId>, Vec<AffineMap>)> {
        let p = self.parts(ssa, op)?;
        let maps = maps_of(ssa, &p);
        Some((p.inputs, p.outputs, maps))
    }

    /// 登记了上游 linalg 全部命名 op 的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        upstream_named(&mut t);
        t
    }
}

/// linalg 命名 op → `linalg.generic`
pub struct LinalgGeneralize {
    table: GeneralizeTable,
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
        Self::with_table(GeneralizeTable::upstream())
    }

    /// 用给定的表（外置方言登记自己的命名 op）
    pub fn with_table(table: GeneralizeTable) -> Self {
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = RuleTable::new();
        Self { table, driver }
    }
}

impl Pass for LinalgGeneralize {
    fn name(&self) -> &str {
        "linalg-generalize-named-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| o != root && self.table.handler(ssa, o).is_some()).collect();
        for op in work {
            let Some(parts) = self.table.parts(ssa, op) else { continue };
            generalize(cx, ssa, op, parts);
        }
        self.driver.run(cx, ssa, root, exec)
    }
}

/// `#linalg.iterator_type<kind>`
pub(super) fn iterator(ctx: &Context, kind: &str) -> Attr {
    crate::consts::raw_attr(ctx, "linalg.iterator_type", &alloc::format!("<{kind}>"))
}

/// 把命名 op `op`（部件 `p`）换成 `linalg.generic`
/// 各操作数的 indexing map：定义里没有 maps 的逐元素 op 按秩取恒等（标量、0 维取空）
pub(super) fn maps_of(ssa: &StaticSingleAssignment<'_>, p: &Parts) -> Vec<AffineMap> {
    let ctx = ssa.ctx();
    p.maps.clone().unwrap_or_else(|| {
        let n = p.outputs.first().map_or(0, |&o| Shaped::of(ssa.value(o).ty(), ctx).and_then(|s| s.shape).map_or(0, |d| d.len() as u32));
        p.inputs.iter().chain(&p.outputs).map(|&v| if Shaped::of(ssa.value(v).ty(), ctx).and_then(|s| s.shape).map_or(0, |d| d.len() as u32) == 0 { AffineMap { dims: n, syms: 0, results: Vec::new() } } else { AffineMap::identity(n) }).collect()
    })
}

pub(super) fn generalize(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, p: Parts) {
    let ctx = cx.ctx();
    let maps = maps_of(ssa, &p);
    let dims = maps.first().map_or(0, |m| m.dims);
    let outs = &maps[p.inputs.len().min(maps.len())..];
    let iterators = (0..dims).map(|d| iterator(ctx, if outs.iter().any(|m| m.uses_dim(d)) { "parallel" } else { "reduction" })).collect();
    let g = linalg::Generic {
        inputs: p.inputs,
        outputs: p.outputs,
        indexing_maps: ctx.attr(AttrData::Array(maps.iter().map(|m| m.attr(ctx)).collect())),
        iterator_types: ctx.attr(AttrData::Array(iterators)),
        result_tensors: p.result_tensors,
        ..Default::default()
    };
    let name = alloc::format!("{}.{}", <linalg::Generic as Op>::DIALECT, <linalg::Generic as Op>::NAME);
    let mut st = g.state(ssa.ctx());
    // 同 MLIR：属性字典按名字有序
    st.attrs = ssa.op(op).attrs().to_vec();
    st.sort_attrs(ssa.ctx());
    st.loc = ssa.op(op).data().loc();
    let new = cx.dialects().create_state(ssa, name, st, At::Before(op));
    let body = ssa.op(new).regions()[0];
    ssa.region_mut(p.region).splice(body, 0);
    // 函数体少了输出的入口参数（`linalg.map`）：按输出的元素类型补在后面
    if let Some(&entry) = ssa.region(body).blocks().first() {
        let operands: Vec<ValueId> = ssa.op(new).operands().to_vec();
        for &v in &operands[ssa.block(entry).args().len().min(operands.len())..] {
            let ty = ctx.elem(ssa.value(v).ty()).clone();
            let h_ty = ty;
            ssa.block_mut(entry).add_arg(h_ty, None);
        }
    }
    let (old, made) = (ssa.op(op).results().to_vec(), ssa.op(new).results().to_vec());
    for (o, n) in old.into_iter().zip(made) {
        ssa.value_mut(o).replace_all_uses(n);
    }
    ssa.op_mut(op).erase();
}

/// 逐个接收命名 op 类型的访问者：上游全部命名 op 的类型列表只写一处（[`upstream_named`]），
/// 生成表与按 op 登记的改写规则（`behaviors/rewrite/linalg.rs`）共用
pub(crate) trait NamedOps {
    fn named<T: Op + NamedStructured + 'static>(&mut self);
}

impl NamedOps for GeneralizeTable {
    fn named<T: Op + NamedStructured + 'static>(&mut self) {
        self.table.add::<T>();
    }
}

/// 上游 linalg 的全部命名 op，依次交给 `v`
pub(crate) fn upstream_named(v: &mut impl NamedOps) {
    v.named::<linalg::Abs>();
    v.named::<linalg::Add>();
    v.named::<linalg::BatchMatmul>();
    v.named::<linalg::BatchMatvec>();
    v.named::<linalg::BatchMmt4D>();
    v.named::<linalg::BatchReduceMatmul>();
    v.named::<linalg::BatchVecmat>();
    v.named::<linalg::Ceil>();
    v.named::<linalg::Contract>();
    v.named::<linalg::Conv1d>();
    v.named::<linalg::Conv1dNcwFcw>();
    v.named::<linalg::Conv1dNwcWcf>();
    v.named::<linalg::Conv2d>();
    v.named::<linalg::Conv2dNchwFchw>();
    v.named::<linalg::Conv2dNchwFchwQ>();
    v.named::<linalg::Conv2dNgchwFgchw>();
    v.named::<linalg::Conv2dNgchwGfchw>();
    v.named::<linalg::Conv2dNgchwGfchwQ>();
    v.named::<linalg::Conv2dNhwcFhwc>();
    v.named::<linalg::Conv2dNhwcFhwcQ>();
    v.named::<linalg::Conv2dNhwcHwcf>();
    v.named::<linalg::Conv2dNhwcHwcfQ>();
    v.named::<linalg::Conv2dNhwgcGfhwc>();
    v.named::<linalg::Conv2dNhwgcGfhwcQ>();
    v.named::<linalg::Conv3d>();
    v.named::<linalg::Conv3dNcdhwFcdhw>();
    v.named::<linalg::Conv3dNdhwcDhwcf>();
    v.named::<linalg::Conv3dNdhwcDhwcfQ>();
    v.named::<linalg::Copy>();
    v.named::<linalg::DepthwiseConv1dNcwCw>();
    v.named::<linalg::DepthwiseConv1dNwcWc>();
    v.named::<linalg::DepthwiseConv1dNwcWcm>();
    v.named::<linalg::DepthwiseConv2dNchwChw>();
    v.named::<linalg::DepthwiseConv2dNhwcHwc>();
    v.named::<linalg::DepthwiseConv2dNhwcHwcQ>();
    v.named::<linalg::DepthwiseConv2dNhwcHwcm>();
    v.named::<linalg::DepthwiseConv2dNhwcHwcmQ>();
    v.named::<linalg::DepthwiseConv3dNcdhwCdhw>();
    v.named::<linalg::DepthwiseConv3dNdhwcDhwc>();
    v.named::<linalg::DepthwiseConv3dNdhwcDhwcm>();
    v.named::<linalg::Broadcast>();
    v.named::<linalg::Div>();
    v.named::<linalg::Elementwise>();
    v.named::<linalg::DivUnsigned>();
    v.named::<linalg::Dot>();
    v.named::<linalg::Erf>();
    v.named::<linalg::Exp>();
    v.named::<linalg::Fill>();
    v.named::<linalg::FillRng2d>();
    v.named::<linalg::Floor>();
    v.named::<linalg::Log>();
    v.named::<linalg::Map>();
    v.named::<linalg::Matmul>();
    v.named::<linalg::Matvec>();
    v.named::<linalg::Max>();
    v.named::<linalg::Min>();
    v.named::<linalg::Mmt4D>();
    v.named::<linalg::Mul>();
    v.named::<linalg::Negf>();
    v.named::<linalg::PoolingNchwMax>();
    v.named::<linalg::PoolingNchwSum>();
    v.named::<linalg::PoolingNcwMax>();
    v.named::<linalg::PoolingNcwSum>();
    v.named::<linalg::PoolingNdhwcMax>();
    v.named::<linalg::PoolingNdhwcMin>();
    v.named::<linalg::PoolingNdhwcSum>();
    v.named::<linalg::PoolingNhwcMax>();
    v.named::<linalg::PoolingNhwcMaxUnsigned>();
    v.named::<linalg::PoolingNhwcMin>();
    v.named::<linalg::PoolingNhwcMinUnsigned>();
    v.named::<linalg::PoolingNhwcSum>();
    v.named::<linalg::PoolingNwcMax>();
    v.named::<linalg::PoolingNwcMaxUnsigned>();
    v.named::<linalg::PoolingNwcMin>();
    v.named::<linalg::PoolingNwcMinUnsigned>();
    v.named::<linalg::PoolingNwcSum>();
    v.named::<linalg::Powf>();
    v.named::<linalg::QuantizedBatchMatmul>();
    v.named::<linalg::QuantizedMatmul>();
    v.named::<linalg::Reciprocal>();
    v.named::<linalg::Round>();
    v.named::<linalg::Rsqrt>();
    v.named::<linalg::Select>();
    v.named::<linalg::Sqrt>();
    v.named::<linalg::Square>();
    v.named::<linalg::Sub>();
    v.named::<linalg::Tanh>();
    v.named::<linalg::Transpose>();
    v.named::<linalg::Vecmat>();
}
