//! `XegpuToXevm`：xegpu 方言 → xevm / llvm / vector / arith（MLIR 的 `-convert-xegpu-to-xevm`，
//! `XeGPUToXeVM/XeGPUToXeVM.cpp`）。
//!
//! 类型转换同上游：二维以上的 `!xegpu.tensor_desc` → `vector<8xi32>` 载荷（`[0]` 按 i64 存基址，`[2]` 宽、`[3]` 高、
//! `[4]` 行距），一维的 → 基址整数；memref → 基址整数（共享内存 i32，否则 index 位宽）；多维向量 → 拉平的一维向量。
//! 转换出的 tensor_desc 值记在 [`Conv`] 的表里，由使用它的 xegpu op 取用；memref / 无符号整数源操作数在定义处物化
//! （同上游转换驱动在值的定义之后插入目标物化，且同一个值只物化一次）。
//!
//! - `compute`：fence、dpas / dpas_mx（`xevm.mma` / `mma_mx`）、微缩放 arith.extf / truncf（`xevm.extf` / `truncf`）
//! - `gather`：逐 lane 的 load / store（按掩码的 `scf.if` 包 `llvm.load` / `store`）、prefetch（`xevm.prefetch`）
//! - `matrix`：create_mem_desc、load_matrix / store_matrix（共享内存，`llvm.load` / `store` 或 `xevm.blockload` / `blockstore`）
//! - `nd`：create_nd_tdesc、load_nd / store_nd / prefetch_nd（`xevm.blockload2d` 等，一维为 `xevm.blockload`）

mod compute;
mod gather;
mod matrix;
mod nd;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, Extended, MemRefType, OpId, ShapedType, Str, Ty, Type, ValueId};
use mlirformat::dialects::memref::ExtractStridedMetadataOp;
use mlirformat::dialects::{arith, builtin, index, memref, vector};
use mlirformat::{At, Exec, SsaCfg};

use super::Build;
use crate::{Pass, PassCx, PassError};

/// convert-xegpu-to-xevm
pub struct XegpuToXevm {
    /// index 转成 i64（缺省；否则 i32）
    index64: bool,
}

impl Default for XegpuToXevm {
    fn default() -> Self {
        Self { index64: true }
    }
}

impl XegpuToXevm {
    pub fn new() -> Self {
        Self::default()
    }

    /// `use-64bit-index`
    pub fn use_64bit_index(mut self, on: bool) -> Self {
        self.index64 = on;
        self
    }
}

impl Pass for XegpuToXevm {
    fn name(&self) -> &str {
        "convert-xegpu-to-xevm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| {
            let n = ssa.op(o).name();
            n.starts_with("xegpu.") || n == "arith.extf" || n == "arith.truncf"
        }).collect();
        let mut b = Build::new(ssa, cx.dialects());
        let mut c = Conv { map: BTreeMap::new(), mats: BTreeMap::new(), index: Type::int(if self.index64 { 64 } else { 32 }), dead: Vec::new() };
        for o in ops {
            if !b.ssa.op(o).exists() {
                continue;
            }
            let _ = nd::lower(&mut c, &mut b, o) || compute::lower(&mut c, &mut b, o) || gather::lower(&mut c, &mut b, o) || matrix::lower(&mut c, &mut b, o);
        }
        for &o in c.dead.iter().rev() {
            if b.ssa.op(o).exists() && b.ssa.op(o).results().iter().all(|&r| !b.ssa.value(r).has_uses()) {
                b.ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

/// 转换状态
struct Conv {
    /// 原值（tensor_desc 等）→ 转换后的值
    map: BTreeMap<ValueId, ValueId>,
    /// 已物化的源操作数（memref、无符号整数、多维向量）
    mats: BTreeMap<ValueId, ValueId>,
    /// index 转换成的整数类型
    index: Type<'static>,
    /// 结果已换掉、等使用者都转换完再删的 op
    dead: Vec<OpId>,
}

/// 依次插入的位置：每插一个就移到它后面
struct Cursor {
    at: At,
}

impl Cursor {
    /// 值 `v` 定义之后（块参数为块开头）
    fn after_def(b: &Build<'_, '_>, v: ValueId) -> Self {
        let at = match b.ssa.value(v).defining_op() {
            Some(d) => At::After(d),
            None => At::Start(b.ssa.value(v).block().expect("值要么由 op 定义，要么是块参数")),
        };
        Self { at }
    }

    fn put<T>(&mut self, b: &mut Build<'_, '_>, t: &T) -> ValueId
    where
        for<'x> T: mlircontext::Op<'x>,
    {
        let o = b.op(t, self.at);
        self.at = At::After(o);
        b.ssa.op(o).result(0)
    }
}

fn ext(name: &str, body: &str) -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from(String::from(name)), body: Some(Str::from(String::from(body))), params: Vec::new() }), ty: None }
}

