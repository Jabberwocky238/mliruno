//! `ArmSmeVectorLegalization`：比一个 SME 瓦片大的可伸缩二维向量拆成多个瓦片（MLIR 的 `-arm-sme-vector-legalization`，
//! `VectorLegalization.cpp` 的 1:N 类型转换部分）。
//!
//! - 要拆的类型：二维、两维都可伸缩、元素是 SME 支持的整数 / 浮点，两维都是瓦片边长（128 / 元素位宽）的倍数；拆成
//!   行优先的若干 `vector<[m]x[m]xT>`。
//! - 改写（同上游各 pattern）：函数参数与返回值、`func.return`；`arith.constant` 的 splat 每个瓦片一份；
//!   `vector.outerproduct`（可在 `vector.mask` 里，掩码须是 `vector.create_mask`）按瓦片取左右的 `scalable.extract`；
//!   `vector.transfer_read` 按瓦片偏移下标（`vscale` 倍数）、各取对应的 `create_mask`；`vector.transfer_write` 写 memref
//!   且不转置、掩码各维不超过 16 时改成按行的存循环（`scf.for` 里逐行 `vector.extract` + 一维 `transfer_write`），否则
//!   按瓦片拆成多个写。
//! - 函数里有用到要拆类型、而这里不会改写的 op（如 `scf.for` 的迭代参数）时，整个函数不动。
//! - 上游预处理的几条（转置挪到内存、经 ZA 转置存、列读改循环、取 SME 式掩码的折叠）尚未移植。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, Dim, FloatKind, FunctionType, IdMap, IntoStatic, OpId, ShapedType, Str, Type, ValueId, VectorType};
use mlirformat::dialects::{arith, func, scf, vector};
use mlirformat::{At, Exec, SsaCfg};

use crate::behaviors::Behaviors;
use crate::{Pass, PassCx, PassError, Rewriter};

/// arm-sme-vector-legalization
pub struct ArmSmeVectorLegalization {
    behaviors: Behaviors,
}

impl Default for ArmSmeVectorLegalization {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl ArmSmeVectorLegalization {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for ArmSmeVectorLegalization {
    fn name(&self) -> &str {
        "arm-sme-vector-legalization"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).get::<func::FuncOp>().is_some()).collect();
        for f in funcs {
            if convertible(ssa, f) {
                legalize(cx, &self.behaviors, ssa, f);
            }
        }
        Ok(())
    }
}

/// 要拆的类型：（瓦片类型, 瓦片边长（基数）, 行, 列（基数））
#[derive(Clone)]
struct Split {
    tile: Type<'static>,
    m: i64,
    rows: i64,
    cols: i64,
}

impl Split {
    fn of(t: &Type<'_>) -> Option<Self> {
        let v = VectorType::try_from(t).ok()?;
        let shape = v.shape()?;
        let [Dim::Scalable(r), Dim::Scalable(c)] = shape[..] else { return None };
        let elem = t.element_type();
        let bits: i64 = match elem {
            Type::Integer { width, .. } if matches!(width, 8 | 16 | 32 | 64 | 128) => i64::from(*width),
            Type::Float(FloatKind::F16 | FloatKind::BF16) => 16,
            Type::Float(FloatKind::F32) => 32,
            Type::Float(FloatKind::F64) => 64,
            _ => return None,
        };
        let m = 128 / bits;
        // 正好一个瓦片的已经合法（类型转换得到的就是它自己）
        if r % m != 0 || c % m != 0 || (r == m && c == m) {
            return None;
        }
        Some(Self { tile: Type::vector(&[m, m], &[true, true], elem.clone().into_static()), m, rows: r, cols: c })
    }

    fn count(&self) -> usize {
        ((self.rows / self.m) * (self.cols / self.m)) as usize
    }

    /// 各瓦片左上角（基数，乘 vscale 才是实际偏移），行优先；`transposed` 时交换行列
    fn tiles(&self, transposed: bool) -> Vec<(i64, i64)> {
        let mut out = Vec::new();
        let mut r = 0;
        while r < self.rows {
            let mut c = 0;
            while c < self.cols {
                out.push(if transposed { (c, r) } else { (r, c) });
                c += self.m;
            }
            r += self.m;
        }
        out
    }
}

/// 一维瓦片切片类型 `vector<[m]xT>`
fn slice_type(s: &Split) -> Type<'static> {
    Type::vector(&[s.m], &[true], s.tile.element_type().clone())
}

