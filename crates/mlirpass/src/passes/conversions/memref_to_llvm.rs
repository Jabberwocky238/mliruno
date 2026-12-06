//! `MemRefToLlvm`：memref 方言 → llvm 方言（对应 MLIR 的 `-finalize-memref-to-llvm`）。
//!
//! 有秩 memref 换成描述符 `!llvm.struct<(ptr<N>, ptr<N>, iN, array<R x iN>, array<R x iN>)>`（[`LlvmTypes::descriptor_in`]，
//! `N` 是 memref 的地址空间，0 写成 `ptr`）：分配的指针、对齐的指针、偏移、各维大小、各维步长。类型里静态已知的大小 /
//! 步长 / 偏移直接用常量，其余从描述符取。无秩 memref 换成 `!llvm.struct<(iN, ptr)>`：秩与指向一份有秩描述符的指针。
//!
//! - `alloca` → `llvm.alloca`；`alloc` → `malloc`（给了对齐时多分配对齐字节数再向上对齐；地址空间非 0 时
//!   `addrspacecast`），`dealloc` → `free`；只支持恒等布局。元素字节数用 `getelementptr null[n]` 再 `ptrtoint` 求。
//! - `load` / `store` / `prefetch` / `atomic_rmw`：地址 = `getelementptr 对齐指针[偏移 + Σ 下标 × 步长]`。
//! - `dim`、`rank`、`extract_aligned_pointer_as_index`、`extract_strided_metadata`、`reinterpret_cast`、
//!   `cast`（有秩之间不变；有秩 ↔ 无秩经栈上的描述符）、`memory_space_cast`（指针 `addrspacecast`；无秩时在栈上
//!   另开一份描述符）、`assume_alignment`（`llvm.intr.assume` 带 `align`）；`dim` / `rank` / `dealloc` /
//!   `reinterpret_cast` / `extract_aligned_pointer_as_index` 也收无秩 memref（经指针读有秩描述符的各项）。
//! - `copy`：两边都连续时 `llvm.intr.memcpy`，否则经无秩描述符调运行时 `memrefCopy`。
//! - `global` → `llvm.mlir.global`（嵌套 `!llvm.array`；私有为 `private` 链接），`get_global` →
//!   `llvm.mlir.addressof` + `getelementptr`（分配的指针为 `0xdeadbeef`）。
//! - `view`、`reshape`（形状 memref 静态时直接拼描述符；长度未知时结果为无秩，循环抄大小、算步长）、`transpose`、
//!   `alloca_scope`（stacksave / stackrestore）、`generic_atomic_rmw`（cmpxchg 循环）、`distinct_objects`
//!   （separate_storage 假设）同 MLIR 各自的 lowering。
//!
//! 不转（留下报错，同 MLIR）：`realloc`、`dma_*`、非恒等的仿射布局、地址空间不是整数的 memref，以及需先展开的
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
use crate::{Behaviors, Pass, PassCx, PassError};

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
        let behaviors = Behaviors::upstream();
        let needed = Split::run_with(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId], kids: Vec<Needed>| {
            let mut need = self.work(cx, &behaviors, ssa, root, skip);
            for k in kids {
                need.extend(k);
            }
            Ok(need)
        })?;
        super::declare_runtime(cx, ssa, op, &self.types, &needed);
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
    /// 地址空间与该空间的指针类型（`ptr<N>`）
    space: u32,
    ptr: Type<'static>,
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
        let space = t.memref_space(ty)?;
        Some(Self { sizes, strides, offset, elem: t.convert(&s.elem), identity, space, ptr: t.ptr_in(space) })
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
    /// 同 MLIR `createIndexAttrConstant`：`llvm.mlir.constant(v : index) : iN`
    fn int(&mut self, v: i64) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(Type::Index) }, res, ..Default::default() }, self.at)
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
        let to = self.t.descriptor_in(lay.sizes.len(), lay.space);
        Some((self.b.cast_to(m, &to, self.at), lay))
    }

    /// 无秩 memref 值的描述符 `{rank, ptr}` 与地址空间；不是无秩 memref 为 `None`
    fn udesc(&mut self, m: ValueId) -> Option<(ValueId, u32)> {
        let ty = self.b.ty(m);
        if !self.t.is_unranked_memref(&ty) {
            return None;
        }
        let space = self.t.memref_space(&ty)?;
        let to = self.t.unranked_descriptor();
        Some((self.b.cast_to(m, &to, self.at), space))
    }

    /// 分配 / 对齐指针与偏移（同 MLIR `extractPointersAndOffset`）：有秩从描述符取，无秩经它指向的有秩描述符读
    fn pointers(&mut self, m: ValueId) -> Option<(ValueId, ValueId, ValueId)> {
        if let Some((u, space)) = self.udesc(m) {
            let p = self.get(u, &[1], self.t.ptr());
            return Some(self.stored_pointers(p, space));
        }
        let (d, lay) = self.desc(m)?;
        let allocated = self.get(d, &[0], lay.ptr.clone());
        let aligned = self.get(d, &[1], lay.ptr.clone());
        let offset = self.get(d, &[2], self.t.index());
        Some((allocated, aligned, offset))
    }

    /// 只要分配 / 对齐指针（有秩从描述符取，无秩经指针读）
    fn two_pointers(&mut self, m: ValueId) -> Option<(ValueId, ValueId)> {
        if let Some((u, space)) = self.udesc(m) {
            let p = self.get(u, &[1], self.t.ptr());
            let ep = self.t.ptr_in(space);
            let allocated = self.load(p, ep.clone());
            let g = self.gep_const(p, &[1], &ep);
            let aligned = self.load(g, ep);
            return Some((allocated, aligned));
        }
        let (d, lay) = self.desc(m)?;
        let allocated = self.get(d, &[0], lay.ptr.clone());
        let aligned = self.get(d, &[1], lay.ptr.clone());
        Some((allocated, aligned))
    }

    /// 内存里的有秩描述符（地址 `p`，指针在地址空间 `space`）的分配 / 对齐指针与偏移
    /// （同 MLIR `UnrankedMemRefDescriptor::allocatedPtr` / `alignedPtr` / `offset`）
    fn stored_pointers(&mut self, p: ValueId, space: u32) -> (ValueId, ValueId, ValueId) {
        let ep = self.t.ptr_in(space);
        let allocated = self.load(p, ep.clone());
        let g = self.gep_const(p, &[1], &ep);
        let aligned = self.load(g, ep.clone());
        let g = self.gep_const(p, &[2], &ep);
        let offset = self.load(g, self.t.index());
        (allocated, aligned, offset)
    }

    /// `getelementptr base[常量下标..]`（元素类型 `elem`），结果与 `base` 同类型
    fn gep_const(&mut self, base: ValueId, idx: &[i32], elem: &Type<'static>) -> ValueId {
        let res = self.b.ty(base);
        self.gep_const_as(base, idx, elem, res)
    }

    /// 同上，结果类型为 `res`
    fn gep_const_as(&mut self, base: ValueId, idx: &[i32], elem: &Type<'static>, res: Type<'static>) -> ValueId {
        self.b.value(
            &llvm::GEPOp {
                base,
                raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: idx.iter().map(|i| Str::from(alloc::format!("{i}"))).collect() },
                elem_type: Attribute::Type(elem.clone()),
                res,
                ..Default::default()
            },
            self.at,
        )
    }

    fn load(&mut self, addr: ValueId, res: Type<'static>) -> ValueId {
        self.b.value(&llvm::LoadOp { addr, res, ..Default::default() }, self.at)
    }

    fn store(&mut self, value: ValueId, addr: ValueId) {
        self.b.op(&llvm::StoreOp { value, addr, ..Default::default() }, self.at);
    }

    fn sub(&mut self, lhs: ValueId, rhs: ValueId) -> ValueId {
        let res = self.t.index();
        self.b.value(&llvm::SubOp { lhs, rhs, res, ..Default::default() }, self.at)
    }

    fn addrspacecast(&mut self, arg: ValueId, res: Type<'static>) -> ValueId {
        self.b.value(&llvm::AddrSpaceCastOp { arg, res, ..Default::default() }, self.at)
    }

    /// 秩为 `rank` 的有秩描述符在内存里占的字节数（同 MLIR `UnrankedMemRefDescriptor::computeSize`）：
    /// `2 × 指针字节 + (1 + 2 × 秩) × index 字节`
    /// 秩从无秩描述符 `u` 里取
    fn descriptor_bytes(&mut self, u: ValueId) -> ValueId {
        let one = self.int(1);
        let two = self.int(2);
        let index_size = self.int(self.t.index_bytes());
        let pointer_size = self.int(self.t.pointer_bytes());
        let double_ptr = self.mul(two, pointer_size);
        let rank = self.get(u, &[0], self.t.index());
        let double_rank = self.mul(two, rank);
        let inc = self.add(double_rank, one);
        let rank_bytes = self.mul(inc, index_size);
        self.add(double_ptr, rank_bytes)
    }

    /// 无秩描述符 `{rank, p}`
    fn pack_unranked(&mut self, rank: ValueId, p: ValueId) -> ValueId {
        let ty = self.t.unranked_descriptor();
        let mut u = self.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, self.at);
        u = self.set(u, &[0], rank);
        self.set(u, &[1], p)
    }

    /// `n` 字节的 `i8` 栈空间
    fn alloca_bytes(&mut self, n: ValueId) -> ValueId {
        let res = self.t.ptr();
        self.b.value(&llvm::AllocaOp { array_size: n, elem_type: Attribute::Type(Type::int(8)), res, ..Default::default() }, self.at)
    }

    fn memcpy(&mut self, dst: ValueId, src: ValueId, len: ValueId) {
        self.b.op(&llvm::MemcpyOp { dst, src, len, is_volatile: Attribute::Bool(false), ..Default::default() }, self.at);
    }

    /// memref 类型的元素类型（转换后）
    fn elem_of(&self, ty: &Type<'_>) -> Option<Type<'static>> {
        match ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(self.t.convert(&s.elem)),
            _ => None,
        }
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
                res: self.b.ty(base),
                ..Default::default()
            },
            self.at,
        )
    }

    /// 元素地址，同 MLIR `getStridedElementPtr`：基址 = 对齐指针（偏移非 0 时再 `gep 偏移`，即 `bufferPtr`），
    /// 有下标时再 `gep Σ 下标 × 步长`（步长为 1 不乘）；没有下标就是基址
    fn address(&mut self, d: ValueId, lay: &Layout, indices: &[ValueId]) -> ValueId {
        let elem = lay.elem.clone();
        let mut base = self.get(d, &[1], lay.ptr.clone());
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
    fn build(&mut self, rank: usize, space: u32, allocated: ValueId, aligned: ValueId, offset: ValueId, sizes: &[ValueId], strides: &[ValueId]) -> ValueId {
        self.build_with(rank, space, allocated, aligned, Some(offset), sizes, strides)
    }

    /// 同上，`offset` 为 `None` 时偏移是常量 0，在两个指针之后才建（同 MLIR `createMemRefDescriptor`）
    #[allow(clippy::too_many_arguments)]
    fn build_with(&mut self, rank: usize, space: u32, allocated: ValueId, aligned: ValueId, offset: Option<ValueId>, sizes: &[ValueId], strides: &[ValueId]) -> ValueId {
        let ty = self.t.descriptor_in(rank, space);
        let mut d = self.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, self.at);
        d = self.set(d, &[0], allocated);
        d = self.set(d, &[1], aligned);
        let offset = match offset {
            Some(o) => o,
            None => self.int(0),
        };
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
    fn base_plus_offset(&mut self, d: ValueId, lay: &Layout) -> ValueId {
        let elem = &lay.elem;
        let p = self.get(d, &[1], lay.ptr.clone());
        let off = self.get(d, &[2], self.t.index());
        self.gep(p, off, elem)
    }

    /// 有秩描述符 → 无秩描述符 `{rank, ptr}`（描述符先存到栈上，同 MLIR `promoteOneMemRefDescriptor`）
    fn unranked(&mut self, d: ValueId, rank: usize) -> ValueId {
        // 同 MLIR `MemRefCopyOpLowering` 的 makeUnranked：秩常量的属性是 i64
        let res = self.t.index();
        let r = self.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{rank}")), ty: Some(Type::int(64)) }, res, ..Default::default() }, self.at);
        let ptr = self.promote_one(d);
        self.pack_unranked(r, ptr)
    }

    /// 同 MLIR `promoteOneMemRefDescriptor`：`alloca`（个数为 `i64` 的 1）+ `store`
    fn promote_one(&mut self, v: ValueId) -> ValueId {
        let one = self.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from("1"), ty: Some(Type::Index) }, res: Type::int(64), ..Default::default() }, self.at);
        self.promote(v, one)
    }

    /// 值存到栈上（`alloca` + `store`），返回地址
    fn promote(&mut self, v: ValueId, one: ValueId) -> ValueId {
        let ty = self.b.ty(v);
        let p = self.b.value(&llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(ty), res: self.t.ptr(), ..Default::default() }, self.at);
        self.b.op(&llvm::StoreOp { value: v, addr: p, ..Default::default() }, self.at);
        p
    }

    /// 一个 `elem` 的字节数，同 MLIR `getSizeInBytes`：`ptrtoint(getelementptr null[1])`
    fn elem_bytes(&mut self, elem: &Type<'static>) -> ValueId {
        let null = self.b.value(&llvm::ZeroOp { res: self.t.ptr(), ..Default::default() }, self.at);
        let g = self.gep_const(null, &[1], elem);
        let res = self.t.index();
        self.b.value(&llvm::PtrToIntOp { arg: g, res, ..Default::default() }, self.at)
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
    fn work(&self, cx: PassCx<'_>, behaviors: &Behaviors, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Needed {
        let mut need = Needed::new();
        let ops: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.name(o).starts_with("memref.")).collect();
        // 同 MLIR 转换驱动：先折叠（全部 memref op 扫一遍，见 `fold_first`）；折出的常量（`arith.constant`）这个 pass
        // 转不了，那样的折叠不做
        for &o in &ops {
            if ssa.contains(o) {
                super::fold_first(cx, behaviors, ssa, o, &|_: &str| false);
            }
        }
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
            let res = lay.ptr.clone();
            let p = d.b.value(&llvm::AllocaOp { array_size: total, alignment: x.alignment.clone(), elem_type: Attribute::Type(lay.elem.clone()), res, ..Default::default() }, d.at);
            let v = d.build_with(lay.sizes.len(), lay.space, p, p, None, &sizes, &strides);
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
            let mut allocated = d.b.ssa.result(call, 0);
            // 同 MLIR `castAllocFuncResult`：地址空间不是 0 时 `addrspacecast`
            if lay.space != 0 {
                allocated = d.addrspacecast(allocated, lay.ptr.clone());
            }
            let ptr = lay.ptr.clone();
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
            let v = d.build_with(lay.sizes.len(), lay.space, allocated, aligned, None, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::DeallocOp>(o) {
            let p = match d.udesc(x.memref) {
                // 同 MLIR：无秩经它指向的有秩描述符读分配的指针
                Some((u, space)) => {
                    let q = d.get(u, &[1], t.ptr());
                    d.load(q, t.ptr_in(space))
                }
                None => {
                    let (m, lay) = d.desc(x.memref)?;
                    d.get(m, &[0], lay.ptr.clone())
                }
            };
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
            // 同 MLIR `extractSizeOfUnrankedMemRef`：把指向的描述符当 `memref<T>` 的描述符取偏移字段地址，再往后数 `下标 + 1` 个 index
            if let Some((u, space)) = d.udesc(x.source) {
                let p = d.get(u, &[1], t.ptr());
                let scalar = t.descriptor(0);
                let offset_ptr = d.gep_const_as(p, &[0, 2], &scalar, t.ptr_in(space));
                let one = d.int(1);
                let idx = d.idx(x.index);
                let k = d.add(one, idx);
                let size_ptr = d.gep(offset_ptr, k, &t.index());
                let v = d.load(size_ptr, t.index());
                self.finish(d, o, v);
                return Some(false);
            }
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
            if let Some((u, _)) = d.udesc(x.memref) {
                let v = d.get(u, &[0], t.index());
                self.finish(d, o, v);
                return Some(false);
            }
            let lay = Layout::of(&t, &d.b.ty(x.memref))?;
            let v = d.int(lay.sizes.len() as i64);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ExtractAlignedPointerAsIndexOp>(o) {
            let p = match d.udesc(x.source) {
                Some((u, space)) => {
                    let q = d.get(u, &[1], t.ptr());
                    let ep = t.ptr_in(space);
                    let g = d.gep_const(q, &[1], &ep);
                    d.load(g, ep)
                }
                None => {
                    let (m, lay) = d.desc(x.source)?;
                    d.get(m, &[1], lay.ptr.clone())
                }
            };
            let res = t.index();
            let v = d.b.value(&llvm::PtrToIntOp { arg: p, res, ..Default::default() }, d.at);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::ExtractStridedMetadataOp>(o) {
            let (m, lay) = d.desc(x.source)?;
            let allocated = d.get(m, &[0], lay.ptr.clone());
            let aligned = d.get(m, &[1], lay.ptr.clone());
            let zero = d.int(0);
            let base = d.build(0, lay.space, allocated, aligned, zero, &[], &[]);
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
            // 同 MLIR `convertSourceMemRefToDescriptor` 的建 op 顺序：动态值（适配器里已转好）→ poison → 两个指针 →
            // 偏移 → 各维交替大小、步长，常量在用到时才建
            let out = Layout::of(&t, &x.result)?;
            let offsets = Lazy::new(d, &x.static_offsets, &x.offsets);
            let sizes = Lazy::new(d, &x.static_sizes, &x.sizes);
            let strides = Lazy::new(d, &x.static_strides, &x.strides);
            let ty = t.descriptor_in(out.sizes.len(), out.space);
            let mut v = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
            let (allocated, aligned) = d.two_pointers(x.source)?;
            v = d.set(v, &[0], allocated);
            v = d.set(v, &[1], aligned);
            let off = offsets.get(d, 0)?;
            v = d.set(v, &[2], off);
            for i in 0..out.sizes.len() {
                let s = sizes.get(d, i)?;
                v = d.set(v, &[3, i as i64], s);
                let s = strides.get(d, i)?;
                v = d.set(v, &[4, i as i64], s);
            }
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `MemRefCastOpLowering`：有秩之间描述符不变；有秩 → 无秩把描述符存到栈上；无秩 → 有秩从指针读出描述符
        if let Some(x) = d.b.ssa.get::<memref::CastOp>(o) {
            let src = d.b.ty(x.source);
            let (su, du) = (t.is_unranked_memref(&src), t.is_unranked_memref(&x.dest));
            let v = match (su, du) {
                (false, false) => {
                    if t.convert(&src) != t.convert(&x.dest) {
                        return None;
                    }
                    d.desc(x.source)?.0
                }
                (false, true) => {
                    let (m, lay) = d.desc(x.source)?;
                    let p = d.promote_one(m);
                    let r = d.int(lay.sizes.len() as i64);
                    d.pack_unranked(r, p)
                }
                (true, false) => {
                    let (u, _) = d.udesc(x.source)?;
                    let p = d.get(u, &[1], t.ptr());
                    let ty = t.memref_descriptor(&x.dest)?;
                    d.load(p, ty)
                }
                (true, true) => return None,
            };
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::MemorySpaceCastOp>(o) {
            return self.memory_space_cast(d, o, &x);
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
            let src_ty = d.b.ty(x.source);
            let dst_ty = d.b.ty(x.target);
            let sl = Layout::of(&t, &src_ty);
            let tl = Layout::of(&t, &dst_ty);
            if let (Some(sl), Some(tl)) = (&sl, &tl)
                && sl.contiguous()
                && tl.contiguous()
            {
                let (s, _) = d.desc(x.source)?;
                let (g, _) = d.desc(x.target)?;
                let mut total = d.int(1);
                for i in 0..sl.sizes.len() {
                    let n = d.get(s, &[3, i as i64], t.index());
                    total = d.mul(total, n);
                }
                let elem_size = d.elem_bytes(&sl.elem);
                let bytes = d.mul(total, elem_size);
                let src = d.base_plus_offset(s, sl);
                let dst = d.base_plus_offset(g, tl);
                d.memcpy(dst, src, bytes);
                return Some(true);
            }
            let elem = d.elem_of(&src_ty)?;
            let save = d.b.value(&llvm::StackSaveOp { res: t.ptr(), ..Default::default() }, d.at);
            // 有秩的先包成无秩描述符，无秩的直接用
            let as_unranked = |d: &mut Desc<'_, '_, '_>, v: ValueId, lay: &Option<Layout>| -> Option<ValueId> {
                match lay {
                    Some(l) => {
                        let (m, _) = d.desc(v)?;
                        Some(d.unranked(m, l.sizes.len()))
                    }
                    None => Some(d.udesc(v)?.0),
                }
            };
            let src = as_unranked(d, x.source, &sl)?;
            let dst = as_unranked(d, x.target, &tl)?;
            let one = d.int(1);
            let src = d.promote(src, one);
            let dst = d.promote(dst, one);
            let elem_size = d.elem_bytes(&elem);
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
            let allocated = d.get(m, &[0], lay.ptr.clone());
            let aligned = d.get(m, &[1], lay.ptr.clone());
            let offset = d.get(m, &[2], t.index());
            let sizes: Vec<ValueId> = perm.iter().map(|&p| d.get(m, &[3, p as i64], t.index())).collect();
            let strides: Vec<ValueId> = perm.iter().map(|&p| d.get(m, &[4, p as i64], t.index())).collect();
            let v = d.build(lay.sizes.len(), lay.space, allocated, aligned, offset, &sizes, &strides);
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
            let allocated = d.get(m, &[0], src.ptr.clone());
            let aligned = d.get(m, &[1], src.ptr.clone());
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
            let v = d.build(rank, out.space, allocated, aligned, zero, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        // 同 MLIR `MemRefReshapeOpLowering`（形状 memref 静态时）：指针照搬，偏移取常量，大小静态取常量、动态从形状
        // memref 读，步长从内到外累乘
        if let Some(x) = d.b.ssa.get::<memref::ReshapeOp>(o) {
            let (sh, shl) = d.desc(x.shape)?;
            if shl.sizes.iter().any(Option::is_none) {
                return self.reshape_unranked(d, o, &x, sh, &shl);
            }
            let out = Layout::of(&t, &x.result)?;
            let (allocated, aligned) = d.two_pointers(x.source)?;
            let offset = d.int(out.offset?);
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
            let v = d.build(rank, out.space, allocated, aligned, offset, &sizes, &strides);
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
        // 同 MLIR `GetGlobalMemrefOpLowering`：对齐指针 = `getelementptr @g[0, 0, ..]`（秩 + 1 个 0），分配的指针是
        // 不会被释放的标记值 `0xdeadbeef`
        if let Some(x) = d.b.ssa.get::<memref::GetGlobalOp>(o) {
            let lay = Layout::of(&t, &x.result)?;
            let (sizes, strides, _) = d.shape(&lay, &[]);
            let array = global_type(&lay)?;
            let p = d.b.value(&llvm::AddressOfOp { global_name: x.name.clone(), res: lay.ptr.clone(), ..Default::default() }, d.at);
            let zeros: Vec<i32> = alloc::vec![0; lay.sizes.len() + 1];
            let aligned = d.gep_const(p, &zeros, &array);
            let int_ptr = Type::int(t.pointer_bytes() as u32 * 8);
            let beef = d.b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from("3735928559"), ty: Some(Type::Index) }, res: int_ptr, ..Default::default() }, d.at);
            let allocated = d.b.value(&llvm::IntToPtrOp { arg: beef, res: lay.ptr.clone(), ..Default::default() }, d.at);
            let v = d.build_with(lay.sizes.len(), lay.space, allocated, aligned, None, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if let Some(x) = d.b.ssa.get::<memref::GlobalOp>(o) {
            let lay = Layout::of(&t, &x.type_)?;
            let global_type = global_type(&lay)?;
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
                    addr_space: (lay.space != 0).then(|| Attribute::Int { lit: Str::from(alloc::format!("{}", lay.space)), ty: Some(Type::int(32)) }),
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

/// 静态 / 动态混写的一列值（`static_sizes` + `sizes` 等）：动态值先转好，静态值用到时才建常量
struct Lazy {
    statics: Vec<i64>,
    dynamic: Vec<Option<ValueId>>,
}

impl Lazy {
    fn new(d: &mut Desc<'_, '_, '_>, statics: &Attribute<'_>, dynamic: &[ValueId]) -> Self {
        let statics = statics.dense_values().unwrap_or_default();
        let mut dyn_it = dynamic.iter();
        let dynamic = statics.iter().map(|&s| if s == Dim::DYNAMIC { dyn_it.next().map(|&v| d.idx(v)) } else { None }).collect();
        Lazy { statics, dynamic }
    }

    fn get(&self, d: &mut Desc<'_, '_, '_>, i: usize) -> Option<ValueId> {
        match self.dynamic.get(i)? {
            Some(v) => Some(*v),
            None => Some(d.int(self.statics[i])),
        }
    }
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

/// `memref.global` 的 llvm 类型：元素类型按各维从内到外套 `!llvm.array`（形状须静态）
fn global_type(lay: &Layout) -> Option<Type<'static>> {
    let mut ty = lay.elem.clone();
    for n in lay.sizes.iter().rev() {
        ty = mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.array<{} x {ty}>", (*n)?));
    }
    Some(ty)
}

impl MemRefToLlvm {
    /// `memref.memory_space_cast`（同 MLIR `MemorySpaceCastOpLowering`）：有秩时两个指针 `addrspacecast` 后重新打包；
    /// 无秩时按秩在栈上开一块新的有秩描述符，指针 `addrspacecast` 后写进去，偏移、大小、步长整块 `memcpy`
    fn memory_space_cast(&self, d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::MemorySpaceCastOp) -> Option<bool> {
        let t = self.types;
        if let Some(out) = Layout::of(&t, &x.dest) {
            let (m, lay) = d.desc(x.source)?;
            let rank = lay.sizes.len();
            let allocated = d.get(m, &[0], lay.ptr.clone());
            let aligned = d.get(m, &[1], lay.ptr.clone());
            let offset = d.get(m, &[2], t.index());
            let sizes: Vec<ValueId> = (0..rank).map(|i| d.get(m, &[3, i as i64], t.index())).collect();
            let strides: Vec<ValueId> = (0..rank).map(|i| d.get(m, &[4, i as i64], t.index())).collect();
            let allocated = d.addrspacecast(allocated, out.ptr.clone());
            let aligned = d.addrspacecast(aligned, out.ptr.clone());
            let v = d.build(rank, out.space, allocated, aligned, offset, &sizes, &strides);
            self.finish(d, o, v);
            return Some(false);
        }
        if !t.is_unranked_memref(&x.dest) {
            return None;
        }
        let to_space = t.memref_space(&x.dest)?;
        let (u, from_space) = d.udesc(x.source)?;
        let rank = d.get(u, &[0], t.index());
        let src = d.get(u, &[1], t.ptr());
        let ty = t.unranked_descriptor();
        let mut result = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
        result = d.set(result, &[0], rank);
        let size = d.descriptor_bytes(result);
        let mem = d.alloca_bytes(size);
        let result = d.set(result, &[1], mem);
        let from = t.ptr_in(from_space);
        let to = t.ptr_in(to_space);
        let allocated = d.load(src, from.clone());
        let g = d.gep_const(src, &[1], &from);
        let aligned = d.load(g, from.clone());
        let allocated = d.addrspacecast(allocated, to.clone());
        let aligned = d.addrspacecast(aligned, to.clone());
        d.store(allocated, mem);
        let g = d.gep_const(mem, &[1], &to);
        d.store(aligned, g);
        let src_idx = d.gep_const(src, &[2], &from);
        let dst_idx = d.gep_const(mem, &[2], &to);
        let skip = d.int(2 * t.pointer_bytes());
        let len = d.sub(size, skip);
        d.memcpy(dst_idx, src_idx, len);
        self.finish(d, o, result);
        Some(false)
    }

    /// 形状 memref 长度未知的 `memref.reshape` → 无秩结果（同 MLIR `MemRefReshapeOpLowering`）：秩 = 形状的长度，
    /// 栈上开一块有秩描述符，写入源的指针与偏移，再用循环从内到外抄大小、累乘步长：
    /// `init → cond(i = 秩 - 1, 步长 = 1)`；`cond`: `i >= 0` 进 `body` 否则到后续块；`body` 写第 `i` 维后回 `cond`
    fn reshape_unranked(&self, d: &mut Desc<'_, '_, '_>, o: OpId, x: &memref::ReshapeOp, sh: ValueId, shl: &Layout) -> Option<bool> {
        let t = self.types;
        if !t.is_unranked_memref(&x.result) {
            return None;
        }
        let space = t.memref_space(&x.result)?;
        let rank = d.get(sh, &[3, 0], t.index());
        let ty = t.unranked_descriptor();
        let mut target = d.b.value(&llvm::PoisonOp { res: ty, ..Default::default() }, d.at);
        target = d.set(target, &[0], rank);
        let size = d.descriptor_bytes(target);
        let mem = d.alloca_bytes(size);
        let target = d.set(target, &[1], mem);
        let (allocated, aligned, offset) = d.pointers(x.source)?;
        let ep = t.ptr_in(space);
        d.store(allocated, mem);
        let g = d.gep_const(mem, &[1], &ep);
        d.store(aligned, g);
        let g = d.gep_const(mem, &[2], &ep);
        d.store(offset, g);
        let header = mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.struct<({ep}, {ep}, {i}, {i})>", i = t.index()));
        let sizes_base = d.gep_const(mem, &[0, 3], &header);
        let strides_base = d.gep(sizes_base, rank, &t.index());
        let shape_ptr = d.get(sh, &[1], shl.ptr.clone());
        let one = d.int(1);
        let start = d.sub(rank, one);
        // 拆块：o 及其后的 op 进后续块，中间插 cond、body
        let init = d.b.ssa.parent_block(o).expect("op 在块里");
        let rest = d.b.ssa.split_block(o);
        let region = d.b.ssa.block_parent(rest).expect("块在 region 里");
        let k = d.b.index_of(rest);
        let cond = d.b.ssa.insert_block(region, k);
        let body = d.b.ssa.insert_block(region, k + 1);
        let i = d.b.ssa.add_arg(cond, t.index(), None);
        let stride = d.b.ssa.add_arg(cond, t.index(), None);
        d.b.op(&llvm::BrOp { dest: cond, dest_operands: alloc::vec![start, one], ..Default::default() }, At::End(init));
        d.at = At::End(cond);
        let zero = d.int(0);
        let pred = d.b.value(&llvm::ICmpOp { lhs: i, rhs: zero, predicate: llvm::ICmpPredicate::Sge, res: Type::I1, ..Default::default() }, d.at);
        d.b.op(&llvm::CondBrOp { condition: pred, true_dest: body, false_dest: rest, ..Default::default() }, d.at);
        d.at = At::End(body);
        let g = d.gep(shape_ptr, i, &shl.elem);
        let n = d.load(g, t.index());
        let g = d.gep(sizes_base, i, &t.index());
        d.store(n, g);
        let g = d.gep(strides_base, i, &t.index());
        d.store(stride, g);
        let next = d.mul(stride, n);
        let dec = d.sub(i, one);
        d.b.op(&llvm::BrOp { dest: cond, dest_operands: alloc::vec![dec, next], ..Default::default() }, d.at);
        d.at = At::Before(o);
        self.finish(d, o, target);
        Some(false)
    }
}
