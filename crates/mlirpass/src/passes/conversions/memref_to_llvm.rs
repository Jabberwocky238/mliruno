//! `MemRefToLlvm`：memref 方言 → llvm 方言（对应 MLIR 的 `-finalize-memref-to-llvm`）。
//!
//! 有秩 memref 换成描述符 `!llvm.struct<(ptr, ptr, iN, array<R x iN>, array<R x iN>)>`（[`LlvmTypes::descriptor`]）：
//! 分配的指针、对齐的指针、偏移、各维大小、各维步长。类型里静态已知的大小 / 步长 / 偏移直接用常量，其余从描述符取。
//!
//! - `alloca` → `llvm.alloca`；`alloc` → `malloc`（给了对齐时多分配对齐字节数再向上对齐），`dealloc` → `free`；
//!   只支持恒等布局。元素字节数用 `getelementptr null[n]` 再 `ptrtoint` 求（不依赖数据布局）。
//! - `load` / `store` / `prefetch` / `atomic_rmw`：地址 = `getelementptr 对齐指针[偏移 + Σ 下标 × 步长]`。
//! - `dim`、`rank`、`extract_aligned_pointer_as_index`、`extract_strided_metadata`、`reinterpret_cast`、
//!   `cast` / `memory_space_cast`（描述符不变）、`assume_alignment`（`llvm.intr.assume` 带 `align`）。
//! - `copy`：两边都连续时 `llvm.intr.memcpy`。
//! - `global` → `llvm.mlir.global`（嵌套 `!llvm.array`；私有为 `private` 链接），`get_global` → `llvm.mlir.addressof`。
//!
//! - `view`、`reshape`（形状 memref 静态）、`transpose`、`alloca_scope`（stacksave / stackrestore）、
//!   `generic_atomic_rmw`（cmpxchg 循环）、`distinct_objects`（separate_storage 假设）同 MLIR 各自的 lowering；
//!   `copy` 不连续时经无秩描述符调 `memrefCopy`。
//!
//! 不转（留下报错，同 MLIR）：`realloc`、`dma_*`、非恒等的仿射布局、无秩 memref，以及需先展开的
//! `subview` / `expand_shape` / `collapse_shape`（`expand-strided-metadata`）。
//!
//! 任务拆分：每个函数一个任务，经 `exec` 并行（[`Split::run_with`]）；各任务交回用到的 `malloc` / `free`，
//! 外层合并后统一往模块里加声明；模块级的 `memref.global` 在外层原地转。

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, Extended, IntoStatic, OpId, ShapedKind, Str, Type, ValueId};
use mlirformat::dialects::{llvm, memref};
use mlirformat::{At, Exec, SsaCfg};

use super::func_to_llvm::position;
use super::{Build, LlvmTypes, Split};
use crate::{Pass, PassCx, PassError};

/// memref → llvm
#[derive(Debug, Default, Clone, Copy)]
pub struct MemRefToLlvm {
    types: LlvmTypes,
}

impl MemRefToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self { types }
    }
}

/// 用到的运行时函数（`malloc` / `free`）
type Needed = BTreeSet<&'static str>;

impl Pass for MemRefToLlvm {
    fn name(&self) -> &str {
        "finalize-memref-to-llvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        let needed = Split::run_with(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId], kids: Vec<Needed>| {
            let mut need = self.work(cx, ssa, root, skip);
            for k in kids {
                need.extend(k);
            }
            Ok(need)
        })?;
        self.declare(cx, ssa, op, &needed);
        if let Some(o) = Split::ops_within(ssa, op, &[]).into_iter().find(|&o| ssa.name(o).starts_with("memref.")) {
            return Err(PassError::new(name, alloc::format!("`{}` 没能转换", ssa.name(o))));
        }
        Ok(())
    }
}

/// 类型里静态已知的布局：各维大小、步长、偏移（未知为 `None`）与元素类型
struct Layout {
    sizes: Vec<Option<i64>>,
    strides: Vec<Option<i64>>,
    offset: Option<i64>,
    elem: Type<'static>,
    identity: bool,
}

impl Layout {
    fn of(t: &LlvmTypes, ty: &Type<'_>) -> Option<Self> {
        let Type::Shaped(s) = ty else { return None };
        if s.kind != ShapedKind::MemRef {
            return None;
        }
        let known = |n: i64| (n != Dim::DYNAMIC).then_some(n);
        let sizes: Vec<Option<i64>> = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect();
        let (strides, offset, identity) = match s.layout() {
            Some(l) if !l.is_identity_map() => {
                let sl = s.strided()?;
                (sl.strides.iter().map(|&n| known(n)).collect(), known(sl.offset), false)
            }
            _ => {
                // 恒等布局：行主序，某维之后有动态大小则该维步长未知
                let mut st = alloc::vec![None; sizes.len()];
                let mut acc = Some(1i64);
                for i in (0..sizes.len()).rev() {
                    st[i] = acc;
                    acc = match (acc, sizes[i]) {
                        (Some(a), Some(n)) => Some(a * n),
                        _ => None,
                    };
                }
                (st, Some(0), true)
            }
        };
        if matches!(*s.elem, Type::Shaped(_)) {
            return None;
        }
        Some(Self { sizes, strides, offset, elem: t.convert(&s.elem), identity })
    }
}

