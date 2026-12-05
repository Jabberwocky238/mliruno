//! `convert-vector-to-amx` (upstream `VectorToAMX.cpp`): a `vector.contract` (add) of VNNI-packed
//! 3-d operands and a 2-d accumulator of AMX shapes (i8 x i8 -> i32, f16 / bf16 -> f32) made
//! `x86.amx.tile_muli` / `tile_mulf` of tiles loaded straight from the transfer reads feeding it
//! (else through stack buffers), its result stored straight into the transfer write it feeds
//! (else read back through a stack buffer)

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, Attribute, Contains, Dim, Error, Extended, FloatKind, OpId, Shaped, ShapedKind, Signedness, Type, ValueId, SSA};
use mlirformat::{arith, memref, ub, vector, x86, Ofr};

use crate::analysis::{MemrefLayout, MemrefReshape};
use crate::dialects::{const_index, ofr_subview_type, subview, Reshape, SliceRegistry};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};
use moremath::Executor;

/// The ops the pass looks at or makes
pub(super) trait VectorToAmxRegistry<'a>: SliceRegistry<'a> + Rewrites<'a> + Contains<vector::ContractionOp<'a>> + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<memref::CollapseShapeOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<x86::TileLoadOp<'a>> + Contains<x86::TileStoreOp<'a>> + Contains<x86::TileMulFOp<'a>> + Contains<x86::TileMulIOp<'a>> + Contains<ub::PoisonOp<'a>> {}

impl<'a, O> VectorToAmxRegistry<'a> for O where O: SliceRegistry<'a> + Rewrites<'a> + Contains<vector::ContractionOp<'a>> + Contains<vector::TransferReadOp<'a>> + Contains<vector::TransferWriteOp<'a>> + Contains<memref::CollapseShapeOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<x86::TileLoadOp<'a>> + Contains<x86::TileStoreOp<'a>> + Contains<x86::TileMulFOp<'a>> + Contains<x86::TileMulIOp<'a>> + Contains<ub::PoisonOp<'a>> {}

fn shape(t: &Type<'_>) -> Vec<i64> {
    t.dims().unwrap_or_default()
}

fn bits(t: &Type<'_>) -> i64 {
    i64::from(t.element_type().bit_width().unwrap_or(0))
}

/// `!x86.amx.tile<RxCxT>`
fn tile_type<'a>(rows: i64, cols: i64, elem: &Type<'a>) -> Type<'a> {
    Type::Extended(Box::new(Extended { name: "x86.amx.tile".into(), body: Some(format!("<{rows}x{cols}x{elem}>").into()), params: Vec::new() }))
}

fn memref_of<'a>(dims: &[i64], elem: &Type<'a>) -> Type<'a> {
    Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(dims.iter().map(|d| Dim::from(*d)).collect()), elem: elem.clone().into(), extras: Vec::new() }))
}

/// upstream's `verifyAmxShape`
fn amx_shape(t: &Type<'_>) -> bool {
    let s = shape(t);
    if s.len() != 2 && s.len() != 3 {
        return false;
    }
    let (rows, mut cols, w) = (s[0], s[1], bits(t));
    if w == 0 {
        return false;
    }
    if s.len() == 3 {
        let vnni = 32 / w;
        if s[2] != vnni {
            return false;
        }
        cols *= vnni;
    }
    rows <= 16 && cols * w <= 512
}

fn dim_of(e: &AffineExpr) -> Option<u32> {
    match e {
        AffineExpr::Dim(d) => Some(*d),
        _ => None,
    }
}

/// The iterator kinds (true: reduction)
fn reductions(a: &Attribute<'_>) -> Option<Vec<bool>> {
    let Attribute::Array(xs) = a else { return None };
    Some(xs.iter().map(|x| format!("{x}").contains("reduction")).collect())
}

