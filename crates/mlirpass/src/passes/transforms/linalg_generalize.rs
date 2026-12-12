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

use mlircontext::{AffineMap, Attribute, Extended, Op, OpId, RegionId, Str, Type, ValueId};
use mlirformat::dialects::linalg::{self, NamedStructured};
use mlirformat::{At, Exec, SsaCfg};

use super::Canonicalize;
use mlirformat::{Entry, Table, Typed};
use crate::{Pass, PassCx, PassError, RuleTable};

/// 命名 op 的部件（取出时拷贝成自有的）
pub struct Parts {
    pub(super) inputs: Vec<ValueId>,
    pub(super) outputs: Vec<ValueId>,
    pub(super) maps: Option<Vec<AffineMap>>,
    pub(super) region: RegionId,
    pub(super) result_tensors: Vec<Type<'static>>,
}

/// 表里的一项：知道具体类型 `T`，取出结构体后读部件
pub trait Handler: Send + Sync {
    fn parts(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Parts>;
}

impl<T: for<'a> Op<'a> + NamedStructured> Handler for Typed<T> {
    fn parts(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Parts> {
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

impl<T: for<'a> Op<'a> + NamedStructured + 'static> Entry<T> for dyn Handler {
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
    pub(super) fn parts(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Parts> {
        self.handler(ssa, op)?.parts(ssa, op)
    }

    /// 命名 op `op` 的（输入, 输出, 各操作数的 indexing map），推结果形状用（`passes/reify.rs`）
    pub(crate) fn operand_maps(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<(Vec<ValueId>, Vec<ValueId>, Vec<AffineMap>)> {
        let p = self.parts(ssa, op)?;
        let maps = maps_of(ssa, &p);
        Some((p.inputs, p.outputs, maps))
    }

    /// 登记了上游 linalg 全部命名 op 的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        t.add::<linalg::Abs>();
        t.add::<linalg::Add>();
        t.add::<linalg::BatchMatmul>();
        t.add::<linalg::BatchMatvec>();
        t.add::<linalg::BatchMmt4D>();
        t.add::<linalg::BatchReduceMatmul>();
        t.add::<linalg::BatchVecmat>();
        t.add::<linalg::Ceil>();
        t.add::<linalg::Contract>();
        t.add::<linalg::Conv1d>();
        t.add::<linalg::Conv1dNcwFcw>();
        t.add::<linalg::Conv1dNwcWcf>();
        t.add::<linalg::Conv2d>();
        t.add::<linalg::Conv2dNchwFchw>();
        t.add::<linalg::Conv2dNchwFchwQ>();
        t.add::<linalg::Conv2dNgchwFgchw>();
        t.add::<linalg::Conv2dNgchwGfchw>();
        t.add::<linalg::Conv2dNgchwGfchwQ>();
        t.add::<linalg::Conv2dNhwcFhwc>();
        t.add::<linalg::Conv2dNhwcFhwcQ>();
        t.add::<linalg::Conv2dNhwcHwcf>();
        t.add::<linalg::Conv2dNhwcHwcfQ>();
        t.add::<linalg::Conv2dNhwgcGfhwc>();
        t.add::<linalg::Conv2dNhwgcGfhwcQ>();
        t.add::<linalg::Conv3d>();
        t.add::<linalg::Conv3dNcdhwFcdhw>();
        t.add::<linalg::Conv3dNdhwcDhwcf>();
        t.add::<linalg::Conv3dNdhwcDhwcfQ>();
        t.add::<linalg::Copy>();
        t.add::<linalg::DepthwiseConv1dNcwCw>();
        t.add::<linalg::DepthwiseConv1dNwcWc>();
        t.add::<linalg::DepthwiseConv1dNwcWcm>();
        t.add::<linalg::DepthwiseConv2dNchwChw>();
        t.add::<linalg::DepthwiseConv2dNhwcHwc>();
        t.add::<linalg::DepthwiseConv2dNhwcHwcQ>();
        t.add::<linalg::DepthwiseConv2dNhwcHwcm>();
        t.add::<linalg::DepthwiseConv2dNhwcHwcmQ>();
        t.add::<linalg::DepthwiseConv3dNcdhwCdhw>();
        t.add::<linalg::DepthwiseConv3dNdhwcDhwc>();
        t.add::<linalg::DepthwiseConv3dNdhwcDhwcm>();
        t.add::<linalg::Broadcast>();
        t.add::<linalg::Div>();
        t.add::<linalg::Elementwise>();
        t.add::<linalg::DivUnsigned>();
        t.add::<linalg::Dot>();
        t.add::<linalg::Erf>();
        t.add::<linalg::Exp>();
        t.add::<linalg::Fill>();
        t.add::<linalg::Floor>();
        t.add::<linalg::Log>();
        t.add::<linalg::Map>();
        t.add::<linalg::Matmul>();
        t.add::<linalg::Matvec>();
        t.add::<linalg::Max>();
        t.add::<linalg::Min>();
        t.add::<linalg::Mmt4D>();
        t.add::<linalg::Mul>();
        t.add::<linalg::Negf>();
        t.add::<linalg::PoolingNchwMax>();
        t.add::<linalg::PoolingNchwSum>();
        t.add::<linalg::PoolingNcwMax>();
        t.add::<linalg::PoolingNcwSum>();
        t.add::<linalg::PoolingNdhwcMax>();
        t.add::<linalg::PoolingNdhwcMin>();
        t.add::<linalg::PoolingNdhwcSum>();
        t.add::<linalg::PoolingNhwcMax>();
        t.add::<linalg::PoolingNhwcMaxUnsigned>();
        t.add::<linalg::PoolingNhwcMin>();
        t.add::<linalg::PoolingNhwcMinUnsigned>();
        t.add::<linalg::PoolingNhwcSum>();
        t.add::<linalg::PoolingNwcMax>();
        t.add::<linalg::PoolingNwcMaxUnsigned>();
        t.add::<linalg::PoolingNwcMin>();
        t.add::<linalg::PoolingNwcMinUnsigned>();
        t.add::<linalg::PoolingNwcSum>();
        t.add::<linalg::Powf>();
        t.add::<linalg::QuantizedBatchMatmul>();
        t.add::<linalg::QuantizedMatmul>();
        t.add::<linalg::Reciprocal>();
        t.add::<linalg::Round>();
        t.add::<linalg::Rsqrt>();
        t.add::<linalg::Select>();
        t.add::<linalg::Sqrt>();
        t.add::<linalg::Square>();
        t.add::<linalg::Sub>();
        t.add::<linalg::Tanh>();
        t.add::<linalg::Transpose>();
        t.add::<linalg::Vecmat>();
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| o != root && self.table.handler(ssa, o).is_some()).collect();
        for op in work {
            let Some(parts) = self.table.parts(ssa, op) else { continue };
            generalize(cx, ssa, op, parts);
        }
        self.driver.run(cx, ssa, root, exec)
    }
}

/// `#linalg.iterator_type<kind>`
pub(super) fn iterator(kind: &str) -> Attribute<'static> {
    Attribute::Extended { ext: Box::new(Extended { name: Str::from("linalg.iterator_type"), body: Some(Str::from(alloc::format!("<{kind}>"))), params: Vec::new() }), ty: None }
}

/// 把命名 op `op`（部件 `p`）换成 `linalg.generic`
/// 各操作数的 indexing map：定义里没有 maps 的逐元素 op 按秩取恒等（标量、0 维取空）
pub(super) fn maps_of(ssa: &SsaCfg<'_>, p: &Parts) -> Vec<AffineMap> {
    p.maps.clone().unwrap_or_else(|| {
        let n = p.outputs.first().map_or(0, |&o| ssa.value(o).ty().shape().map_or(0, |d| d.len() as u32));
        p.inputs.iter().chain(&p.outputs).map(|&v| if ssa.value(v).ty().shape().map_or(0, |d| d.len() as u32) == 0 { AffineMap { dims: n, syms: 0, results: Vec::new() } } else { AffineMap::identity(n) }).collect()
    })
}

pub(super) fn generalize(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, op: OpId, p: Parts) {
    let maps = maps_of(ssa, &p);
    let dims = maps.first().map_or(0, |m| m.dims);
    let outs = &maps[p.inputs.len().min(maps.len())..];
    let iterators = (0..dims).map(|d| iterator(if outs.iter().any(|m| m.uses_dim(d)) { "parallel" } else { "reduction" })).collect();
    let g = linalg::Generic {
        inputs: p.inputs,
        outputs: p.outputs,
        indexing_maps: Attribute::Array(maps.iter().map(Attribute::from).collect()),
        iterator_types: Attribute::Array(iterators),
        result_tensors: p.result_tensors,
        ..Default::default()
    };
    let name = alloc::format!("{}.{}", <linalg::Generic as Op<'static>>::DIALECT, <linalg::Generic as Op<'static>>::NAME);
    let mut st = g.state();
    st.kind = cx.dialects().kind_of(&name);
    // 同 MLIR：属性字典按名字有序
    st.attrs = ssa.op(op).attrs().to_vec();
    st.attrs.sort_by(|a, b| a.name.cmp(&b.name));
    st.loc = ssa.op(op).loc().cloned();
    let new = ssa.create(name, st);
    ssa.op_mut(new).insert(At::Before(op));
    let body = ssa.op(new).region(0);
    ssa.region_mut(p.region).splice(body, 0);
    // 函数体少了输出的入口参数（`linalg.map`）：按输出的元素类型补在后面
    if let Some(&entry) = ssa.region(body).blocks().first() {
        let operands: Vec<ValueId> = ssa.op(new).operands().to_vec();
        for &v in &operands[ssa.block(entry).args().len().min(operands.len())..] {
            let ty = ssa.value(v).ty().element_type().clone();
            ssa.block_mut(entry).add_arg(ty, None);
        }
    }
    let (old, made) = (ssa.op(op).results().to_vec(), ssa.op(new).results().to_vec());
    for (o, n) in old.into_iter().zip(made) {
        ssa.value_mut(o).replace_all_uses(n);
    }
    ssa.op_mut(op).erase();
}
