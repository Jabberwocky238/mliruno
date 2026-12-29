//! `amdgpu-resolve-strided-metadata`（MLIR `ResolveStridedMetadata.cpp`）：`extract_strided_metadata` 取的是
//! `fat_raw_buffer_cast` 的结果时，改成取 cast 的源；基址用 cast 结果（类型不同时 `reinterpret_cast` 成 0 维），
//! `resetOffset` 的偏移为 0。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{amdgpu, arith, memref};
use mlircontext::StaticSingleAssignment;

use crate::passes::memref_view::StridedMetadata;
use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// amdgpu-resolve-strided-metadata
pub struct AmdgpuResolveStridedMetadata {
    driver: Canonicalize,
}

impl Default for AmdgpuResolveStridedMetadata {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(MetadataOfFatRawBufferCast);
        let mut driver = Canonicalize::new().top_down(false);
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl AmdgpuResolveStridedMetadata {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for AmdgpuResolveStridedMetadata {
    fn name(&self) -> &str {
        "amdgpu-resolve-strided-metadata"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// MLIR `ExtractStridedMetadataOnFatRawBufferCastFolder`
struct MetadataOfFatRawBufferCast;

impl<'a> Rule<'a> for MetadataOfFatRawBufferCast {
    type Root = memref::ExtractStridedMetadataOp;

    fn rewrite(&self, m: &memref::ExtractStridedMetadataOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(cast_op) = rw.ssa().value(m.source).defining_op() else { return false };
        let Some(cast) = rw.ssa().op(cast_op).get::<amdgpu::FatRawBufferCastOp>() else { return false };
        let src_ty = rw.ty_of(cast.source);
        let Some((meta, rank)) = StridedMetadata::op(rw.ssa(), cast.source, src_ty) else { return false };
        let new = rw.create(&meta, op);
        let nr = rw.ssa().op(new).results().to_vec();
        let olds = rw.ssa().op(op).results().to_vec();
        let mut results: Vec<Option<ValueId>> = Vec::new();
        if !rw.ssa().value(olds[0]).has_uses() {
            results.push(None);
        } else {
            let cast_res = rw.ssa().op(cast_op).results()[0];
            if m.base_buffer == cast.result {
                results.push(Some(cast_res));
            } else {
                let rc = memref::ReinterpretCastOp {
                    source: cast_res,
                    static_offsets: ctx.dense_i64(&[0]),
                    static_sizes: ctx.dense_i64(&[]),
                    static_strides: ctx.dense_i64(&[]),
                    result: m.base_buffer.clone(),
                    ..Default::default()
                };
                results.push(Some(rw.create_value(&rc, op)));
            }
        }
        if cast.reset_offset {
            results.push(Some(rw.create_value(&arith::Constant { value: ctx.integer(0, Ty::INDEX), result: Ty::INDEX, ..Default::default() }, op)));
        } else {
            results.push(Some(nr[1]));
        }
        results.extend(nr[2..2 + 2 * rank].iter().map(|&v| Some(v)));
        for (&o, n) in olds.iter().zip(results) {
            if let Some(n) = n {
                rw.replace_all_uses(o, n);
            }
        }
        rw.erase(op);
        true
    }
}