/// upstream's `isAmxVnniLayout`
fn vnni_layout(maps: &[AffineMap], red: &[bool], lhs: &Type<'_>, rhs: &Type<'_>, acc: &Type<'_>) -> bool {
    if shape(acc).len() != 2 || shape(lhs).len() != 3 || shape(rhs).len() != 3 || !amx_shape(lhs) || !amx_shape(rhs) || !amx_shape(acc) || maps.len() != 3 {
        return false;
    }
    let (a, b, c) = (&maps[0], &maps[1], &maps[2]);
    if a.dims != 4 || a.results.len() != 3 || b.results.len() != 3 || c.results.len() < 2 {
        return false;
    }
    // inferContractionDims: k in a and b, not c
    let dims = |m: &AffineMap| m.results.iter().filter_map(dim_of).collect::<Vec<_>>();
    let (da, db, dc) = (dims(a), dims(b), dims(c));
    let k = (0..a.dims).filter(|d| da.contains(d) && db.contains(d) && !dc.contains(d)).count();
    if k != 2 {
        return false;
    }
    let is_red = |d: u32| red.get(d as usize).copied();
    let (Some(vnni_a), Some(vnni_b)) = (dim_of(&a.results[2]), dim_of(&b.results[2])) else { return false };
    if vnni_a != vnni_b || is_red(vnni_a) != Some(true) {
        return false;
    }
    let (Some(red_a), Some(red_b)) = (dim_of(&a.results[1]), dim_of(&b.results[0])) else { return false };
    if red_a != red_b || is_red(red_a) != Some(true) {
        return false;
    }
    let (Some(m_c), Some(n_c)) = (dim_of(&c.results[0]), dim_of(&c.results[1])) else { return false };
    let Some(m_a) = dim_of(&a.results[0]) else { return false };
    if is_red(m_a) != Some(false) || m_a != m_c {
        return false;
    }
    let Some(n_b) = dim_of(&b.results[1]) else { return false };
    is_red(n_b) == Some(false) && n_b == n_c
}

/// upstream's `validateOperands`
fn valid_types(lhs: &Type<'_>, rhs: &Type<'_>, acc: &Type<'_>) -> bool {
    let i = |t: &Type<'_>, w: u32| matches!(t.element_type(), Type::Integer { signedness: Signedness::Signless, width } if *width == w);
    let f = |t: &Type<'_>, k: FloatKind| matches!(t.element_type(), Type::Float(x) if *x == k);
    if i(acc, 32) {
        i(lhs, 8) && i(rhs, 8)
    } else if f(acc, FloatKind::F32) {
        (f(lhs, FloatKind::F16) && f(rhs, FloatKind::F16)) || (f(lhs, FloatKind::BF16) && f(rhs, FloatKind::BF16))
    } else {
        false
    }
}

/// Whether the trailing `n` dims of memref type `t` are contiguous
fn trailing_contiguous(t: &Shaped<'_>, n: usize) -> bool {
    let (Some(dims), Some((strides, _))) = (t.dims(), t.strides_and_offset()) else { return false };
    let r = dims.len();
    if n > r || strides.last() != Some(&1) {
        return false;
    }
    (r - n..r - 1).all(|i| dims[i + 1] != Dim::DYNAMIC && strides[i] != Dim::DYNAMIC && strides[i] == strides[i + 1] * dims[i + 1])
}

