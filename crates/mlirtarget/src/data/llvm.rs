//! `llvm.mlir.global`：llvm 方言的全局变量 / 常量。
//!
//! - 初值是属性 `value`：`dense<..> : tensor<..>` 按元素编码；标量的整数、浮点、布尔，与字符串（`\XX` 转义）照类型编码。
//! - 初值在 initializer region 里：从 `llvm.return` 的值往回算，认 `llvm.mlir.constant`（`dense`）、
//!   `llvm.mlir.addressof`（成为数据里的地址）、`llvm.mlir.undef` / `llvm.mlir.zero`（零）与
//!   `llvm.inttoptr`（整数按指针宽）、`trunc (sub (ptrtoint @x), (ptrtoint @本全局量)) to i32`（相对偏移）与 `llvm.insertvalue`（按结构体 / 数组的字段偏移放进去；结构体不是 packed 时字段按自然对齐）。
//! - 都没有：外部声明。
//! - `constant` 放只读节；`internal` / `private` 链接为局部符号；对齐取 `alignment`，否则 1。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, OpId, StaticSingleAssignment, Ty, TypeData, TypeTrait, ValueId};
use mlirformat::dialects::llvm::{AddressOfOp, ConstantOp, GlobalOp, InsertValueOp, IntToPtrOp, LlvmArray, LlvmPtr, LlvmStruct, PoisonOp, PtrToIntOp, ReturnOp, SubOp, TruncOp, UndefOp, ZeroOp};
use mlirformat::{ApFloat, ApInt, Const, Printer, Symbol};

use super::{DataReloc, Global, GlobalData, Init, elem_size, encode_dense, push_bits};
use crate::{Layout, TargetError};

impl GlobalData for GlobalOp {
    fn global(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, layout: &Layout) -> Result<Global, TargetError> {
        let ctx = ssa.ctx();
        let err = |why: &str| TargetError::new(format!("llvm.mlir.global @{}：{why}", self.sym_name));
        let ty = self.global_type;
        let size = size_of(ctx, ty, layout).ok_or_else(|| err(&unsupported(ctx, ty)))?;
        let init = if let Some(v) = self.value {
            let bytes = value_bytes(ctx, v, ty, layout).map_err(|e| err(&e))?;
            if bytes.len() as u64 != size {
                return Err(err(&format!("初值 {} 字节，类型 {size} 字节", bytes.len())));
            }
            Init::of_bytes(bytes, self.constant)
        } else if let Some(&entry) = ssa.region(self.initializer).blocks().first() {
            let ret = ssa.block(entry).last_op().and_then(|o| ssa.op(o).get::<ReturnOp>()).ok_or_else(|| err("initializer 没有以 llvm.return 结束"))?;
            let &[v] = ret.arg.as_slice() else { return Err(err("llvm.return 应返回一个值")) };
            let mut bytes = vec![0u8; size as usize];
            let mut relocs = Vec::new();
            eval(ssa, v, ty, &mut bytes, &mut relocs, &InitCx { layout, me: &self.sym_name }).map_err(|e| err(&e))?;
            Init::Bytes { bytes, relocs }
        } else {
            Init::External
        };
        let align = match self.alignment {
            Some(a) => ctx.attr_data(a).as_i64().and_then(|v| u64::try_from(v).ok()).ok_or_else(|| err("坏的 alignment"))?,
            None => 1,
        };
        let section = self.section.and_then(|a| match ctx.attr_data(a) {
            AttrData::Str { text, .. } => Some(String::from(ctx.sym_str(*text))),
            _ => None,
        });
        Ok(Global::new(self.sym_name.as_str(), self.linkage(ctx), init, align).read_only(self.constant).section(section).thread_local(self.thread_local_))
    }
}

fn unsupported(ctx: &Context, ty: Ty) -> String {
    format!("不支持的类型 {}", Printer::type_text(ctx, ty))
}