impl Layout {
    /// 同 MLIR `MemRefCopyOpLowering` 的连续判断：恒等布局，或静态形状、元素数大于 0 且按行主序连续（大小为 1 的维不看步长）
    fn contiguous(&self) -> bool {
        if self.identity {
            return true;
        }
        let Some(sizes) = self.sizes.iter().copied().collect::<Option<Vec<i64>>>() else { return false };
        if sizes.iter().product::<i64>() <= 0 {
            return false;
        }
        let mut expect = 1i64;
        for i in (0..sizes.len()).rev() {
            if sizes[i] != 1 && self.strides[i] != Some(expect) {
                return false;
            }
            expect *= sizes[i];
        }
        true
    }
}

/// 在 `at` 处读写描述符、做 `iN` 运算的小工具
struct Desc<'x, 's, 'a> {
    b: &'x mut Build<'s, 'a>,
    t: LlvmTypes,
    at: At,
}

impl<'x, 's, 'a> Desc<'x, 's, 'a> {
    fn int(&mut self, v: i64) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(res.clone()) }, res, ..Default::default() }, self.at)
    }

    fn get(&mut self, d: ValueId, pos: &[i64], res: Type<'static>) -> ValueId {
        self.b.value(&llvm::ExtractValueOp { container: d, position: position(pos), res, ..Default::default() }, self.at)
    }

    fn set(&mut self, d: ValueId, pos: &[i64], v: ValueId) -> ValueId {
        let res = self.b.ty(d);
        self.b.value(&llvm::InsertValueOp { container: d, value: v, position: position(pos), res, ..Default::default() }, self.at)
    }

    fn add(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::AddOp { lhs, rhs, res, ..Default::default() }, self.at)
    }

    fn mul(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::MulOp { lhs, rhs, res, ..Default::default() }, self.at)
    }

    /// `index` 值转成 `iN`
    fn idx(&mut self, v: ValueId) -> ValueId {
        let ty = self.t.index();
        self.b.cast_to(v, &ty, self.at)
    }

    /// memref 值的描述符
    fn desc(&mut self, m: ValueId) -> Option<(ValueId, Layout)> {
        let ty = self.b.ty(m);
        let lay = Layout::of(&self.t, &ty)?;
        let to = self.t.descriptor(lay.sizes.len());
        Some((self.b.cast_to(m, &to, self.at), lay))
    }

    fn offset(&mut self, d: ValueId, lay: &Layout) -> ValueId {
        match lay.offset {
            Some(o) => self.int(o),
            None => self.get(d, &[2], self.t.index()),
        }
    }

    fn size(&mut self, d: ValueId, lay: &Layout, i: usize) -> ValueId {
        match lay.sizes[i] {
            Some(n) => self.int(n),
            None => self.get(d, &[3, i as i64], self.t.index()),
        }
    }

    fn stride(&mut self, d: ValueId, lay: &Layout, i: usize) -> ValueId {
        match lay.strides[i] {
            Some(n) => self.int(n),
            None => self.get(d, &[4, i as i64], self.t.index()),
        }
    }

    /// `getelementptr base[idx]`（元素类型 `elem`）
    fn gep(&mut self, base: ValueId, idx: ValueId, elem: &Type<'static>) -> ValueId {
        self.b.value(
            &llvm::GEPOp {
                base,
                dynamic_indices: alloc::vec![idx],
                raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from("-2147483648")].into_boxed_slice() },
                elem_type: Attribute::Type(elem.clone()),
                res: self.t.ptr(),
                ..Default::default()
            },
            self.at,
        )
    }

    /// 元素地址，同 MLIR `getStridedElementPtr`：基址 = 对齐指针（偏移非 0 时再 `gep 偏移`，即 `bufferPtr`），
    /// 有下标时再 `gep Σ 下标 × 步长`（步长为 1 不乘）；没有下标就是基址
    fn address(&mut self, d: ValueId, lay: &Layout, indices: &[ValueId]) -> ValueId {
        let elem = lay.elem.clone();
        let mut base = self.get(d, &[1], self.t.ptr());
        if lay.offset != Some(0) {
            let off = self.offset(d, lay);
            base = self.gep(base, off, &elem);
        }
        let mut acc: Option<ValueId> = None;
        for (i, &x) in indices.iter().enumerate() {
            let x = self.idx(x);
            let term = if lay.strides[i] == Some(1) {
                x
            } else {
                let s = self.stride(d, lay, i);
                self.mul(x, s)
            };
            acc = Some(match acc {
                Some(a) => self.add(a, term),
                None => term,
            });
        }
        match acc {
            Some(idx) => self.gep(base, idx, &elem),
            None => base,
        }
    }

    /// 新描述符：分配 / 对齐指针、偏移、各维大小与步长
    fn build(&mut self, rank: usize, allocated: ValueId, aligned: ValueId, offset: ValueId, sizes: &[ValueId], strides: &[ValueId]) -> ValueId {
        let ty = self.t.descriptor(rank);
        let mut d = self.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, self.at);
        d = self.set(d, &[0], allocated);
        d = self.set(d, &[1], aligned);
        d = self.set(d, &[2], offset);
        for (i, &s) in sizes.iter().enumerate() {
            d = self.set(d, &[3, i as i64], s);
        }
        for (i, &s) in strides.iter().enumerate() {
            d = self.set(d, &[4, i as i64], s);
        }
        d
    }

    /// 行主序的各维大小（静态取常量，动态依次取 `dynamic`）与步长，及元素总数（同 MLIR `getMemRefDescriptorSizes`：
    /// 累计步长静态可知时直接建常量，步长为 1 时直接用大小，动态时才乘；溢出用 `poison`）
    fn shape(&mut self, lay: &Layout, dynamic: &[ValueId]) -> (Vec<ValueId>, Vec<ValueId>, ValueId) {
        let mut dyn_it = dynamic.iter();
        let mut sizes = Vec::with_capacity(lay.sizes.len());
        for s in &lay.sizes {
            let v = match s {
                Some(n) => self.int(*n),
                None => {
                    let v = *dyn_it.next().expect("动态大小个数对得上");
                    self.idx(v)
                }
            };
            sizes.push(v);
        }
        let n = sizes.len();
        let mut strides = alloc::vec![None; n];
        let mut stride: Option<i64> = Some(1);
        let mut overflowed = false;
        let mut running = self.int(1);
        for i in (0..n).rev() {
            strides[i] = Some(if overflowed { self.poison() } else { running });
            let use_size = stride == Some(1);
            match lay.sizes[i] {
                None => stride = None,
                Some(sz) => {
                    if let Some(st) = stride {
                        match st.checked_mul(sz) {
                            Some(r) => stride = Some(r),
                            None => overflowed = true,
                        }
                    }
                }
            }
            running = if overflowed {
                self.poison()
            } else if use_size {
                sizes[i]
            } else {
                match stride {
                    None => self.mul(running, sizes[i]),
                    Some(st) => self.int(st),
                }
            };
        }
        (sizes, strides.into_iter().map(|s| s.expect("每维都填了")).collect(), running)
    }

    fn poison(&mut self) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::PoisonOp { res, ..Default::default() }, self.at)
    }

    /// `getelementptr 对齐指针[偏移]`（偏移从描述符取）
    fn base_plus_offset(&mut self, d: ValueId, elem: &Type<'static>) -> ValueId {
        let p = self.get(d, &[1], self.t.ptr());
        let off = self.get(d, &[2], self.t.index());
        self.gep(p, off, elem)
    }

    /// 有秩描述符 → 无秩描述符 `{rank, ptr}`（描述符先存到栈上，同 MLIR `promoteOneMemRefDescriptor`）
    fn unranked(&mut self, d: ValueId, rank: usize) -> ValueId {
        let r = self.int(rank as i64);
        let one = self.int(1);
        let ptr = self.promote(d, one);
        let ty = mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.struct<({}, {})>", self.t.index(), self.t.ptr()));
        let mut u = self.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, self.at);
        u = self.set(u, &[0], r);
        self.set(u, &[1], ptr)
    }

    /// 值存到栈上（`alloca` + `store`），返回地址
    fn promote(&mut self, v: ValueId, one: ValueId) -> ValueId {
        let ty = self.b.ty(v);
        let p = self.b.value(&llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(ty), res: self.t.ptr(), ..Default::default() }, self.at);
        self.b.op(&llvm::StoreOp { value: v, addr: p, ..Default::default() }, self.at);
        p
    }

    /// `n` 个 `elem` 的字节数：`ptrtoint(getelementptr null[n])`
    fn bytes(&mut self, n: ValueId, elem: &Type<'static>) -> ValueId {
        let ptr = self.t.ptr();
        let null = self.b.value(&llvm::ZeroOp { res: ptr, ..Default::default() }, self.at);
        let g = self.gep(null, n, elem);
        let res = self.t.index();
        self.b.value(&llvm::PtrToIntOp { arg: g, res, ..Default::default() }, self.at)
    }
}

