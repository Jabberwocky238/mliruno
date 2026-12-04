//! `amdgpu.scaled_mfma`: its canonicalization pattern (upstream `PackScales`): a scale inserted from
//! one element of a vector of scales takes four of them packed, picking its own by the op's index

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Dim, OpId, Part, Type};
use mlirformat::amdgpu::ScaledMFMAOp;
use mlirformat::vector::{ExtractOp, ExtractStridedSliceOp, ExtractStridedSliceOpParts, InsertOp, ShapeCastOp, ShapeCastOpParts};

use super::_canonicalize::{def_of, AmdgpuRegistry, PACKED_SCALES};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `PackScales`
pub struct PackScales;

impl<'a, O> Pattern<'a, O> for PackScales
where
    O: AmdgpuRegistry<'a> + Contains<ScaledMFMAOp<'a>> + Contains<InsertOp<'a>> + Contains<ExtractOp<'a>> + Contains<ShapeCastOp<'a>> + Contains<ExtractStridedSliceOp<'a>>,
{
    const NAME: &'static str = "PackScales";

    fn matches(op: &O) -> bool {
        Contains::<ScaledMFMAOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let mut picks = Vec::new();
        for (a, scales) in [(true, ScaledMFMAOp::scales_a(rw.ssa(), op)), (false, ScaledMFMAOp::scales_b(rw.ssa(), op))] {
            let b = rw.ssa();
            let Some(insert) = def_of::<O, InsertOp<'a>>(b, scales) else { return false };
            let stored = InsertOp::value_to_store(b, insert);
            if matches!(b.value_type(stored), Type::Shaped(_)) {
                return false;
            }
            let Some(extract) = def_of::<O, ExtractOp<'a>>(b, stored) else { return false };
            let src = ExtractOp::source(b, extract);
            let Type::Shaped(s) = b.value_type(src) else { return false };
            let Some(shape) = s.shape.as_ref().and_then(|d| d.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<Vec<i64>>>()) else { return false };
            let n: i64 = shape.iter().product();
            if n < PACKED_SCALES {
                return false;
            }
            let Some(e) = b.get::<ExtractOp<'a>>(extract) else { return false };
            let pos: Vec<i64> = match &e.static_position {
                Attribute::DenseArray { values, .. } => values.iter().filter_map(|v| v.parse().ok()).collect(),
                _ => return false,
            };
            let idx = pos.iter().zip(&shape).fold(0i64, |acc, (p, d)| acc * d + p);
            let (mut offset, mut opsel) = (idx - idx % PACKED_SCALES, idx % PACKED_SCALES);
            if n - offset < PACKED_SCALES {
                opsel = PACKED_SCALES - (n - idx);
                offset = n - PACKED_SCALES;
            }
            picks.push((a, src, s.elem.as_ref().clone(), n, offset, opsel));
        }
        rw.set_before(op);
        let mut news = Vec::new();
        for (a, src, elem, n, offset, opsel) in picks {
            let flat = Type::vector(&[n], &[false], elem.clone());
            let src_ty = rw.ssa().value_type(src).clone();
            let state = ShapeCastOp::state(ShapeCastOpParts { source: src, source_ty: src_ty, result: flat.clone() }, Vec::new(), None);
            let flat_v = rw.put(ShapeCastOp::default(), state);
            let slice_ty = Type::vector(&[PACKED_SCALES], &[false], elem);
            let state = ExtractStridedSliceOp::state(ExtractStridedSliceOpParts { source: flat_v, source_ty: flat, result: slice_ty }, Vec::new(), None);
            let slice = ExtractStridedSliceOp { offsets: Attribute::int_array(&[offset]), sizes: Attribute::int_array(&[PACKED_SCALES]), strides: Attribute::int_array(&[1]), ..Default::default() };
            news.push((a, rw.put(slice, state), opsel));
        }
        // the operand groups as declared: sourceA, sourceB, destC, scalesA (3), scalesB (4)
        for (a, v, opsel) in news {
            let at = rw.ssa().group_range(op, Part::Operands, if a { 3 } else { 4 }).start;
            rw.set_operand(op, at, v);
            rw.update::<ScaledMFMAOp<'a>>(op, |m| {
                if a {
                    m.scales_idx_a = Attribute::i32(opsel);
                } else {
                    m.scales_idx_b = Attribute::i32(opsel);
                }
            });
        }
        true
    }
}

impl<'a, O> Canonicalize<'a, O> for ScaledMFMAOp<'a>
where
    O: AmdgpuRegistry<'a> + Contains<ScaledMFMAOp<'a>> + Contains<InsertOp<'a>> + Contains<ExtractOp<'a>> + Contains<ShapeCastOp<'a>> + Contains<ExtractStridedSliceOp<'a>>,
{
    type Patterns = (PackScales, ());
}