/// 值 `v` 要拆
fn illegal(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    Split::of(ssa.value(v).ty()).is_some()
}

/// 掩码可用：没有，或由 `vector.create_mask` 来
fn mask_ok(ssa: &SsaCfg<'_>, mask: Option<ValueId>) -> bool {
    mask.is_none_or(|m| ssa.value(m).defining::<vector::CreateMaskOp>().is_some())
}

/// 置换映射（每个结果是一维、各不相同、个数等于维数）及它是否恒等
fn permutation(a: &Attribute<'_>) -> Option<bool> {
    let m = AffineMap::try_from(a).ok()?;
    if m.results.len() != m.dims as usize {
        return None;
    }
    let mut seen = vec![false; m.dims as usize];
    let mut identity = true;
    for (i, e) in m.results.iter().enumerate() {
        let AffineExpr::Dim(d) = e else { return None };
        let d = *d as usize;
        if seen[d] {
            return None;
        }
        seen[d] = true;
        identity &= d == i;
    }
    Some(identity)
}

/// 函数里用到要拆类型的 op 都会改写
fn convertible(ssa: &SsaCfg<'_>, f: OpId) -> bool {
    let ops: Vec<OpId> = ssa.op(f).preorder().skip(1).collect();
    let mut any = false;
    for o in ops {
        let op = ssa.op(o);
        let touches = op.operands().iter().chain(op.results()).any(|&v| illegal(ssa, v));
        if !touches {
            // 嵌套 region 的块参数（scf.for 迭代参数等）
            let blocks = op.regions().iter().flat_map(|&r| ssa.region(r).blocks().to_vec()).collect::<Vec<_>>();
            if blocks.iter().any(|&b| ssa.block(b).args().iter().any(|&a| illegal(ssa, a))) {
                return false;
            }
            continue;
        }
        any = true;
        let ok = if let Some(c) = op.get::<arith::Constant>() {
            matches!(&c.value, Attribute::Builtin { name, body, .. } if name == "dense" && !body.contains('['))
        } else if let Some(p) = op.get::<vector::OuterProductOp>() {
            let masked = op.parent_op().and_then(|m| ssa.op(m).get::<vector::MaskOp>());
            illegal(ssa, op.result(0)) && mask_ok(ssa, masked.map(|m| m.mask)) && p.acc.iter().all(|&a| illegal(ssa, a))
        } else if let Some(m) = op.get::<vector::MaskOp>() {
            // 包着外积的 `vector.mask`
            ssa.region(m.mask_region).blocks().first().and_then(|&b| ssa.block(b).first_op()).is_some_and(|i| ssa.op(i).is::<vector::OuterProductOp>()) && mask_ok(ssa, Some(m.mask))
        } else if op.is::<vector::YieldOp>() {
            op.parent_op().is_some_and(|p| ssa.op(p).is::<vector::MaskOp>())
        } else if let Some(r) = op.get::<vector::TransferReadOp>() {
            mask_ok(ssa, r.mask.first().copied()) && permutation(&r.permutation_map).is_some()
        } else if let Some(w) = op.get::<vector::TransferWriteOp>() {
            mask_ok(ssa, w.mask.first().copied()) && permutation(&w.permutation_map).is_some() && illegal(ssa, w.value_to_store) && !illegal(ssa, w.base)
        } else {
            op.is::<func::Return>()
        };
        if !ok {
            return false;
        }
    }
    let entry_args = ssa.op(f).get::<func::FuncOp>().and_then(|fo| ssa.region(fo.body).blocks().first().map(|&b| ssa.block(b).args().to_vec())).unwrap_or_default();
    any || entry_args.iter().any(|&a| illegal(ssa, a))
}

