//! linalg 方言的副作用（参照上游 `getGenericEffectsImpl`）：结构化 op 的 memref 操作数一律按读和写算（各 op 的操作数
//! 分组不统一，分不清输入、输出，从严）；纯张量语义自身没有副作用；内部 op 的副作用也算（上游 `RecursiveMemoryEffects`）。`pack` / `unpack`：memref 的源读、目标写。

use alloc::vec::Vec;

use mlircontext::{OpId, ShapedKind, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::linalg;

use super::{Effect, Effects, EffectsTable};

pub(super) fn register(t: &mut EffectsTable) {
    t.add::<linalg::Abs>();
    t.add::<linalg::Add>();
    t.add::<linalg::BatchMatmul>();
    t.add::<linalg::BatchMatvec>();
    t.add::<linalg::BatchMmt4D>();
    t.add::<linalg::BatchReduceMatmul>();
    t.add::<linalg::BatchVecmat>();
    t.add::<linalg::Broadcast>();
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
    t.add::<linalg::Div>();
    t.add::<linalg::Elementwise>();
    t.add::<linalg::DivUnsigned>();
    t.add::<linalg::Dot>();
    t.add::<linalg::Erf>();
    t.add::<linalg::Exp>();
    t.add::<linalg::Fill>();
    t.add::<linalg::Floor>();
    t.add::<linalg::Generic>();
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
    t.add::<linalg::Reduce>();
    t.add::<linalg::Round>();
    t.add::<linalg::Rsqrt>();
    t.add::<linalg::Select>();
    t.add::<linalg::SoftmaxOp>();
    t.add::<linalg::Sqrt>();
    t.add::<linalg::Square>();
    t.add::<linalg::Sub>();
    t.add::<linalg::Tanh>();
    t.add::<linalg::Transpose>();
    t.add::<linalg::Vecmat>();
    t.add::<linalg::WinogradFilterTransformOp>();
    t.add::<linalg::WinogradInputTransformOp>();
    t.add::<linalg::WinogradOutputTransformOp>();
    t.add::<linalg::Yield>();
    t.add::<linalg::PackOp>();
    t.add::<linalg::UnPackOp>();
}

fn is_memref(ty: &Type<'_>) -> bool {
    matches!(ty.shaped(), Some(s) if s.kind == ShapedKind::MemRef)
}

/// 结构化 op：memref 操作数读写
fn structured(ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) {
    for &v in ssa.operands(op) {
        if is_memref(ssa.value_type(v)) {
            out.extend([Effect::read(v), Effect::write(v)]);
        }
    }
}

impl<'a> Effects<'a> for linalg::Abs {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Add {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::BatchMatmul {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::BatchMatvec {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::BatchMmt4D {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::BatchReduceMatmul {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::BatchVecmat {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Broadcast {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Ceil {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Contract {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv1d {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv1dNcwFcw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv1dNwcWcf {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2d {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNchwFchw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNchwFchwQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNgchwFgchw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNgchwGfchw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNgchwGfchwQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNhwcFhwc {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNhwcFhwcQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNhwcHwcf {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNhwcHwcfQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNhwgcGfhwc {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv2dNhwgcGfhwcQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv3d {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv3dNcdhwFcdhw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv3dNdhwcDhwcf {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Conv3dNdhwcDhwcfQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Copy {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv1dNcwCw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv1dNwcWc {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv1dNwcWcm {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv2dNchwChw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv2dNhwcHwc {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv2dNhwcHwcQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv2dNhwcHwcm {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv2dNhwcHwcmQ {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv3dNcdhwCdhw {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv3dNdhwcDhwc {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DepthwiseConv3dNdhwcDhwcm {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Div {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Elementwise {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::DivUnsigned {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Dot {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Erf {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Exp {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Fill {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Floor {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Generic {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Log {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Map {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Matmul {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Matvec {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Max {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Min {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Mmt4D {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Mul {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Negf {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNchwMax {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNchwSum {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNcwMax {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNcwSum {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNdhwcMax {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNdhwcMin {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNdhwcSum {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNhwcMax {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNhwcMaxUnsigned {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNhwcMin {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNhwcMinUnsigned {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNhwcSum {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNwcMax {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNwcMaxUnsigned {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNwcMin {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNwcMinUnsigned {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::PoolingNwcSum {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Powf {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::QuantizedBatchMatmul {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::QuantizedMatmul {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Reciprocal {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Reduce {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Round {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Rsqrt {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Select {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::SoftmaxOp {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Sqrt {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Square {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Sub {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Tanh {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Transpose {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Vecmat {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::WinogradFilterTransformOp {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::WinogradInputTransformOp {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::WinogradOutputTransformOp {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

impl<'a> Effects<'a> for linalg::Yield {
    const RECURSIVE: bool = true;

    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        structured(ssa, op, out);
    }
}

/// memref 的源读、目标写
impl<'a> Effects<'a> for linalg::PackOp {
    fn effects(&self, ssa: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if is_memref(ssa.value_type(self.source)) {
            out.push(Effect::read(self.source));
        }
        if is_memref(ssa.value_type(self.dest)) {
            out.push(Effect::write(self.dest));
        }
    }
}

/// memref 的源读、目标写
impl<'a> Effects<'a> for linalg::UnPackOp {
    fn effects(&self, ssa: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if is_memref(ssa.value_type(self.source)) {
            out.push(Effect::read(self.source));
        }
        if is_memref(ssa.value_type(self.dest)) {
            out.push(Effect::write(self.dest));
        }
    }
}