fn vec_of(n: i64, e: Type<'static>) -> Type<'static> {
    Type::vector(&[n], &[], e)
}

fn lanes(t: &Type<'_>) -> i64 {
    t.shape().map_or(1, |s| s.iter().map(|d| if let Dim::Static(k) = d { *k } else { 1 }).product())
}

fn bits(t: &Type<'_>) -> i64 {
    i64::from(t.bit_width().unwrap_or(0))
}

/// 位数不变地把一维向量 `t` 换成元素为 `e` 的（同上游 `encodeVectorTypeTo`）
fn encode(t: &Type<'_>, e: Type<'static>) -> Type<'static> {
    let n = lanes(t) * bits(t.element_type()) / bits(&e).max(1);
    vec_of(n, e)
}

/// `!xegpu.tensor_desc<..>` 的各维、元素类型、`array_length`、是否在共享内存（SLM）
struct Tdesc {
    dims: Vec<i64>,
    elem: Type<'static>,
    array_len: i64,
    slm: bool,
}

impl Tdesc {
    fn of(t: &Type<'_>) -> Option<Self> {
        let d = mlirformat::dialects::xegpu::TensorDesc::of(t)?;
        // 动态维按 1（同原先按 vector 形状读的口径）
        let dims = d.shape.iter().map(|&k| if k == Dim::DYNAMIC { 1 } else { k }).collect();
        Some(Self { dims, elem: d.elem, array_len: d.array_length, slm: d.slm })
    }
}

/// 常量或值：static 的取自稠密数组，动态维（`i64::MIN`）依次取 `dynamic` 里的值（同上游 `getMixedValues`）
enum Ofr {
    Const(i64),
    Value(ValueId),
}

fn mixed(statics: Option<&Attribute<'_>>, dynamic: &[ValueId]) -> Vec<Ofr> {
    let Some(s) = statics.and_then(Attribute::ints) else { return dynamic.iter().map(|&v| Ofr::Value(v)).collect() };
    let mut dy = dynamic.iter();
    s.into_iter().map(|x| if x == i64::MIN { dy.next().map_or(Ofr::Const(0), |&v| Ofr::Value(v)) } else { Ofr::Const(x) }).collect()
}