/// 初值属性 `a`（类型为 `ty`）编码成字节：标量按类型的大小，字符串按字节，其余是稠密常量
fn value_bytes(ctx: &Context, a: Attr, ty: Ty, layout: &Layout) -> Result<Vec<u8>, String> {
    let bad = || format!("{} 不是 {} 的初值", Printer::attr_text(ctx, a), Printer::type_text(ctx, ty));
    let bits = match ctx.attr_data(a) {
        // 字符串里可以有不合 UTF-8 的字节，原样的字节只能从写法里取
        AttrData::Str { text, .. } => return unescape(Printer::quoted(ctx.sym_str(*text)).trim_matches('"')),
        AttrData::Builtin { .. } => return encode_dense(ctx, a, layout).map_err(|e| e.to_string()),
        AttrData::Float { .. } => ApFloat::of_attr(ctx, a, ty).map(|x| u128::from(x.bits)),
        // 类型不是整数的（指针等）按同样大小的整数读
        _ => {
            let size = size_of(ctx, ty, layout).ok_or_else(|| unsupported(ctx, ty))?;
            let int = if matches!(ctx.ty_data(ty), TypeData::Integer { .. }) { ty } else { ctx.int(u32::try_from(size * 8).map_err(|_| bad())?) };
            ApInt::of_attr(ctx, a, int).map(ApInt::bits)
        }
    };
    let size = size_of(ctx, ty, layout).ok_or_else(|| unsupported(ctx, ty))?;
    let mut out = Vec::new();
    push_bits(&mut out, bits.ok_or_else(bad)?, size, layout).ok_or_else(bad)?;
    Ok(out)
}

/// MLIR 字符串字面量的内容（`\XX` 两位十六进制、`\\`、`\"`）还原成字节
fn unescape(s: &str) -> Result<Vec<u8>, String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' {
            out.push(b[i]);
            i += 1;
            continue;
        }
        match b.get(i + 1) {
            Some(&c @ (b'\\' | b'"')) => {
                out.push(c);
                i += 2;
            }
            _ => {
                let h = s.get(i + 1..i + 3).ok_or("字符串末尾的转义不完整")?;
                out.push(u8::from_str_radix(h, 16).map_err(|_| format!("坏的转义 \\{h}"))?);
                i += 3;
            }
        }
    }
    Ok(out)
}

/// 求初值时不变的东西：目标的布局、正在求的全局量的名字（相对偏移以它为基准）
struct InitCx<'a> {
    layout: &'a Layout,
    me: &'a str,
}

/// 把值 `v`（类型为 `ty`）算出来，写进 `bytes[at..]`；地址记进 `relocs`。
/// 聚合是一条 `insertvalue` 链（一个元素一环，几千上万个元素很常见）：顺着容器走到链头，先写链头，再从里到外写各环放进去的
/// 值，后写的盖住先写的。放进去的值自己也可以是一条链，待写的都放在 `todo` 里，不占线程栈
fn eval(ssa: &StaticSingleAssignment<'_>, v: ValueId, ty: Ty, bytes: &mut [u8], relocs: &mut Vec<DataReloc>, cx: &InitCx<'_>) -> Result<(), String> {
    let ctx = ssa.ctx();
    let mut todo = vec![(v, ty, 0)];
    while let Some((mut v, ty, at)) = todo.pop() {
        while let Some(ins) = ssa.value(v).defining::<InsertValueOp>() {
            let pos = Const::ints_of(ctx, ins.position).ok_or("坏的 position")?;
            let (off, field) = field_at(ctx, ty, &pos, cx.layout).ok_or_else(|| format!("{} 里找不到字段 {pos:?}", Printer::type_text(ctx, ty)))?;
            todo.push((ins.value, field, at + off));
            v = ins.container;
        }
        eval_leaf(ssa, v, ty, at, bytes, relocs, cx)?;
    }
    Ok(())
}

