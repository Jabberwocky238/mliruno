//! linalg 方言的副作用（参照上游 `getGenericEffectsImpl`）：结构化 op 的 memref 操作数一律按读和写算（各 op 的操作数
//! 分组不统一，分不清输入、输出，从严）；纯张量语义自身没有副作用；内部 op 的副作用也算（上游 `RecursiveMemoryEffects`）。`pack` / `unpack`：memref 的源读、目标写。

use alloc::vec::Vec;

use mlircontext::{MemRefType, OpId};
use mlirformat::SsaCfg;
use mlirformat::dialects::linalg;

use super::{Effect, Effects};

/// 结构化 op：memref 操作数读写
fn structured(ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<Effect>) {
    for &v in ssa.op(op).operands() {
        if MemRefType::try_from(ssa.value(v).ty()).is_ok() {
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

impl<'a> Effects<'a> for linalg::FillRng2d {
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
        if MemRefType::try_from(ssa.value(self.source).ty()).is_ok() {
            out.push(Effect::read(self.source));
        }
        if MemRefType::try_from(ssa.value(self.dest).ty()).is_ok() {
            out.push(Effect::write(self.dest));
        }
    }
}

/// memref 的源读、目标写
impl<'a> Effects<'a> for linalg::UnPackOp {
    fn effects(&self, ssa: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if MemRefType::try_from(ssa.value(self.source).ty()).is_ok() {
            out.push(Effect::read(self.source));
        }
        if MemRefType::try_from(ssa.value(self.dest).ty()).is_ok() {
            out.push(Effect::write(self.dest));
        }
    }
}