impl Conv {
    /// 整数值换成 `to`（同上游 `getValueOrCreateCastToIndexLike`）：index 用 index_cast，宽的截断，窄的有符号扩展
    fn cast_int(b: &mut Build<'_, '_>, v: ValueId, to: &Type<'static>, at: At) -> ValueId {
        let from = b.ty(v);
        if &from == to {
            return v;
        }
        if matches!(from, Type::Index) || matches!(to, Type::Index) {
            return b.value(&arith::IndexCast { input: v, out: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at);
        }
        if bits(&from) > bits(to) {
            b.value(&arith::TruncI { input: v, out: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at)
        } else {
            b.value(&arith::ExtSI { input: v, out: b.ssa.interners().legacy_ty(&to), ..Default::default() }, at)
        }
    }

    /// 常量或值换成 `to` 类型的整数：常量按 i64 物化再转（同上游 `getValueOrCreateConstantIntOp`）
    fn ofr(b: &mut Build<'_, '_>, x: &Ofr, to: &Type<'static>, at: At) -> ValueId {
        let v = match *x {
            Ofr::Value(v) => v,
            Ofr::Const(k) => b.value(&arith::Constant { value: Attribute::of_int(i128::from(k), Type::int(64)), result: b.ssa.interners().legacy_ty(&Type::int(64)), ..Default::default() }, at),
        };
        Self::cast_int(b, v, to, at)
    }

    /// 源操作数 `v` 转换后的值：tensor_desc 取表；memref 物化成基址整数；无符号整数转成无符号位的同宽整数；其余原样
    fn operand(&mut self, b: &mut Build<'_, '_>, v: ValueId) -> ValueId {
        if let Some(&n) = self.map.get(&v).or_else(|| self.mats.get(&v)) {
            return n;
        }
        let t = b.ty(v);
        let n = if let Ok(m) = MemRefType::try_from(&t) {
            let Some(n) = self.memref_addr(b, v, &m.clone()) else { return v };
            n
        } else if let Type::Integer { width, signedness: mlircontext::Signedness::Unsigned } = t {
            let mut c = Cursor::after_def(b, v);
            let i = c.put(b, &index::CastUOp { input: v, output: Ty::INDEX, ..Default::default() });
            let h = b.ssa.interners().legacy_ty(&Type::int(width));
            c.put(b, &arith::IndexCastUI { input: i, out: h, ..Default::default() })
        } else if matches!(t, Type::Index) {
            // 标量 index 没有登记物化：同上游留一个 unrealized_conversion_cast
            Cursor::after_def(b, v).put(b, &builtin::UnrealizedConversionCast { inputs: alloc::vec![v], outputs: alloc::vec![b.ssa.interners().legacy_ty(&self.index)], ..Default::default() })
        } else if let Some(ct) = self.convert(&t).filter(|ct| ct != &t) {
            Self::vector_cast(b, v, &ct, Cursor::after_def(b, v))
        } else {
            return v;
        };
        self.mats.insert(v, n);
        n
    }

    /// 元素类型的转换：窄浮点（f8 / f4 / f8E8M0）→ 同宽整数，index → index 位宽整数，其余不变
    fn convert_elem(&self, e: &Type<'static>) -> Type<'static> {
        match e {
            Type::Index => self.index.clone(),
            Type::Float(_) if bits(e) < 16 => Type::int(bits(e) as u32),
            _ => e.clone(),
        }
    }

    /// 向量类型的转换（同上游类型转换器）：零维或单元素 → 标量，多维 → 拉平；非向量为 `None`
    fn convert(&self, t: &Type<'static>) -> Option<Type<'static>> {
        let s = t.shape()?;
        let e = self.convert_elem(t.element_type());
        Some(if s.is_empty() || lanes(t) == 1 { e } else { vec_of(lanes(t), e) })
    }

    /// 向量值 `v` 物化成转换后的类型 `to`（同上游目标物化 `vectorToSingleElement` / `vectorToVector`）
    fn vector_cast(b: &mut Build<'_, '_>, v: ValueId, to: &Type<'static>, mut c: Cursor) -> ValueId {
        let t = b.ty(v);
        let e = t.element_type().clone();
        if to.shape().is_none() {
            let rank = t.shape().map_or(0, <[Dim]>::len);
            let mut x = c.put(b, &vector::ExtractOp { source: v, static_position: Attribute::dense_array(64, &alloc::vec![0i64; rank]), result: b.ssa.interners().legacy_ty(&e), ..Default::default() });
            if matches!(e, Type::Index) {
                let h = b.ssa.interners().legacy_ty(&to);
                x = c.put(b, &arith::IndexCastUI { input: x, out: h, ..Default::default() });
            } else if &e != to {
                let h = b.ssa.interners().legacy_ty(&to);
                x = c.put(b, &arith::Bitcast { input: x, out: h, ..Default::default() });
            }
            return x;
        }
        let mut x = v;
        if t.shape() != to.shape() {
            x = c.put(b, &vector::ShapeCastOp { source: x, result: b.ssa.interners().legacy_ty(&vec_of(lanes(to), e.clone())), ..Default::default() });
        }
        if &e != to.element_type() {
            x = c.put(b, &vector::BitCastOp { source: x, result: b.ssa.interners().legacy_ty(&to), ..Default::default() });
        }
        x
    }

    /// memref → 基址 + 偏移字节数（同上游 `memrefToIntMaterializationCast`）
    fn memref_addr(&self, b: &mut Build<'_, '_>, v: ValueId, m: &MemRefType<'_, '_>) -> Option<ValueId> {
        let shared = m.memory_space().is_some_and(|s| {
            s.as_i64() == Some(3) || matches!(s.enum_word(), Some("shared" | "workgroup"))
        });
        let to = if shared { Type::int(32) } else { self.index.clone() };
        let elem_bytes = bits(m.elem()) / 8;
        let off = m.strides_and_offset().map(|(_, o)| o).filter(|&o| o != Dim::DYNAMIC);
        let mut c = Cursor::after_def(b, v);
        let (addr, offset) = match off {
            Some(off) => {
                let addr = c.put(b, &memref::ExtractAlignedPointerAsIndexOp { source: v, aligned_pointer: Ty::INDEX, ..Default::default() });
                (addr, c.put(b, &arith::Constant { value: Attribute::index(off), result: Ty::INDEX, ..Default::default() }))
            }
            None => {
                // 偏移是动态的：取步长元数据里的基缓冲与偏移
                let rank = m.dims()?.len();
                let space = m.memory_space().map_or_else(String::new, |s| format!(", {s}"));
                let base_ty = mlirformat::Cursor::fixed_type(&format!("memref<{}{space}>", m.elem()));
                let meta = ExtractStridedMetadataOp { source: v, base_buffer: b.ssa.interners().legacy_ty(&base_ty), offset: b.ssa.interners().legacy_ty(&Type::Index), sizes: alloc::vec![b.ssa.interners().legacy_ty(&Type::Index); rank], strides: alloc::vec![b.ssa.interners().legacy_ty(&Type::Index); rank], ..Default::default() };
                let o = b.op(&meta, c.at);
                c.at = At::After(o);
                let (buf, offset) = (b.ssa.op(o).result(0), b.ssa.op(o).result(1));
                (c.put(b, &memref::ExtractAlignedPointerAsIndexOp { source: buf, aligned_pointer: Ty::INDEX, ..Default::default() }), offset)
            }
        };
        let h = b.ssa.interners().legacy_ty(&to);
        let a = c.put(b, &arith::IndexCastUI { input: addr, out: h, ..Default::default() });
        let h = b.ssa.interners().legacy_ty(&to);
        let o = c.put(b, &arith::IndexCastUI { input: offset, out: h, ..Default::default() });
        let bs = c.put(b, &arith::Constant { value: Attribute::of_int(elem_bytes.into(), to.clone()), result: b.ssa.interners().legacy_ty(&to), ..Default::default() });
        let h = b.ssa.interners().legacy_ty(&to);
        let bo = c.put(b, &arith::MulI { lhs: o, rhs: bs, result: h, ..Default::default() });
        let h = b.ssa.interners().legacy_ty(&to);
        Some(c.put(b, &arith::AddI { lhs: a, rhs: bo, result: h, ..Default::default() }))
    }

    /// 用转换后的值 `new` 替换 `o` 的结果：类型不同的给剩下的使用者转回原类型（同上游源物化
    /// `singleElementToVector` / `vectorToVector`）
    fn replace(b: &mut Build<'_, '_>, o: OpId, new: ValueId) {
        let old = b.ssa.op(o).result(0);
        let (ot, nt) = (b.ty(old), b.ty(new));
        let at = At::Before(o);
        let v = if ot == nt || ot.shape().is_none() {
            new
        } else if nt.shape().is_none() {
            let oe = ot.element_type().clone();
            let mut x = new;
            if matches!(oe, Type::Index) {
                x = b.value(&arith::IndexCastUI { input: x, out: Ty::INDEX, ..Default::default() }, at);
            } else if oe != nt {
                x = b.value(&arith::Bitcast { input: x, out: b.ssa.interners().legacy_ty(&oe), ..Default::default() }, at);
            }
            b.value(&vector::BroadcastOp { source: x, vector: b.ssa.interners().legacy_ty(&ot), ..Default::default() }, at)
        } else {
            let mut x = new;
            if ot.shape() != nt.shape() {
                x = b.value(&vector::ShapeCastOp { source: x, result: b.ssa.interners().legacy_ty(&Type::vector(&ot.dims().unwrap_or_default(), &[], nt.element_type().clone())), ..Default::default() }, at);
            }
            if ot.element_type() != nt.element_type() {
                x = b.value(&vector::BitCastOp { source: x, result: b.ssa.interners().legacy_ty(&ot), ..Default::default() }, at);
            }
            x
        };
        b.ssa.op_mut(o).replace(&[v]);
    }
}

/// `xegpu.cache_hint` 的取值
fn hint(a: &Option<Attribute<'_>>) -> Option<String> {
    a.as_ref().and_then(|a| a.inner()).map(|s| String::from(s.trim()))
}

/// 读的缓存控制（同上游 `translateLoadXeGPUCacheHint`）
fn load_cc(l1: &Option<Attribute<'_>>, l3: &Option<Attribute<'_>>) -> Attribute<'static> {
    let (l1, l3) = (hint(l1), hint(l3));
    let s = if l1.is_none() && l3.is_none() {
        "Use_Default"
    } else {
        let l3c = l3.as_deref().unwrap_or("cached") == "cached";
        match l1.as_deref().unwrap_or("cached") {
            "uncached" => if l3c { "L1uc_L2uc_L3c" } else { "L1uc_L2uc_L3uc" },
            "streaming" => if l3c { "L1s_L2uc_L3c" } else { "L1s_L2uc_L3uc" },
            "read_invalidate" => "ir",
            _ => if l3c { "L1c_L2uc_L3c" } else { "L1c_L2uc_L3uc" },
        }
    };
    ext("xevm.load_cache_control", &format!("<{s}>"))
}

/// 写的缓存控制（同上游 `translateStoreXeGPUCacheHint`）
fn store_cc(l1: &Option<Attribute<'_>>, l3: &Option<Attribute<'_>>) -> Attribute<'static> {
    let (l1, l3) = (hint(l1), hint(l3));
    let s = if l1.is_none() && l3.is_none() {
        String::from("Use_Default")
    } else {
        let l3s = if l3.as_deref().unwrap_or("write_back") == "uncached" { "uc" } else { "wb" };
        let l1s = match l1.as_deref().unwrap_or("uncached") {
            "streaming" => "s",
            "write_back" => "wb",
            "write_through" => "wt",
            _ => "uc",
        };
        format!("L1{l1s}_L2uc_L3{l3s}")
    };
    ext("xevm.store_cache_control", &format!("<{s}>"))
}