/// 改写一个函数
fn legalize(cx: PassCx<'_>, behaviors: &Behaviors, ssa: &mut SsaCfg<'_>, f: OpId) {
    let Some(fo) = ssa.op(f).get::<func::FuncOp>() else { return };
    let Some(&entry) = ssa.region(fo.body).blocks().first() else { return };
    let mut map: IdMap<ValueId, Vec<ValueId>> = IdMap::default();
    // 1. 入口块参数：要拆的后面插 N 个瓦片参数
    let args = ssa.block(entry).args().to_vec();
    let mut old_args = Vec::new();
    for (i, &a) in args.iter().enumerate().rev() {
        let Some(s) = Split::of(ssa.value(a).ty()) else { continue };
        let tiles: Vec<ValueId> = (0..s.count()).map(|k| ssa.block_mut(entry).insert_arg(i + 1 + k, s.tile.clone(), None)).collect();
        map.insert(a, tiles);
        old_args.push(i);
    }
    // 2. 逐个改写
    let ops: Vec<OpId> = ssa.op(f).preorder().skip(1).collect();
    let mut dead = Vec::new();
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
    for o in ops {
        if !rw.ssa().op(o).exists() {
            continue;
        }
        if rewrite(&mut rw, o, &mut map) {
            dead.push(o);
        }
    }
    drop(rw);
    // 3. 删掉被改写的 op（后的先删）、旧参数，更新函数类型
    for &o in dead.iter().rev() {
        if ssa.op(o).exists() {
            ssa.op_mut(o).erase();
        }
    }
    for i in old_args {
        ssa.block_mut(entry).erase_arg(i);
    }
    let inputs: Vec<Type<'static>> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone().into_static()).collect();
    let Some(mut fo) = ssa.op(f).get::<func::FuncOp>() else { return };
    let Type::Function(ft) = &fo.function_type else { return };
    let mut results = Vec::new();
    for r in &ft.results {
        match Split::of(r) {
            Some(s) => results.extend(vec![s.tile.clone(); s.count()]),
            None => results.push(r.clone().into_static()),
        }
    }
    fo.function_type = Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results }));
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), behaviors);
    rw.update(f, &fo);
}

/// 在 `before` 前插 op 的小工具
struct At2<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    before: OpId,
    vscale: Option<ValueId>,
}

impl At2<'_, '_, '_> {
    fn index(&mut self, k: i64) -> ValueId {
        let c = arith::Constant { value: Attribute::Int { lit: Str::Owned(alloc::format!("{k}")), ty: Some(Type::Index) }, result: Type::Index, ..Default::default() };
        self.rw.create_value(&c, self.before)
    }

    fn vscale(&mut self) -> ValueId {
        if let Some(v) = self.vscale {
            return v;
        }
        let v = self.rw.create_value(&vector::VectorScaleOp { res: Type::Index, ..Default::default() }, self.before);
        self.vscale = Some(v);
        v
    }

    /// `k * vscale`
    fn scaled(&mut self, k: i64) -> ValueId {
        let c = self.index(k);
        let vs = self.vscale();
        self.rw.create_value(&arith::MulI { lhs: c, rhs: vs, result: Type::Index, ..Default::default() }, self.before)
    }

    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.rw.create_value(&arith::AddI { lhs: a, rhs: b, result: Type::Index, ..Default::default() }, self.before)
    }

    /// 下标各加 `k * vscale`（MLIR `addConstantScalableOffset`）
    fn offset(&mut self, idx: &[ValueId], ks: &[i64]) -> Vec<ValueId> {
        idx.iter().zip(ks).map(|(&i, &k)| {
            let o = self.scaled(k);
            self.add(i, o)
        }).collect()
    }

    /// 瓦片 `(row, col)` 的掩码（MLIR `extractSMEMask`）
    fn tile_mask(&mut self, mask: Option<ValueId>, s: &Split, row: i64, col: i64) -> Option<ValueId> {
        let m = mask?;
        let cm = self.rw.ssa().value(m).defining::<vector::CreateMaskOp>()?;
        let dims = self.offset(&cm.mask_dim_sizes, &[-row, -col]);
        let ty = Type::vector(&[s.m, s.m], &[true, true], Type::I1);
        Some(self.rw.create_value(&vector::CreateMaskOp { mask_dim_sizes: dims, result: ty, ..Default::default() }, self.before))
    }
}