/// [`eval`] 的一个值，不是 `insertvalue`
fn eval_leaf(ssa: &StaticSingleAssignment<'_>, v: ValueId, ty: Ty, at: u64, bytes: &mut [u8], relocs: &mut Vec<DataReloc>, cx: &InitCx<'_>) -> Result<(), String> {
    let ctx = ssa.ctx();
    let op = ssa.op(ssa.value(v).defining_op().ok_or("初值用到块参数")?);
    let mut put = |b: &[u8]| -> Result<(), String> {
        bytes.get_mut(at as usize..at as usize + b.len()).ok_or("常量越界")?.copy_from_slice(b);
        Ok(())
    };
    if op.is::<UndefOp>() || op.is::<ZeroOp>() || op.is::<PoisonOp>() {
        return Ok(());
    }
    if let Some(c) = op.get::<ConstantOp>() {
        return put(&value_bytes(ctx, c.value, ty, cx.layout)?);
    }
    if let Some(a) = op.get::<AddressOfOp>() {
        relocs.push(DataReloc::new(at, symbol_of(ctx, &a).ok_or("addressof 的不是符号")?, 0));
        return Ok(());
    }
    // 相对偏移表的一格：`trunc (sub (ptrtoint @x), (ptrtoint @本全局量)) to i32`（同 LLVM 的相对查找表）。
    // 链接时算 `x + 这一格的偏移 − 这一格的地址`，就是 `x − 表头`
    if let Some(t) = op.get::<TruncOp>() {
        let sym = |v: ValueId| symbol_of(ctx, &ssa.value(ssa.value(v).defining::<PtrToIntOp>()?.arg).defining::<AddressOfOp>()?);
        let (x, base) = ssa.value(t.arg).defining::<SubOp>().and_then(|d| Some((sym(d.lhs)?, sym(d.rhs)?))).ok_or("initializer 里的 trunc 只认两个地址之差")?;
        if base != cx.me || !ctx.ty_data(ty).is_int(32) {
            return Err("地址之差只认减去本全局量自己、截成 i32 的".into());
        }
        relocs.push(DataReloc::pcrel32(at, x, i64::try_from(at).map_err(|_| "偏移太大")?));
        return Ok(());
    }
    // 整数当地址：就是那个整数，按指针宽编码。整数只能是常量或零（别的整数运算这里都不认），不会再往下走
    if let Some(p) = op.get::<IntToPtrOp>() {
        let int = ssa.value(p.arg).ty();
        let n = size_of(ctx, int, cx.layout).ok_or_else(|| unsupported(ctx, int))? as usize;
        let w = cx.layout.ptr_bytes as usize;
        let mut tmp = vec![0u8; n.max(w)];
        eval_leaf(ssa, p.arg, int, 0, &mut tmp, relocs, cx)?;
        return put(&tmp[..w]);
    }
    Err(format!("initializer 里不认识 {}", op.name()))
}

/// `addressof` 的符号名
pub(crate) fn symbol_of<'t>(ctx: &'t Context, a: &AddressOfOp) -> Option<&'t str> {
    let AttrData::SymbolRef(path) = ctx.attr_data(a.global_name) else { return None };
    path.last().map(|&s| ctx.sym_str(s))
}

/// llvm 类型的字节数：整数、浮点、指针、数组、结构体（有名字的也认；不是 packed 时按自然对齐补齐）
fn size_of(ctx: &Context, ty: Ty, layout: &Layout) -> Option<u64> {
    if let Some(n) = elem_size(ctx, ty, layout) {
        return Some(n);
    }
    if LlvmPtr::of(ty, ctx).is_some() {
        return Some(u64::from(layout.ptr_bytes));
    }
    if let Some(a) = LlvmArray::of(ty, ctx) {
        return Some(a.len * size_of(ctx, a.elem, layout)?);
    }
    let s = LlvmStruct::of(ty, ctx)?;
    let mut off = 0u64;
    for &f in s.fields.as_ref()? {
        off = off.next_multiple_of(if s.packed { 1 } else { align_of(ctx, f, layout)? }) + size_of(ctx, f, layout)?;
    }
    Some(off.next_multiple_of(if s.packed { 1 } else { align_of(ctx, ty, layout)? }))
}

/// llvm 类型的对齐（同 LLVM 的 RISC-V 数据布局：整数、浮点按自身大小取 2 的幂，最多 16；指针按指针宽）
fn align_of(ctx: &Context, ty: Ty, layout: &Layout) -> Option<u64> {
    if let Some(a) = LlvmArray::of(ty, ctx) {
        return align_of(ctx, a.elem, layout);
    }
    if let Some(s) = LlvmStruct::of(ty, ctx) {
        if s.packed {
            return Some(1);
        }
        return s.fields?.iter().map(|&f| align_of(ctx, f, layout)).try_fold(1, |a, b| Some(a.max(b?)));
    }
    Some(size_of(ctx, ty, layout)?.next_power_of_two().min(16))
}

/// 聚合类型 `ty` 里按 `pos` 走到的字段：（偏移，字段类型）
fn field_at(ctx: &Context, mut ty: Ty, pos: &[i64], layout: &Layout) -> Option<(u64, Ty)> {
    let mut off = 0u64;
    for &p in pos {
        let p = usize::try_from(p).ok()?;
        if let Some(a) = LlvmArray::of(ty, ctx) {
            off += p as u64 * size_of(ctx, a.elem, layout)?;
            ty = a.elem;
            continue;
        }
        let s = LlvmStruct::of(ty, ctx)?;
        let fields = s.fields?;
        let mut at = 0u64;
        for (i, &f) in fields.iter().enumerate() {
            at = at.next_multiple_of(if s.packed { 1 } else { align_of(ctx, f, layout)? });
            if i == p {
                break;
            }
            at += size_of(ctx, f, layout)?;
        }
        off += at;
        ty = *fields.get(p)?;
    }
    Some((off, ty))
}
