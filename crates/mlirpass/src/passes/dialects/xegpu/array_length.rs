//! 数组长优化（MLIR `XeGPUArrayLengthOptimization.cpp`）：最内维是子组宽的整数倍且更宽的 2D 描述符，改成按子组宽
//! 分块、数组长 = 倍数；`load_nd` 的结果改成各块沿非最内维堆起来，`extract_strided_slice` 的偏移跟着换算。

use crate::analysis::LayoutOps;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData};
use mlirformat::Shaped;
use mlirformat::dialects::xegpu::TensorDesc;

use mlirformat::dialects::{vector, xegpu};

use crate::{Rewriter, Rule};

/// 子组宽：pvc / bmg / cri 都是 16，未知芯片同上游缺省也取 16
const SUBGROUP_SIZE: i64 = 16;

/// `load_nd` 带非恒等转置
fn transposing(l: &xegpu::LoadNdOp) -> bool {
    l.transpose.as_ref().and_then(Attribute::ints).is_some_and(|p| p != [0, 1])
}

/// lane 布局是转置的（`[n, 1]`，n ≠ 1）：留给转置窥孔
fn transpose_lanes(td: &TensorDesc) -> bool {
    td.layout.as_ref().map(|l| l.lane_layout()).is_some_and(|l| l.len() == 2 && l[0] != 1 && l[1] == 1)
}

pub(super) struct OptimizeCreateNdDesc;

impl<'a> Rule<'a> for OptimizeCreateNdDesc {
    type Root = xegpu::CreateNdDescOp;

    fn rewrite(&self, c: &xegpu::CreateNdDescOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mut td) = TensorDesc::of(rw.ssa().cfg().interners().legacy_type(c.tensor_desc)) else { return false };
        // 子字节类型暂不支持
        if td.elem_bits().is_none_or(|b| b < 8) {
            return false;
        }
        let [rows, fcd] = td.shape[..] else { return false };
        if fcd % SUBGROUP_SIZE != 0 || fcd <= SUBGROUP_SIZE || td.array_length != 1 || transpose_lanes(&td) {
            return false;
        }
        let src = rw.ssa().value(c.source).ty();
        if !matches!(src, TypeData::Integer { .. }) && Shaped::memref(src).is_err() {
            return false;
        }
        let desc = rw.ssa().op(op).result(0);
        if rw.ssa().value(desc).uses().iter().any(|u| rw.ssa().op(u.op).get::<xegpu::LoadNdOp>().is_some_and(|l| transposing(&l))) {
            return false;
        }
        let n = fcd / SUBGROUP_SIZE;
        td.shape = alloc::vec![rows, fcd / n];
        td.array_length = n;
        rw.replace_with(op, &xegpu::CreateNdDescOp { tensor_desc: rw.ssa().cfg().interners().legacy_ty(&td.ty()), ..c.clone() })
    }
}

pub(super) struct OptimizeLoadNd;

impl<'a> Rule<'a> for OptimizeLoadNd {
    type Root = xegpu::LoadNdOp;

    fn rewrite(&self, l: &xegpu::LoadNdOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(td) = TensorDesc::of(rw.ssa().value(l.tensor_desc).ty()) else { return false };
        let n = td.array_length;
        if n <= 1 || transposing(l) || transpose_lanes(&td) || td.shape.len() != 2 {
            return false;
        }
        let Some(orig) = rw.ssa().cfg().interners().legacy_type(l.value).dims().filter(|d| d.len() == 2) else { return false };
        // 各块沿非最内维堆起来：[块高 × 数组长, 块宽]
        let shape = [td.shape[0] * n, td.shape[1]];
        if orig == shape {
            return false;
        }
        let value = Type::vector(&shape, &[], rw.ssa().cfg().interners().legacy_type(l.value).element_type().clone());
        rw.replace_with(op, &xegpu::LoadNdOp { value: rw.ssa().cfg().interners().legacy_ty(&value), ..l.clone() })
    }
}

pub(super) struct UpdateExtractStridedSlice;

impl<'a> Rule<'a> for UpdateExtractStridedSlice {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, s: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if rw.ssa().value(s.source).ty().dims().map(|d| d.len()) != Some(2) {
            return false;
        }
        let Some(l) = rw.ssa().value(s.source).defining::<xegpu::LoadNdOp>() else { return false };
        let Some(td) = TensorDesc::of(rw.ssa().value(l.tensor_desc).ty()) else { return false };
        if td.array_length <= 1 || td.shape.len() != 2 {
            return false;
        }
        let (Some(offsets), Some(sizes), Some(strides)) = (s.offsets.ints(), s.sizes.ints(), s.strides.ints()) else { return false };
        if offsets.len() != 2 || sizes.len() != 2 || strides.len() != 2 {
            return false;
        }
        let (height, width) = (td.shape[0], td.shape[1]);
        // 整块落在第 0 块里的不用改；跨块的偏移须对齐块宽
        if offsets[1] < width || offsets[1] % width != 0 {
            return false;
        }
        let block = offsets[1] / width;
        let offsets: Vec<i64> = alloc::vec![offsets[0] + block * height, 0];
        rw.replace_with(op, &vector::ExtractStridedSliceOp { offsets: Attribute::int_array(&offsets), ..s.clone() })
    }
}