/// 改写 `o`（结果记进 `map`）；改写了、原 op 要删时为真
fn rewrite(rw: &mut Rewriter<'_, '_>, o: OpId, map: &mut IdMap<ValueId, Vec<ValueId>>) -> bool {
    let ssa = rw.ssa();
    if let Some(c) = ssa.op(o).get::<arith::Constant>() {
        let r = ssa.op(o).result(0);
        let Some(s) = Split::of(&c.result) else { return false };
        let value = match &c.value {
            Attribute::Builtin { name, body, .. } => Attribute::Builtin { name: name.clone(), body: body.clone(), ty: Some(s.tile.clone()) },
            _ => return false,
        };
        let t = rw.create_value(&arith::Constant { value, result: s.tile.clone(), ..Default::default() }, o);
        map.insert(r, vec![t; s.count()]);
        return true;
    }
    if let Some(m) = ssa.op(o).get::<vector::MaskOp>() {
        let Some(&b) = ssa.region(m.mask_region).blocks().first() else { return false };
        let Some(inner) = ssa.block(b).first_op() else { return false };
        let Some(p) = ssa.op(inner).get::<vector::OuterProductOp>() else { return false };
        let r = ssa.op(o).result(0);
        return outer(rw, o, &p, Some(m.mask), r, map);
    }
    if let Some(p) = ssa.op(o).get::<vector::OuterProductOp>() {
        if ssa.op(o).parent_op().is_some_and(|q| ssa.op(q).is::<vector::MaskOp>()) {
            return false;
        }
        let r = ssa.op(o).result(0);
        return outer(rw, o, &p, None, r, map);
    }
    if let Some(r) = ssa.op(o).get::<vector::TransferReadOp>() {
        let Some(s) = Split::of(&r.vector) else { return false };
        let Some(identity) = permutation(&r.permutation_map) else { return false };
        let res = ssa.op(o).result(0);
        let mut at = At2 { rw, before: o, vscale: None };
        let mut tiles = Vec::new();
        for (row, col) in s.tiles(!identity) {
            let mask = at.tile_mask(r.mask.first().copied(), &s, row, col);
            let indices = at.offset(&r.indices, &[row, col]);
            let t = vector::TransferReadOp { indices, mask: mask.into_iter().collect(), vector: s.tile.clone(), ..r.clone() };
            tiles.push(at.rw.create_value(&t, o));
        }
        map.insert(res, tiles);
        return true;
    }
    if let Some(w) = ssa.op(o).get::<vector::TransferWriteOp>() {
        let Some(tiles) = map.get(&w.value_to_store).cloned() else { return false };
        let Some(s) = Split::of(ssa.value(w.value_to_store).ty()) else { return false };
        let Some(identity) = permutation(&w.permutation_map) else { return false };
        let mask = w.mask.first().copied();
        let small_mask = mask.is_none() || (s.rows <= 16 && s.cols <= 16);
        if w.result.is_empty() && identity && small_mask {
            store_loop(rw, o, &w, &s, &tiles);
            return true;
        }
        let mut at = At2 { rw, before: o, vscale: None };
        let mut dest = w.base;
        for ((row, col), &t) in s.tiles(!identity).iter().zip(&tiles) {
            let m = at.tile_mask(mask, &s, *row, *col);
            let indices = at.offset(&w.indices, &[*row, *col]);
            let nw = vector::TransferWriteOp { value_to_store: t, base: dest, indices, mask: m.into_iter().collect(), ..w.clone() };
            let n = at.rw.create(&nw, o);
            if !w.result.is_empty() {
                dest = at.rw.ssa().op(n).result(0);
            }
        }
        if !w.result.is_empty() {
            // 张量语义：最后一次写的结果顶替原结果（原 op 由 replace 删掉）
            rw.replace(o, &[dest]);
            return false;
        }
        return true;
    }
    if let Some(ret) = ssa.op(o).get::<func::Return>() {
        if !ret.operands.iter().any(|v| map.contains_key(v)) {
            return false;
        }
        let operands: Vec<ValueId> = ret.operands.iter().flat_map(|v| map.get(v).cloned().unwrap_or_else(|| vec![*v])).collect();
        rw.create(&func::Return { operands, ..Default::default() }, o);
        return true;
    }
    false
}

