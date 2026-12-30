//! 行为"改写成 `linalg.generic`"：linalg 命名 op 的部件（输入、输出、indexing map、函数体）怎样取。
//!
//! - 按 op 结构体登记（`#[mlir::linalg_named]` 给出 [`NamedStructured`]，[`OpRow::generalize`]），经 [`Generalizes`] 查；
//! - 上游全部命名 op 的类型列表只写在 [`upstream_named`]，本列、分区与按 op 登记的改写规则共用。

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{Op, OpId, RegionId, StaticSingleAssignment, Ty, ValueId};
use mlirformat::dialects::linalg::{self, NamedStructured};
use mlirformat::{AffineMap, Shaped};

use super::{Behaviors, OpRow, Typed};

/// 命名 op 的部件（取出时拷贝成自有的）
pub(crate) struct Parts {
    pub(crate) inputs: Vec<ValueId>,
    pub(crate) outputs: Vec<ValueId>,
    pub(crate) maps: Option<Vec<AffineMap>>,
    pub(crate) region: RegionId,
    pub(crate) result_tensors: Vec<Ty>,
}

impl Parts {
    /// 各操作数的 indexing map：定义里没有 maps 的逐元素 op 按秩取恒等（标量、0 维取空）
    pub(crate) fn maps_of(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<AffineMap> {
        let ctx = ssa.ctx();
        self.maps.clone().unwrap_or_else(|| {
            let rank = |v: ValueId| Shaped::of(ssa.value(v).ty(), ctx).and_then(|s| s.shape).map_or(0, |d| d.len() as u32);
            let n = self.outputs.first().map_or(0, |&o| rank(o));
            self.inputs.iter().chain(&self.outputs).map(|&v| if rank(v) == 0 { AffineMap { dims: n, syms: 0, results: Vec::new() } } else { AffineMap::identity(n) }).collect()
        })
    }
}

/// 表里的一项：知道具体类型 `T`，取出结构体后读部件
pub(super) trait Handler: Send + Sync {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Parts>;
}

impl<T: Op + NamedStructured> Handler for Typed<T> {
    fn parts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Parts> {
        let t = ssa.op(op).get::<T>()?;
        let p = t.parts(ssa);
        Some(Parts { inputs: p.inputs.to_vec(), outputs: p.outputs.to_vec(), maps: p.maps, region: p.region, result_tensors: p.result_tensors.to_vec() })
    }
}

/// 能改写成 `linalg.generic` 的命名 op
#[derive(Clone, Copy)]
pub struct Generalizes<'b>(&'b Behaviors);

impl Generalizes<'_> {
    /// `op` 是登记过的命名 op
    pub(crate) fn contains(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.0.row(ssa, op).is_some_and(|r| r.generalize.is_some())
    }

    /// `op` 是登记过的命名 op 时取出它的部件
    pub(crate) fn parts(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Parts> {
        self.0.row(ssa, op)?.generalize.as_deref()?.parts(ssa, op)
    }

    /// 命名 op `op` 的（输入, 输出, 各操作数的 indexing map）
    pub(crate) fn operand_maps(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(Vec<ValueId>, Vec<ValueId>, Vec<AffineMap>)> {
        let p = self.parts(ssa, op)?;
        let maps = p.maps_of(ssa);
        Some((p.inputs, p.outputs, maps))
    }
}

impl Behaviors {
    /// 能改写成 `linalg.generic` 的命名 op
    pub fn generalize(&self) -> Generalizes<'_> {
        Generalizes(self)
    }
}

impl<T: Op + NamedStructured + 'static> OpRow<'_, T> {
    /// 登记为能改写成 `linalg.generic` 的命名 op
    pub fn generalize(self) -> Self {
        self.set(|r| r.generalize = Some(Box::new(Typed::<T>::new())))
    }
}

/// 登记上游 linalg 的全部命名 op
pub(super) fn register(b: &mut Behaviors) {
    upstream_named(b);
}

/// 逐个接收命名 op 类型的访问者
pub(super) trait NamedOps {
    fn named<T: Op + NamedStructured + 'static>(&mut self);
}

impl NamedOps for Behaviors {
    fn named<T: Op + NamedStructured + 'static>(&mut self) {
        self.op::<T>().generalize();
    }
}

/// 上游 linalg 的全部命名 op，依次交给 `v`
pub(super) fn upstream_named(v: &mut impl NamedOps) {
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
