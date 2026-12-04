#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
#[inline]
pub fn named_templates() -> Vec<crate::Template> {
    alloc::vec![Copy::template(), Exp::template(), Log::template(),
        Abs::template(), Ceil::template(), Floor::template(),
        Negf::template(), Reciprocal::template(), Round::template(),
        Sqrt::template(), Rsqrt::template(), Square::template(),
        Tanh::template(), Erf::template(), Add::template(), Sub::template(),
        Mul::template(), Div::template(), DivUnsigned::template(),
        Max::template(), Min::template(), Powf::template(),
        Select::template(), QuantizedMatmul::template(), Mmt4d::template(),
        BatchMmt4d::template(), QuantizedBatchMatmul::template(),
        Matvec::template(), Vecmat::template(), BatchMatvec::template(),
        BatchVecmat::template(), Dot::template(), Conv1d::template(),
        Conv2d::template(), Conv3d::template(), Conv1dNwcWcf::template(),
        Conv1dNcwFcw::template(), Conv2dNhwcHwcf::template(),
        Conv2dNhwcFhwc::template(), Conv2dNhwcHwcfQ::template(),
        Conv2dNhwcFhwcQ::template(), Conv2dNchwFchwQ::template(),
        Conv2dNchwFchw::template(), Conv2dNgchwFgchw::template(),
        Conv2dNgchwGfchw::template(), Conv2dNhwgcGfhwc::template(),
        Conv2dNhwgcGfhwcQ::template(), Conv2dNgchwGfchwQ::template(),
        Conv3dNdhwcDhwcf::template(), Conv3dNdhwcDhwcfQ::template(),
        Conv3dNcdhwFcdhw::template(), DepthwiseConv1dNwcWc::template(),
        DepthwiseConv1dNcwCw::template(), DepthwiseConv1dNwcWcm::template(),
        DepthwiseConv2dNhwcHwc::template(),
        DepthwiseConv2dNchwChw::template(),
        DepthwiseConv2dNhwcHwcQ::template(),
        DepthwiseConv2dNhwcHwcm::template(),
        DepthwiseConv2dNhwcHwcmQ::template(),
        DepthwiseConv3dNdhwcDhwc::template(),
        DepthwiseConv3dNcdhwCdhw::template(),
        DepthwiseConv3dNdhwcDhwcm::template(), PoolingNhwcSum::template(),
        PoolingNchwSum::template(), PoolingNhwcMax::template(),
        PoolingNhwcMaxUnsigned::template(), PoolingNchwMax::template(),
        PoolingNhwcMin::template(), PoolingNhwcMinUnsigned::template(),
        PoolingNwcSum::template(), PoolingNcwSum::template(),
        PoolingNwcMax::template(), PoolingNwcMaxUnsigned::template(),
        PoolingNcwMax::template(), PoolingNwcMin::template(),
        PoolingNwcMinUnsigned::template(), PoolingNdhwcSum::template(),
        PoolingNdhwcMax::template(), PoolingNdhwcMin::template(),
        Fill::template(), FillRng2d::template()]
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
#[inline]
pub fn contraction_templates() -> Vec<crate::Template> {
    alloc::vec![Matmul::template(), BatchMatmul::template(),
        BatchReduceMatmul::template(), Contract::template()]
}

/// Writes ` ins(%a, %b : t, u)`
pub(super) fn operands<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, kw: &str, vs: &[ValueId], tys: &[Type<'_>]) -> fmt::Result {
    write!(p, " {kw}(")?;
    p.values(vs, ", ")?;
    write!(p, " : {})", Sep(tys, ", "))
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
#[inline]
pub fn dst_templates() -> Vec<crate::Template> {
    alloc::vec![Transpose::template(), Broadcast::template(), Map::template(), Reduce::template(), Elementwise::template()]
}
