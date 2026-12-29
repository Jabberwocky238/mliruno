use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::mlir;
use super::{QuantParams, Storage};

/// `!quant.uniform<..>`：每层 `<i8:f32, 2.0:10>`、每通道 `<i8:f32:1, {2.0:10,3.0}>`、
/// sub-channel `<i8:f32:{0:1, 1:2}, {{2.0, 3.0}}>`
#[mlir::ty(
    "quant.uniform",
    format = "`<` quant_storage($signed, $storage, $min, $max) `` `:` `` float_type($expressed) (`` `:` `` quant_blocks($blocks)^)? (`` `:` `` $axis^)? `,` quant_params($shape, $scales, $zeros, ref($axis), ref($blocks)) `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformQuantized {
    pub signed: bool,
    pub storage: Ty,
    /// 存储值的范围；与存储类型的缺省范围相同的为 `None`
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub expressed: Ty,
    /// 每通道的通道轴
    pub axis: Option<i64>,
    /// sub-channel 的各维与块大小，依次成对
    pub blocks: Option<Vec<i64>>,
    /// sub-channel 参数表的形状
    pub shape: Vec<i64>,
    pub scales: Vec<String>,
    pub zeros: Vec<i64>,
}

impl UniformQuantized {
    /// 量化参数的排布
    pub fn params(&self) -> QuantParams {
        let index = |n: i64| usize::try_from(n).unwrap_or(usize::MAX);
        let mut ps: Vec<(String, i64)> = self.scales.iter().cloned().zip(self.zeros.iter().copied()).collect();
        if let Some(b) = &self.blocks {
            return QuantParams::Sub(b.chunks_exact(2).map(|b| (index(b[0]), b[1])).collect(), self.shape.clone(), ps);
        }
        if let Some(a) = self.axis {
            return QuantParams::Axis(index(a), ps);
        }
        let (s, z) = ps.pop().unwrap_or_default();
        QuantParams::Layer(s, z)
    }

    /// 存储类型的位宽
    pub fn width(&self, ctx: &Context) -> u32 {
        Storage::width(ctx, self.storage).unwrap_or(0)
    }
}