/// What builds at the insertion point
struct B<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: VectorToAmxRegistry<'a>> B<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn index(&mut self, v: i64) -> ValueId {
        self.rw.put(arith::Constant { value: Attribute::index(v) }, arith::Constant::state(arith::ConstantParts { result: Type::Index }, Vec::new(), None))
    }

    /// upstream's `collapseLastDim`
    fn collapse_last(&mut self, m: ValueId) -> ValueId {
        let src_ty = self.ty(m);
        let rank = shape(&src_ty).len() as i64;
        let mut groups: Vec<Vec<i64>> = (0..rank - 2).map(|i| vec![i]).collect();
        groups.push(vec![rank - 2, rank - 1]);
        let Type::Shaped(s) = &src_ty else { return m };
        let Some(result) = s.collapsed(&groups) else { return m };
        self.rw.put(memref::CollapseShapeOp { reassociation: Reshape::attr(&groups) }, memref::CollapseShapeOp::state(memref::CollapseShapeOpParts { src: m, src_ty, result }, Vec::new(), None))
    }

    fn tile_load(&mut self, base: ValueId, rows: i64, cols: i64, elem: &Type<'a>) -> ValueId {
        let base_ty = self.ty(base);
        let zero = self.index(0);
        let n = shape(&base_ty).len();
        let parts = x86::TileLoadOpParts { base, indices: vec![zero; n], stride: Vec::new(), base_ty, indices_ty: Type::Index, stride_ty: Type::Index, res: tile_type(rows, cols, elem) };
        self.rw.put(x86::TileLoadOp::default(), x86::TileLoadOp::state(parts, Vec::new(), None))
    }

    fn tile_store(&mut self, base: ValueId, tile: ValueId) {
        let (base_ty, val_ty) = (self.ty(base), self.ty(tile));
        let zero = self.index(0);
        let n = shape(&base_ty).len();
        let parts = x86::TileStoreOpParts { base, indices: vec![zero; n], val: tile, stride: Vec::new(), base_ty, indices_ty: Type::Index, val_ty, stride_ty: Type::Index };
        self.rw.create(x86::TileStoreOp::default(), x86::TileStoreOp::state(parts, Vec::new(), None));
    }

    fn alloca(&mut self, ty: Type<'a>) -> ValueId {
        let parts = memref::AllocaOpParts { dynamic_sizes: Vec::new(), symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: ty };
        self.rw.put(memref::AllocaOp::default(), memref::AllocaOp::state(parts, Vec::new(), None))
    }

    /// upstream's `loadStoreFromTransfer`: the tile loaded from the memory of transfer read
    /// `xfer` / stored (`tile`) to that of transfer write `xfer`, where it reads / writes a
    /// contiguous in-bounds minor-identity block (`None`: it does not)
    fn from_transfer(&mut self, xfer: OpId, packed: bool, tile: Option<ValueId>) -> Option<ValueId> {
        let ssa = self.rw.ssa();
        let (base, indices, vec_ty, map, in_bounds, masked) = if let Some(r) = ssa.get::<vector::TransferReadOp<'a>>(xfer) {
            if tile.is_some() {
                return None;
            }
            (ssa.operand(xfer, 0), ssa.operand_group(xfer, 1).to_vec(), ssa.value_type(ssa.results(xfer)[0]).clone(), r.permutation_map.clone(), r.in_bounds.clone(), !ssa.operand_group(xfer, 3).is_empty())
        } else if let Some(w) = ssa.get::<vector::TransferWriteOp<'a>>(xfer) {
            let t = tile?;
            let vt = ssa.value_type(ssa.operand(xfer, 0)).clone();
            let vs = shape(&vt);
            if packed || vs.len() != 2 || !format!("{}", ssa.value_type(t)).contains(&format!("<{}x{}x", vs[0], vs[1])) {
                return None;
            }
            (ssa.operand(xfer, 1), ssa.operand_group(xfer, 2).to_vec(), vt, w.permutation_map.clone(), w.in_bounds.clone(), !ssa.operand_group(xfer, 3).is_empty())
        } else {
            return None;
        };
        let _ = masked;
        let Attribute::Array(ib) = &in_bounds else { return None };
        if ib.iter().any(|b| !matches!(b, Attribute::Bool(true))) {
            return None;
        }
        let map = AffineMap::try_from(&map).ok()?;
        let k = map.results.len() as u32;
        if map.dims < k || map.results.iter().enumerate().any(|(i, e)| dim_of(e) != Some(map.dims - k + i as u32)) {
            return None;
        }
        let Type::Shaped(mem) = ssa.value_type(base).clone() else { return None };
        if mem.kind != ShapedKind::MemRef {
            return None;
        }
        let mem_shape = mem.dims()?;
        let mem_rank = mem_shape.len();
        if mem_rank < 2 || !trailing_contiguous(&mem, if packed { 2 } else { 1 }) {
            return None;
        }
        let vs = shape(&vec_ty);
        let (mlast, vlast) = (*mem_shape.last()?, *vs.last()?);
        if mlast == Dim::DYNAMIC || mlast < vlast {
            return None;
        }
        if packed {
            let (m2, v2) = (mem_shape[mem_rank - 2], vs[vs.len() - 2]);
            if mlast != vlast || m2 == Dim::DYNAMIC || m2 < v2 {
                return None;
            }
        }
        if mem_rank < vs.len() {
            return None;
        }
        self.rw.set_before(xfer);
        let mut sub_shape = vec![1i64; mem_rank - vs.len()];
        sub_shape.extend(&vs);
        let offsets: Vec<Ofr> = indices.iter().map(|v| const_index(self.rw.ssa(), *v).map_or(Ofr::V(*v), Ofr::C)).collect();
        let sizes: Vec<Ofr> = sub_shape.iter().map(|s| Ofr::C(*s)).collect();
        let strides = vec![Ofr::C(1); mem_rank];
        let sub_ty = ofr_subview_type(&mem, &offsets, &sizes, &strides, &[])?;
        let mut src = subview(self.rw, base, &[offsets, sizes, strides], sub_ty);
        if packed {
            src = self.collapse_last(src);
        }
        let rows = vs[0];
        let cols: i64 = vs[1..].iter().product();
        match tile {
            None => Some(self.tile_load(src, rows, cols, vec_ty.element_type())),
            Some(t) => {
                self.tile_store(src, t);
                Some(t)
            }
        }
    }

    /// upstream's `loadTile`
    fn load_tile(&mut self, v: ValueId) -> ValueId {
        let vt = self.ty(v);
        let vs = shape(&vt);
        let packed = vs.len() == 3;
        if let Some(read) = self.rw.ssa().defining_op(v).filter(|d| self.rw.ssa().is::<vector::TransferReadOp<'a>>(*d)) {
            let at = self.rw.insertion();
            let t = self.from_transfer(read, packed, None);
            if let Some(at) = at {
                self.rw.set_insertion(at);
            }
            if let Some(t) = t {
                return t;
            }
        }
        let elem = vt.element_type().clone();
        let mut buf = self.alloca(memref_of(&vs, &elem));
        let zero = self.index(0);
        let buf_ty = self.ty(buf);
        let parts = vector::TransferWriteOpParts { value_to_store: v, base: buf, indices: vec![zero; vs.len()], mask: Vec::new(), value_to_store_ty: vt.clone(), base_ty: buf_ty, indices_ty: Type::Index, mask_ty: Vec::new(), result: Vec::new() };
        let props = vector::TransferWriteOp { permutation_map: (&AffineMap { dims: vs.len() as u32, syms: 0, results: (0..vs.len() as u32).map(AffineExpr::Dim).collect() }).into(), in_bounds: Attribute::Array(vec![Attribute::Bool(false); vs.len()]) };
        self.rw.create(props, vector::TransferWriteOp::state(parts, Vec::new(), None));
        if packed {
            buf = self.collapse_last(buf);
        }
        let cols: i64 = vs[1..].iter().product();
        self.tile_load(buf, vs[0], cols, &elem)
    }

    /// upstream's `storeTile`: the tile read back as a vector through a stack buffer
    fn store_tile(&mut self, tile: ValueId, rows: i64, cols: i64, elem: &Type<'a>) -> ValueId {
        let buf = self.alloca(memref_of(&[rows, cols], elem));
        self.tile_store(buf, tile);
        let zero = self.index(0);
        let buf_ty = self.ty(buf);
        let vt = Type::vector(&[rows, cols], &[], elem.clone());
        let pad = self.rw.put(ub::PoisonOp::default(), ub::PoisonOp::state(ub::PoisonOpParts { result: elem.clone() }, Vec::new(), None));
        let parts = vector::TransferReadOpParts { base: buf, indices: vec![zero, zero], padding: pad, mask: Vec::new(), base_ty: buf_ty, indices_ty: Type::Index, padding_ty: elem.clone(), mask_ty: Vec::new(), vector: vt };
        let props = vector::TransferReadOp { permutation_map: (&AffineMap { dims: 2, syms: 0, results: vec![AffineExpr::Dim(0), AffineExpr::Dim(1)] }).into(), in_bounds: Attribute::Array(vec![Attribute::Bool(false); 2]) };
        self.rw.put(props, vector::TransferReadOp::state(parts, Vec::new(), None))
    }
}

