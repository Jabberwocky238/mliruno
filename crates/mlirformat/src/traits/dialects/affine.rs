//! affine 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `AffineOps.cpp`。报错同上游。
//!
//! 下标"是合法的维 / 符号"（`isValidAffineIndexOperand`，要看 affine 作用域）与 affine.load / store 一样不查，只查下标是 `index`。

use mlircontext::{Attr, Interners, Ty, TypeData};

use crate::{AffineMap, Constraint, VerifyMsg};
use crate::shaped::Shaped;

fn is_memref(itn: &Interners, v: Ty) -> bool {
    Shaped::memref(v, itn).is_some()
}

fn all_index(itn: &Interners, vs: &[Ty]) -> bool {
    vs.iter().all(|&v| matches!(itn.ty_data(v), TypeData::Index))
}

/// `affine.dma_start`：三个 memref、操作数个数、各组下标是 `index`
pub struct DmaStart;

impl Constraint<(&[Ty], &Attr, &Attr, &Attr)> for DmaStart {
    fn check(itn: &Interners, (ops, src, dst, tag): (&[Ty], &Attr, &Attr, &Attr)) -> Result<(), VerifyMsg> {
        let (ns, nd, nt) = (AffineMap::inputs_of(itn, *src), AffineMap::inputs_of(itn, *dst), AffineMap::inputs_of(itn, *tag));
        let (d, t) = (1 + ns, 2 + ns + nd);
        // 先按上游次序查三个 memref（个数不够时取不到的不查，留给个数检查）
        if ops.first().is_some_and(|&v| !is_memref(itn, v)) {
            return Err(VerifyMsg::from("expected DMA source to be of memref type"));
        }
        if ops.get(d).is_some_and(|&v| !is_memref(itn, v)) {
            return Err(VerifyMsg::from("expected DMA destination to be of memref type"));
        }
        if ops.get(t).is_some_and(|&v| !is_memref(itn, v)) {
            return Err(VerifyMsg::from("expected DMA tag to be of memref type"));
        }
        let all = ns + nd + nt;
        if ops.len() != all + 3 + 1 && ops.len() != all + 3 + 1 + 2 {
            return Err(VerifyMsg::from("incorrect number of operands"));
        }
        if !all_index(itn, &ops[1..d]) {
            return Err(VerifyMsg::from("src index to dma_start must have 'index' type"));
        }
        if !all_index(itn, &ops[d + 1..t]) {
            return Err(VerifyMsg::from("dst index to dma_start must have 'index' type"));
        }
        if !all_index(itn, &ops[t + 1..t + 1 + nt]) {
            return Err(VerifyMsg::from("tag index to dma_start must have 'index' type"));
        }
        Ok(())
    }
}

/// `affine.dma_wait`：tag 是 memref、下标是 `index`
pub struct DmaWait;

impl Constraint<(&[Ty], &Attr)> for DmaWait {
    fn check(itn: &Interners, (ops, tag): (&[Ty], &Attr)) -> Result<(), VerifyMsg> {
        if ops.first().is_some_and(|&v| !is_memref(itn, v)) {
            return Err(VerifyMsg::from("expected DMA tag to be of memref type"));
        }
        let n = AffineMap::inputs_of(itn, *tag).min(ops.len().saturating_sub(1));
        if !all_index(itn, &ops[1.min(ops.len())..1.min(ops.len()) + n]) {
            return Err(VerifyMsg::from("index to dma_wait must have 'index' type"));
        }
        Ok(())
    }
}