impl MemRefToLlvm {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的 memref op，交回用到的运行时函数
    fn work(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Needed {
        let mut need = Needed::new();
        let ops: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.name(o).starts_with("memref.")).collect();
        let mut b = Build::new(ssa, cx.dialects());
        for o in ops {
            if !b.ssa.contains(o) {
                continue;
            }
            let mut d = Desc { b: &mut b, t: self.types, at: At::Before(o) };
            let done = self.one(&mut d, o, &mut need);
            if done == Some(true) {
                b.ssa.erase(o);
            }
        }
        need
    }

    /// 转一个 op：`Some(true)` 已换好、原 op 待删；`Some(false)` 已自己替换掉；`None` 不转
    fn one(&self, d: &mut Desc<'_, '_, '_>, o: OpId, need: &mut Needed) -> Option<bool> {
        let t = self.types;
        if let Some(x) = d.b.ssa.get::<memref::LoadOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let p = d.address(m, &lay, &x.indices);
            let res = lay.elem.clone();
            let v = d.b.value(&llvm::LoadOp { addr: p, res, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::StoreOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let p = d.address(m, &lay, &x.indices);
            let elem = lay.elem.clone();
            let value = d.b.cast_to(x.value, &elem, d.at);
            d.b.op(&llvm::StoreOp { value, addr: p, ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::AllocaOp>(o) {
            let lay = Layout::of(&t, &x.memref)?;
            if !lay.identity {
                return None;
            }
            let (sizes, strides, total) = d.shape(&lay, &x.dynamic_sizes);
            let res = t.ptr();
            let p = d.b.value(&llvm::AllocaOp { array_size: total, alignment: x.alignment.clone(), elem_type: Attribute::Type(lay.elem.clone()), res, ..Default::default() }, d.at);
            let zero = d.int(0);
            let v = d.build(lay.sizes.len(), p, p, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::AllocOp>(o) {
            let lay = Layout::of(&t, &x.memref)?;
            if !lay.identity {
                return None;
            }
            let (sizes, strides, total) = d.shape(&lay, &x.dynamic_sizes);
            let mut bytes = d.bytes(total, &lay.elem);
            let align = x.alignment.as_ref().and_then(|a| match a {
                Attribute::Int { lit, .. } => lit.parse::<i64>().ok(),
                _ => None,
            });
            if let Some(a) = align {
                let extra = d.int(a);
                bytes = d.add(bytes, extra);
            }
            let ptr = t.ptr();
            let call = d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![bytes],
                    callee: Some(Attribute::SymbolRef(alloc::vec![Str::from("malloc")])),
                    op_bundle_sizes: mlircontext::Attribute::dense_i32::<usize>(&[]),
                    result: alloc::vec![ptr.clone()],
                    ..Default::default()
                },
                d.at,
            );
            need.insert("malloc");
            let allocated = d.b.ssa.result(call, 0);
            let aligned = match align {
                Some(a) => {
                    // 同 MLIR `createAligned`：bumped = p + (a - 1)，bumped - bumped urem a
                    let res = t.index();
                    let pi = d.b.value(&llvm::PtrToIntOp { arg: allocated, res: res.clone(), ..Default::default() }, d.at);
                    let alignment = d.int(a);
                    let one = d.int(1);
                    let bump = d.b.value(&llvm::SubOp { lhs: alignment, rhs: one, res: res.clone(), ..Default::default() }, d.at);
                    let bumped = d.add(pi, bump);
                    let m = d.b.value(&llvm::URemOp { lhs: bumped, rhs: alignment, res: res.clone(), ..Default::default() }, d.at);
                    let aligned = d.b.value(&llvm::SubOp { lhs: bumped, rhs: m, res, ..Default::default() }, d.at);
                    d.b.value(&llvm::IntToPtrOp { arg: aligned, res: ptr, ..Default::default() }, d.at)
                }
                None => allocated,
            };
            let zero = d.int(0);
            let v = d.build(lay.sizes.len(), allocated, aligned, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::DeallocOp>(o) {
            let (m, _) = d.desc(x.memref)?;
            let p = d.get(m, &[0], t.ptr());
            d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![p],
                    callee: Some(Attribute::SymbolRef(alloc::vec![Str::from("free")])),
                    op_bundle_sizes: mlircontext::Attribute::dense_i32::<usize>(&[]),
                    ..Default::default()
                },
                d.at,
            );
            need.insert("free");
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::DimOp>(o) {
            let (m, lay) = d.desc(x.source)?;
            let rank = lay.sizes.len();
            let v = match const_index(d.b.ssa, x.index) {
                Some(i) if i < rank => d.size(m, &lay, i),
                // 同 MLIR `MemRefDescriptor::size(pos)`：各维大小存到栈上再按下标取
                _ => {
                    let arr = mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.array<{rank} x {}>", t.index()));
                    let one = d.int(1);
                    let sizes = d.get(m, &[3], arr.clone());
                    let p = d.b.value(&llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(arr.clone()), res: t.ptr(), ..Default::default() }, d.at);
                    d.b.op(&llvm::StoreOp { value: sizes, addr: p, ..Default::default() }, d.at);
                    let idx = d.idx(x.index);
                    let g = d.b.value(
                        &llvm::GEPOp {
                            base: p,
                            dynamic_indices: alloc::vec![idx],
                            raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: alloc::vec![Str::from("0"), Str::from("-2147483648")].into_boxed_slice() },
                            elem_type: Attribute::Type(arr),
                            res: t.ptr(),
                            ..Default::default()
                        },
                        d.at,
                    );
                    d.b.value(&llvm::LoadOp { addr: g, res: t.index(), ..Default::default() }, d.at)
                }
            };
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::RankOp>(o) {
            let lay = Layout::of(&t, &d.b.ty(x.memref))?;
            let v = d.int(lay.sizes.len() as i64);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ExtractAlignedPointerAsIndexOp>(o) {
            let (m, _) = d.desc(x.source)?;
            let p = d.get(m, &[1], t.ptr());
            let res = t.index();
            let v = d.b.value(&llvm::PtrToIntOp { arg: p, res, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ExtractStridedMetadataOp>(o) {
            let (m, lay) = d.desc(x.source)?;
            let allocated = d.get(m, &[0], t.ptr());
            let aligned = d.get(m, &[1], t.ptr());
            let zero = d.int(0);
            let base = d.build(0, allocated, aligned, zero, &[], &[]);
            let mut vs = alloc::vec![base, d.offset(m, &lay)];
            for i in 0..lay.sizes.len() {
                vs.push(d.size(m, &lay, i));
            }
            for i in 0..lay.sizes.len() {
                vs.push(d.stride(m, &lay, i));
            }
            self.finish_all(d, o, &vs);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ReinterpretCastOp>(o) {
            let (m, _) = d.desc(x.source)?;
            let out = Layout::of(&t, &x.result)?;
            let allocated = d.get(m, &[0], t.ptr());
            let aligned = d.get(m, &[1], t.ptr());
            let offset = mixed(d, &x.static_offsets, &x.offsets).into_iter().next()?;
            let sizes = mixed(d, &x.static_sizes, &x.sizes);
            let strides = mixed(d, &x.static_strides, &x.strides);
            let v = d.build(out.sizes.len(), allocated, aligned, offset, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::CastOp>(o) {
            let (m, lay) = d.desc(x.source)?;
            let out = Layout::of(&t, &x.dest)?;
            if out.sizes.len() != lay.sizes.len() {
                return None;
            }
            self.finish(d, o, m);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::MemorySpaceCastOp>(o) {
            let (m, _) = d.desc(x.source)?;
            self.finish(d, o, m);
            return Some(false);
        }
        // 同 MLIR：`llvm.intr.assume(true) ["align"(基址, 对齐)]`，结果就是原 memref
        if let Some(x) = d.b.ssa.get::<memref::AssumeAlignmentOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let ptr = d.address(m, &lay, &[]);
            let cond = d.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from("true"), ty: Some(Type::I1) }, res: Type::I1, ..Default::default() }, d.at);
            let align: i64 = match &x.alignment {
                Attribute::Int { lit, .. } => lit.parse().ok()?,
                _ => return None,
            };
            let align = d.int(align);
            d.b.op(
                &llvm::AssumeOp {
                    cond,
                    op_bundle_operands: alloc::vec![ptr, align],
                    op_bundle_sizes: mlircontext::NamedAttr::of("op_bundle_sizes", mlircontext::Attribute::dense_i32(&[2])).value.expect("一个 dense array"),
                    op_bundle_tags: Some(Attribute::Array(alloc::vec![Attribute::Str { lit: Str::from("align"), ty: None }])),
                    ..Default::default()
                },
                d.at,
            );
            d.b.ssa.replace_op(o, &[x.memref]);
            return Some(false);
        }
        // 同 MLIR `MemRefCopyOpLowering`：两边都连续时 `llvm.intr.memcpy`，否则经无秩描述符调运行时 `memrefCopy`
        if let Some(x) = d.b.ssa.get::<memref::CopyOp>(o) {
            let (s, sl) = d.desc(x.source)?;
            let (g, tl) = d.desc(x.target)?;
            if sl.contiguous() && tl.contiguous() {
                let mut total = d.int(1);
                for i in 0..sl.sizes.len() {
                    let n = d.get(s, &[3, i as i64], t.index());
                    total = d.mul(total, n);
                }
                let one = d.int(1);
                let elem_size = d.bytes(one, &sl.elem);
                let bytes = d.mul(total, elem_size);
                let src = d.base_plus_offset(s, &sl.elem);
                let dst = d.base_plus_offset(g, &tl.elem);
                d.b.op(&llvm::MemcpyOp { dst, src, len: bytes, is_volatile: Attribute::Int { lit: Str::from("false"), ty: Some(Type::I1) }, ..Default::default() }, d.at);
                return Some(true);
            }
            let save = d.b.value(&llvm::StackSaveOp { res: t.ptr(), ..Default::default() }, d.at);
            let src = d.unranked(s, sl.sizes.len());
            let dst = d.unranked(g, tl.sizes.len());
            let one = d.int(1);
            let src = d.promote(src, one);
            let dst = d.promote(dst, one);
            let elem_size = d.bytes(one, &sl.elem);
            d.b.op(
                &llvm::CallOp {
                    callee_operands: alloc::vec![elem_size, src, dst],
                    callee: Some(Attribute::SymbolRef(alloc::vec![Str::from("memrefCopy")])),
                    op_bundle_sizes: mlircontext::Attribute::dense_i32::<usize>(&[]),
                    ..Default::default()
                },
                d.at,
            );
            need.insert("memrefCopy");
            d.b.op(&llvm::StackRestoreOp { ptr: save, ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::PrefetchOp>(o) {
            let (m, lay) = d.desc(x.memref)?;
            let addr = d.address(m, &lay, &x.indices);
            let flag = |a: &Attribute<'_>| -> Attribute<'static> {
                let v = match a {
                    Attribute::Bool(true) => "1",
                    Attribute::Bool(false) => "0",
                    Attribute::Int { lit, .. } => if &**lit == "true" { "1" } else if &**lit == "false" { "0" } else { lit },
                    _ => "0",
                };
                Attribute::Int { lit: Str::from(String::from(v)), ty: Some(Type::int(32)) }
            };
            d.b.op(&llvm::Prefetch { addr, rw: flag(&x.is_write), hint: flag(&x.locality_hint), cache: flag(&x.is_data_cache), ..Default::default() }, d.at);
            return Some(true);
        }
        if let Some(x) = d.b.ssa.get::<memref::GenericAtomicRMWOp>(o) {
            return self.generic_atomic_rmw(d, o, &x);
        }
        if let Some(x) = d.b.ssa.get::<memref::AllocaScopeOp>(o) {
            return Some(alloca_scope(d, o, &x));
        }
        // 同 MLIR：两两 `llvm.intr.assume(true) ["separate_storage"(p, q)]`，结果就是操作数
        if let Some(x) = d.b.ssa.get::<memref::DistinctObjectsOp>(o) {
            if x.operands.len() > 1 {
                let mut ptrs = Vec::with_capacity(x.operands.len());
                for &v in &x.operands {
                    let (m, lay) = d.desc(v)?;
                    ptrs.push(d.address(m, &lay, &[]));
                }
                let cond = d.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from("true"), ty: Some(Type::I1) }, res: Type::I1, ..Default::default() }, d.at);
                for i in 0..ptrs.len() - 1 {
                    for j in i + 1..ptrs.len() {
                        d.b.op(
                            &llvm::AssumeOp {
                                cond,
                                op_bundle_operands: alloc::vec![ptrs[i], ptrs[j]],
                                op_bundle_sizes: mlircontext::NamedAttr::of("op_bundle_sizes", mlircontext::Attribute::dense_i32(&[2])).value.expect("一个 dense array"),
                                op_bundle_tags: Some(Attribute::Array(alloc::vec![Attribute::Str { lit: Str::from("separate_storage"), ty: None }])),
                                ..Default::default()
                            },
                            d.at,
                        );
                    }
                }
            }
            d.b.ssa.replace_op(o, &x.operands);
            return Some(false);
        }
        // 同 MLIR `TransposeOpLowering`：大小、步长按置换重排
        if let Some(x) = d.b.ssa.get::<memref::TransposeOp>(o) {
            let (m, lay) = d.desc(x.in_)?;
            let map = mlircontext::AffineMap::try_from(&x.permutation).ok()?;
            let perm: Vec<usize> = map.results.iter().map(|e| if let mlircontext::AffineExpr::Dim(p) = e { Some(*p as usize) } else { None }).collect::<Option<_>>()?;
            if perm.iter().enumerate().all(|(i, &p)| i == p) {
                self.finish(d, o, m);
                return Some(false);
            }
            let allocated = d.get(m, &[0], t.ptr());
            let aligned = d.get(m, &[1], t.ptr());
            let offset = d.get(m, &[2], t.index());
            let sizes: Vec<ValueId> = perm.iter().map(|&p| d.get(m, &[3, p as i64], t.index())).collect();
            let strides: Vec<ValueId> = perm.iter().map(|&p| d.get(m, &[4, p as i64], t.index())).collect();
            let v = d.build(lay.sizes.len(), allocated, aligned, offset, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `ViewOpLowering`：对齐指针按字节偏移前移，偏移 0，大小静态取常量、动态依次取，步长按行主序
        if let Some(x) = d.b.ssa.get::<memref::ViewOp>(o) {
            let (m, src) = d.desc(x.source)?;
            let out = Layout::of(&t, &x.result)?;
            if out.offset != Some(0) || out.strides.last().is_some_and(|s| *s != Some(1) && *s != Some(0)) {
                return None;
            }
            let allocated = d.get(m, &[0], t.ptr());
            let aligned = d.get(m, &[1], t.ptr());
            let shift = d.idx(x.byte_shift);
            let aligned = d.gep(aligned, shift, &src.elem);
            let zero = d.int(0);
            let rank = out.sizes.len();
            let mut sizes = alloc::vec![zero; rank];
            let mut strides = alloc::vec![zero; rank];
            let mut stride: Option<ValueId> = None;
            let mut next: Option<ValueId> = None;
            let mut dyn_idx = out.sizes.iter().filter(|s| s.is_none()).count();
            for i in (0..rank).rev() {
                let size = match out.sizes[i] {
                    Some(n) => d.int(n),
                    None => {
                        dyn_idx -= 1;
                        d.idx(x.sizes[dyn_idx])
                    }
                };
                let st = match (out.strides[i], next) {
                    (Some(n), _) => d.int(n),
                    (None, Some(nx)) => match stride {
                        Some(r) => d.mul(r, nx),
                        None => nx,
                    },
                    (None, None) => d.int(1),
                };
                sizes[i] = size;
                strides[i] = st;
                stride = Some(st);
                next = Some(size);
            }
            let v = d.build(rank, allocated, aligned, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `MemRefReshapeOpLowering`（形状 memref 静态时）：指针照搬，偏移取常量，大小静态取常量、动态从形状
        // memref 读，步长从内到外累乘
        if let Some(x) = d.b.ssa.get::<memref::ReshapeOp>(o) {
            let (m, _) = d.desc(x.source)?;
            let (sh, shl) = d.desc(x.shape)?;
            let out = Layout::of(&t, &x.result)?;
            if shl.sizes.iter().any(Option::is_none) {
                return None;
            }
            let offset = d.int(out.offset?);
            let allocated = d.get(m, &[0], t.ptr());
            let aligned = d.get(m, &[1], t.ptr());
            let rank = out.sizes.len();
            let mut sizes = alloc::vec![offset; rank];
            let mut strides = alloc::vec![offset; rank];
            let mut stride: Option<ValueId> = None;
            for i in (0..rank).rev() {
                let st = match (out.strides[i], stride) {
                    (Some(n), _) => d.int(n),
                    (None, Some(s)) => s,
                    (None, None) => d.int(1),
                };
                let size = match out.sizes[i] {
                    Some(n) => d.int(n),
                    None => {
                        let k = d.int(i as i64);
                        let p = d.address(sh, &shl, &[k]);
                        let elem = shl.elem.clone();
                        let v = d.b.value(&llvm::LoadOp { addr: p, res: elem, ..Default::default() }, d.at);
                        d.idx(v)
                    }
                };
                sizes[i] = size;
                strides[i] = st;
                stride = Some(d.mul(st, size));
            }
            let v = d.build(rank, allocated, aligned, offset, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::AtomicRMWOp>(o) {
            use llvm::AtomicBinOp as L;
            use memref::AtomicRMWKind as K;
            let bin_op = match x.kind {
                K::addf => L::Fadd,
                K::addi => L::Add,
                K::andi => L::And,
                K::assign => L::Xchg,
                K::maxs => L::Max,
                K::maxu => L::Umax,
                K::mins => L::Min,
                K::minu => L::Umin,
                K::ori => L::Or,
                K::xori => L::Xor,
                K::maximumf => L::Fmaximum,
                K::maxnumf => L::Fmax,
                K::minimumf => L::Fminimum,
                K::minnumf => L::Fmin,
                _ => return None,
            };
            let (m, lay) = d.desc(x.memref)?;
            let ptr = d.address(m, &lay, &x.indices);
            let elem = lay.elem.clone();
            let val = d.b.cast_to(x.value, &elem, d.at);
            let v = d.b.value(&llvm::AtomicRMWOp { ptr, val, bin_op, ordering: llvm::AtomicOrdering::AcqRel, res: elem, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::GetGlobalOp>(o) {
            let lay = Layout::of(&t, &x.result)?;
            let p = d.b.value(&llvm::AddressOfOp { global_name: x.name.clone(), res: t.ptr(), ..Default::default() }, d.at);
            let (sizes, strides, _) = d.shape(&lay, &[]);
            let zero = d.int(0);
            let v = d.build(lay.sizes.len(), p, p, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::GlobalOp>(o) {
            let lay = Layout::of(&t, &x.type_)?;
            let mut global_type = lay.elem.clone();
            for n in lay.sizes.iter().rev() {
                global_type = mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.array<{} x {global_type}>", (*n)?));
            }
            let linkage = if x.sym_visibility.as_deref() == Some("private") { "private" } else { "external" };
            let value = match &x.initial_value {
                None | Some(Attribute::Unit) => None,
                Some(Attribute::Builtin { name, body, ty }) => Some(Attribute::Builtin {
                    name: name.clone().into_static(),
                    body: body.clone().into_static(),
                    ty: ty.as_ref().map(|ty| match ty {
                        Type::Shaped(s) => ty.with_element(t.convert(&s.elem)).into_static(),
                        _ => t.convert(ty),
                    }),
                }),
                Some(a) => Some(a.clone().into_static()),
            };
            d.b.op(
                &llvm::GlobalOp {
                    global_type,
                    constant: x.constant,
                    sym_name: x.sym_name.clone(),
                    linkage: Attribute::Extended {
                        ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from(alloc::format!("<{linkage}>"))), params: Vec::new() }),
                        ty: None,
                    },
                    value,
                    alignment: x.alignment.clone(),
                    ..Default::default()
                },
                d.at,
            );
            return Some(true);
        }
        None
    }

    /// 用描述符 / 值 `v` 替换 `o` 的单个结果（类型不同的转回原类型）
    fn finish(&self, d: &mut Desc<'_, '_, '_>, o: OpId, v: ValueId) {
        self.finish_all(d, o, &[v]);
    }

    fn finish_all(&self, d: &mut Desc<'_, '_, '_>, o: OpId, vs: &[ValueId]) {
        let olds = d.b.ssa.results(o).to_vec();
        let news: Vec<ValueId> = olds
            .iter()
            .zip(vs)
            .map(|(&old, &new)| {
                let ty = d.b.ty(old);
                d.b.cast_to(new, &ty, d.at)
            })
            .collect();
        d.b.ssa.replace_op(o, &news);
    }

    /// 在模块（`root`）开头补上还没有的 `malloc` / `free` 声明
    fn declare(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, needed: &Needed) {
        let Some(&r) = ssa.regions(root).first() else { return };
        let Some(&top) = ssa.blocks(r).first() else { return };
        let existing: Vec<String> = ssa
            .block_ops(top)
            .filter_map(|o| ssa.get::<llvm::LLVMFuncOp>(o))
            .filter_map(|f| match f.sym_name {
                Attribute::Str { lit, .. } => Some(String::from(&*lit)),
                _ => None,
            })
            .collect();
        let t = self.types;
        let mut b = Build::new(ssa, cx.dialects());
        for &name in needed {
            if existing.iter().any(|e| e == name) {
                continue;
            }
            let ty = match name {
                "malloc" => t.func_type(&[t.index()], &[t.ptr()]),
                "memrefCopy" => t.func_type(&[t.index(), t.ptr(), t.ptr()], &[]),
                _ => t.func_type(&[t.ptr()], &[]),
            };
            b.op(
                &llvm::LLVMFuncOp { sym_name: Attribute::Str { lit: Str::from(name), ty: None }, function_type: Attribute::Type(ty), ..Default::default() },
                At::Start(top),
            );
        }
    }
}

/// 常量 `index` 值（`arith.constant` / `llvm.mlir.constant` 定义的）
fn const_index(ssa: &SsaCfg<'_>, v: ValueId) -> Option<usize> {
    let d = ssa.defining_op(v)?;
    let a = ssa.attrs(d).iter().find(|a| a.name == "value")?.value.as_ref()?;
    match a {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

/// 静态 / 动态混合的列表（静态部分里 `Dim::DYNAMIC` 处依次取动态值）
fn mixed(d: &mut Desc<'_, '_, '_>, statics: &Attribute<'_>, dynamic: &[ValueId]) -> Vec<ValueId> {
    let mut dyn_it = dynamic.iter();
    statics
        .dense_values()
        .unwrap_or_default()
        .into_iter()
        .map(|s| {
            if s == Dim::DYNAMIC {
                let v = *dyn_it.next().expect("动态值个数对得上");
                d.idx(v)
            } else {
                d.int(s)
            }
        })
        .collect()
}

/// `memref.alloca_scope` → 块（同 MLIR `AllocaScopeOpLowering`）：进入前 `llvm.intr.stacksave`，`alloca_scope.return`
/// 处 `llvm.intr.stackrestore` 后跳到后续块（有结果时另建带参数的 `continue` 块）
fn alloca_scope(d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::AllocaScopeOp) -> bool {
    let t = d.t;
    let b = &mut *d.b;
    let current = b.ssa.parent_block(o).expect("op 在块里");
    let remaining = b.ssa.split_block(o);
    let results = b.ssa.results(o).to_vec();
    let cont = if results.is_empty() {
        remaining
    } else {
        let region = b.ssa.block_parent(remaining).expect("块在 region 里");
        let k = b.index_of(remaining);
        let c = b.ssa.insert_block(region, k);
        for &r in &results {
            let ty = b.ty(r);
            b.ssa.add_arg(c, ty, None);
        }
        b.op(&llvm::BrOp { dest: remaining, ..Default::default() }, At::End(c));
        c
    };
    let blocks = b.move_region_before(x.body_region, cont);
    let save = b.value(&llvm::StackSaveOp { res: t.ptr(), ..Default::default() }, At::End(current));
    b.op(&llvm::BrOp { dest: blocks[0], ..Default::default() }, At::End(current));
    let last = *blocks.last().expect("作用域有块");
    if let Some(ret) = b.ssa.last_op(last)
        && b.ssa.get::<memref::AllocaScopeReturnOp>(ret).is_some()
    {
        let vals = b.ssa.operands(ret).to_vec();
        b.op(&llvm::StackRestoreOp { ptr: save, ..Default::default() }, At::Before(ret));
        b.op(&llvm::BrOp { dest: cont, dest_operands: vals, ..Default::default() }, At::Before(ret));
        b.ssa.erase(ret);
    }
    let args = b.ssa.args(cont).to_vec();
    for (r, a) in results.into_iter().zip(args) {
        b.ssa.replace_all_uses(r, a);
    }
    b.ssa.erase(o);
    false
}

impl MemRefToLlvm {
    /// `memref.generic_atomic_rmw` → cmpxchg 循环（同 MLIR `GenericAtomicRMWOpLowering`）：先读旧值，循环里算新值并
    /// `cmpxchg acq_rel monotonic`，失败带着读回的值重来；浮点按同宽整数比较交换
    fn generic_atomic_rmw(&self, d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::GenericAtomicRMWOp) -> Option<bool> {
        let t = self.types;
        let value_ty = t.convert(&x.result);
        let cmp_ty = match &value_ty {
            Type::Float(k) => Type::int(match k {
                mlircontext::FloatKind::F16 | mlircontext::FloatKind::BF16 => 16,
                mlircontext::FloatKind::F32 => 32,
                mlircontext::FloatKind::F64 => 64,
                _ => return None,
            }),
            _ => value_ty.clone(),
        };
        let bitcast = value_ty != cmp_ty;
        let body = d.b.ssa.blocks(x.atomic_body)[0];
        let init_block = d.b.ssa.parent_block(o).expect("op 在块里");
        let loop_block = d.b.ssa.split_block(o);
        let loop_arg = d.b.ssa.add_arg(loop_block, cmp_ty.clone(), None);
        let next = d.b.ssa.next_op(o).expect("块以终结 op 结尾");
        let end_block = d.b.ssa.split_block(next);
        // 前半块：读旧值，跳进循环
        d.at = At::End(init_block);
        let (m, lay) = d.desc(x.memref)?;
        let ptr = d.address(m, &lay, &x.indices);
        let mut init = d.b.value(&llvm::LoadOp { addr: ptr, res: lay.elem.clone(), ..Default::default() }, d.at);
        if bitcast {
            init = d.b.value(&llvm::BitcastOp { arg: init, res: cmp_ty.clone(), ..Default::default() }, d.at);
        }
        d.b.op(&llvm::BrOp { dest: loop_block, dest_operands: alloc::vec![init], ..Default::default() }, d.at);
        // 循环：算新值（区域里的 op 挪过来），cmpxchg
        d.at = At::Before(o);
        let cur = if bitcast { d.b.value(&llvm::BitcastOp { arg: loop_arg, res: value_ty.clone(), ..Default::default() }, d.at) } else { loop_arg };
        let cur_arg = d.b.ssa.args(body)[0];
        let cur_old_ty = d.b.ty(cur_arg);
        let cur_back = d.b.cast_to(cur, &cur_old_ty, d.at);
        d.b.ssa.replace_all_uses(cur_arg, cur_back);
        let term = d.b.ssa.last_op(body).expect("区域以 atomic_yield 结尾");
        let yielded = d.b.ssa.operands(term)[0];
        for op in d.b.ssa.block_ops(body).collect::<Vec<_>>() {
            if op != term {
                d.b.ssa.move_op(op, d.at);
            }
        }
        let mut result = d.b.cast_to(yielded, &value_ty, d.at);
        if bitcast {
            result = d.b.value(&llvm::BitcastOp { arg: result, res: cmp_ty.clone(), ..Default::default() }, d.at);
        }
        let pair = super::arith_to_llvm::llvm_struct(&[cmp_ty.clone(), Type::I1]);
        let cx = d.b.value(
            &llvm::AtomicCmpXchgOp {
                ptr,
                cmp: loop_arg,
                val: result,
                success_ordering: llvm::AtomicOrdering::AcqRel,
                failure_ordering: llvm::AtomicOrdering::Monotonic,
                res: pair,
                ..Default::default()
            },
            d.at,
        );
        let mut loaded = d.get(cx, &[0], cmp_ty);
        let ok = d.get(cx, &[1], Type::I1);
        d.b.op(&llvm::CondBrOp { condition: ok, true_dest: end_block, false_dest: loop_block, false_dest_operands: alloc::vec![loaded], ..Default::default() }, d.at);
        if bitcast {
            loaded = d.b.value(&llvm::BitcastOp { arg: loaded, res: value_ty, ..Default::default() }, At::Start(end_block));
        }
        let old = d.b.ssa.result(o, 0);
        let old_ty = d.b.ty(old);
        let back = d.b.cast_to(loaded, &old_ty, At::Start(end_block));
        let back = if back == loaded { loaded } else { back };
        d.b.ssa.replace_all_uses(old, back);
        d.b.ssa.erase(o);
        Some(false)
    }
}