/// 外积按瓦片拆（MLIR `LegalizeVectorOuterProductOpsByDecomposition`）；`root` 是外积本身或包着它的 `vector.mask`
fn outer(rw: &mut Rewriter<'_, '_>, root: OpId, p: &vector::OuterProductOp, mask: Option<ValueId>, res: ValueId, map: &mut IdMap<ValueId, Vec<ValueId>>) -> bool {
    let Some(s) = Split::of(&p.result) else { return false };
    let acc: Vec<ValueId> = p.acc.first().and_then(|a| map.get(a).cloned()).unwrap_or_default();
    let slice = slice_type(&s);
    let mut at = At2 { rw, before: root, vscale: None };
    let mut tiles = Vec::new();
    for (k, (row, col)) in s.tiles(false).into_iter().enumerate() {
        let m = at.tile_mask(mask, &s, row, col);
        let pos = |x: i64| Attribute::Int { lit: Str::Owned(alloc::format!("{x}")), ty: Some(Type::int(64)) };
        let lhs = at.rw.create_value(&vector::ScalableExtractOp { source: p.lhs, pos: pos(row), result: slice.clone(), ..Default::default() }, root);
        let rhs = at.rw.create_value(&vector::ScalableExtractOp { source: p.rhs, pos: pos(col), result: slice.clone(), ..Default::default() }, root);
        let op = vector::OuterProductOp { lhs, rhs, acc: acc.get(k).copied().into_iter().collect(), kind: p.kind.clone(), result: s.tile.clone(), ..Default::default() };
        let inner = at.rw.create(&op, root);
        let v = at.rw.ssa().op(inner).result(0);
        let v = match m {
            None => v,
            Some(mask) => {
                let mo = at.rw.create(&vector::MaskOp { mask, results: vec![s.tile.clone()], ..Default::default() }, inner);
                let b = at.rw.add_block(at.rw.ssa().op(mo).region(0));
                let y = at.rw.create_at(&vector::YieldOp { operands: vec![v], ..Default::default() }, At::End(b));
                at.rw.move_before(inner, y);
                at.rw.ssa().op(mo).result(0)
            }
        };
        tiles.push(v);
    }
    map.insert(res, tiles);
    true
}

/// 多瓦片写 memref 改成按行的存循环（MLIR `LegalizeMultiTileTransferWriteAsStoreLoop`）
fn store_loop(rw: &mut Rewriter<'_, '_>, o: OpId, w: &vector::TransferWriteOp, s: &Split, tiles: &[ValueId]) {
    let mut at = At2 { rw, before: o, vscale: None };
    let lb = at.index(0);
    let ub = at.scaled(s.m);
    let step = at.index(1);
    let lp = at.rw.create(&scf::For { lower_bound: lb, upper_bound: ub, step, ..Default::default() }, o);
    let body = at.rw.add_block(at.rw.ssa().op(lp).region(0));
    let i = at.rw.add_arg(body, Type::Index);
    let y = at.rw.create_at(&scf::YieldOp::default(), At::End(body));
    let mask = w.mask.first().copied();
    let slice_mask_ty = Type::vector(&[s.m], &[true], Type::I1);
    let map1 = AffineMap::try_from(&w.permutation_map).ok().map(|m| AffineMap { dims: m.dims, syms: m.syms, results: m.results[1..].to_vec() });
    let in_bounds = match &w.in_bounds {
        Attribute::Array(xs) => Attribute::Array(xs[1..].to_vec()),
        a => a.clone(),
    };
    let mut at = At2 { rw: at.rw, before: y, vscale: at.vscale };
    for ((row, col), &t) in s.tiles(false).iter().zip(tiles) {
        let tile_row = at.scaled(*row);
        let tile_col = at.scaled(*col);
        let slice_idx = at.add(tile_row, i);
        let store_row = at.add(slice_idx, w.indices[0]);
        let store_col = at.add(tile_col, w.indices[1]);
        let slice_mask = mask.map(|m| {
            let mty = at.rw.ssa().value(m).ty().clone().into_static();
            let row_ty = Type::vector(&mty.dims().map_or(vec![], |d| d[1..].to_vec()), &[true], Type::I1);
            let e = vector::ExtractOp { source: m, dynamic_position: vec![slice_idx], static_position: Attribute::dense_i64(&[Dim::DYNAMIC]), result: row_ty.clone(), ..Default::default() };
            let sm = at.rw.create_value(&e, y);
            if row_ty == slice_mask_ty {
                sm
            } else {
                let pos = Attribute::Int { lit: Str::Owned(alloc::format!("{col}")), ty: Some(Type::int(64)) };
                at.rw.create_value(&vector::ScalableExtractOp { source: sm, pos, result: slice_mask_ty.clone(), ..Default::default() }, y)
            }
        });
        let row_ty = slice_type(s);
        let e = vector::ExtractOp { source: t, dynamic_position: vec![i], static_position: Attribute::dense_i64(&[Dim::DYNAMIC]), result: row_ty, ..Default::default() };
        let slice = at.rw.create_value(&e, y);
        let nw = vector::TransferWriteOp {
            value_to_store: slice,
            base: w.base,
            indices: vec![store_row, store_col],
            mask: slice_mask.into_iter().collect(),
            permutation_map: map1.as_ref().map_or_else(|| w.permutation_map.clone(), Attribute::from),
            in_bounds: in_bounds.clone(),
            result: Vec::new(),
            ..Default::default()
        };
        at.rw.create(&nw, y);
    }
}