/// upstream's `ContractionToAMX`
pub struct ContractionToAmx;

impl<'a, O: VectorToAmxRegistry<'a>> Pattern<'a, O> for ContractionToAmx {
    const NAME: &'static str = "ContractionToAMX";

    fn matches(op: &O) -> bool {
        Contains::<vector::ContractionOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(c) = rw.ssa().get::<vector::ContractionOp<'a>>(op) else { return false };
        if c.kind.as_ref().is_some_and(|k| !format!("{k}").contains("add")) {
            return false;
        }
        let Attribute::Array(ms) = &c.indexing_maps else { return false };
        let Some(maps) = ms.iter().map(|m| AffineMap::try_from(m).ok()).collect::<Option<Vec<_>>>() else { return false };
        let Some(red) = reductions(&c.iterator_types) else { return false };
        let (lhs, rhs, acc) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1), rw.ssa().operand(op, 2));
        let (lt, rt, at) = (rw.ssa().value_type(lhs).clone(), rw.ssa().value_type(rhs).clone(), rw.ssa().value_type(acc).clone());
        if !matches!(&at, Type::Shaped(s) if s.kind == ShapedKind::Vector) || !valid_types(&lt, &rt, &at) || !vnni_layout(&maps, &red, &lt, &rt, &at) {
            return false;
        }
        rw.set_before(op);
        let mut b = B { rw };
        let lt_ = b.load_tile(lhs);
        let rt_ = b.load_tile(rhs);
        let acc_t = b.load_tile(acc);
        let (lhs_ty, rhs_ty, res) = (b.ty(lt_), b.ty(rt_), b.ty(acc_t));
        let float = matches!(at.element_type(), Type::Float(_));
        let mul = if float {
            b.rw.put(x86::TileMulFOp::default(), x86::TileMulFOp::state(x86::TileMulFOpParts { lhs: lt_, rhs: rt_, acc: acc_t, lhs_ty, rhs_ty, res }, Vec::new(), None))
        } else {
            b.rw.put(x86::TileMulIOp::default(), x86::TileMulIOp::state(x86::TileMulIOpParts { lhs: lt_, rhs: rt_, acc: acc_t, lhs_ty, rhs_ty, res }, Vec::new(), None))
        };
        let result = b.rw.ssa().results(op)[0];
        let uses = b.rw.ssa().uses(result).to_vec();
        if let [u] = uses[..]
            && b.rw.ssa().is::<vector::TransferWriteOp<'a>>(u.op)
        {
            let at_ = b.rw.insertion();
            if b.from_transfer(u.op, false, Some(mul)).is_some() {
                b.rw.erase_op(u.op);
                b.rw.erase_op(op);
                return true;
            }
            if let Some(at_) = at_ {
                b.rw.set_insertion(at_);
            }
        }
        let s = shape(&at);
        let elem = at.element_type().clone();
        let v = b.store_tile(mul, s[0], s[1], &elem);
        rw.replace_op(op, &[v]);
        true
    }
}

/// `convert-vector-to-amx`
pub struct ConvertVectorToAmx;

impl<'a, O: VectorToAmxRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertVectorToAmx {
    const NAME: &'static str = "convert-vector-to-amx";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (ContractionToAmx, ())> = Selection::all();
        apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default()).map_err(|_| Error(String::from("convert-vector-to-amx did not converge")))?;
        Ok(())
    }
}
