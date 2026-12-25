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

use mlircontext::{Attribute, Dim, FloatKind, OpId, Type, ValueId};
use mlirformat::{SsaCfg, Symbol};
use mlirformat::dialects::llvm::{AddressOfOp, ConstantOp, GlobalOp, InsertValueOp, LlvmType, PtrToIntOp, ReturnOp, SubOp};

use super::{DataReloc, Global, GlobalData, Init, encode_dense};
use crate::{Layout, TargetError};

impl<'a> GlobalData<'a> for GlobalOp {
    fn global(&self, ssa: &SsaCfg<'a>, _: OpId, layout: &Layout) -> Result<Global, TargetError> {
        let err = |why: &str| TargetError::new(format!("llvm.mlir.global @{}：{why}", self.sym_name));
        let ty = &self.global_type;
        let size = size_of(ty, layout).ok_or_else(|| err(&format!("不支持的类型 {ty}")))?;
        let init = if let Some(v) = &self.value {
            let bytes = value_bytes(v, ty, layout).map_err(|e| err(&e))?;
            if bytes.len() as u64 != size {
                return Err(err(&format!("初值 {} 字节，类型 {size} 字节", bytes.len())));
            }
            if !self.constant && bytes.iter().all(|&b| b == 0) { Init::Zero(size) } else { Init::Bytes { bytes, relocs: Vec::new() } }
        } else if let Some(&entry) = ssa.region(self.initializer).blocks().first() {
            let ret = ssa.block(entry).ops().last().and_then(|o| ssa.op(o).get::<ReturnOp>()).ok_or_else(|| err("initializer 没有以 llvm.return 结束"))?;
            let &[v] = ret.arg.as_slice() else { return Err(err("llvm.return 应返回一个值")) };
            let mut bytes = vec![0u8; size as usize];
            let mut relocs = Vec::new();
            eval(ssa, v, ty, 0, &mut bytes, &mut relocs, &InitCx { layout, me: &self.sym_name }).map_err(|e| err(&e))?;
            Init::Bytes { bytes, relocs }
        } else {
            Init::External
        };
        let align = match &self.alignment {
            Some(a @ Attribute::Int { .. }) => a.as_i64().and_then(|v| u64::try_from(v).ok()).ok_or_else(|| err("坏的 alignment"))?,
            _ => 1,
        };
        let section = match &self.section {
            Some(Attribute::Str { lit, .. }) => Some(String::from(&**lit)),
            _ => None,
        };
        Ok(Global::new(String::from(&*self.sym_name), self.linkage(), init, align).read_only(self.constant).section(section).thread_local(self.thread_local_))
    }
}

/// 初值属性 `a`（类型为 `ty`）编码成字节：标量按类型的大小，字符串按字节（`\XX` 转义），其余是 `dense`
fn value_bytes(a: &Attribute<'_>, ty: &Type<'_>, layout: &Layout) -> Result<Vec<u8>, String> {
    let size = || size_of(ty, layout).map(|n| n as usize).ok_or_else(|| format!("不支持的类型 {ty}"));
    let order = |mut b: Vec<u8>| {
        if layout.big_endian {
            b.reverse();
        }
        b
    };
    match a {
        // 整数（含浮点类型的 0x 位型写法）：按初值的字节数读成整数（截到位宽），低位字节就是初值
        Attribute::Int { .. } => {
            let n = size()?;
            let w = u32::try_from(n * 8).map_err(|_| format!("不支持的类型 {ty}"))?;
            let x = a.int_at(&Type::int(w)).ok_or_else(|| format!("坏的整数 {a}"))?.signed();
            Ok(order(x.to_le_bytes()[..n].to_vec()))
        }
        Attribute::Bool(b) => Ok(order({
            let mut v = vec![0u8; size()?];
            v[0] = u8::from(*b);
            v
        })),
        Attribute::Float { .. } => {
            let kind = match size()? {
                2 => FloatKind::F16,
                4 => FloatKind::F32,
                8 => FloatKind::F64,
                n => return Err(format!("{n} 字节的浮点初值不支持")),
            };
            let bits = a.float_at(&Type::Float(kind)).ok_or_else(|| format!("坏的浮点 {a}"))?.bits;
            Ok(order(bits.to_le_bytes()[..size()?].to_vec()))
        }
        Attribute::Str { lit, .. } => unescape(lit),
        a => dense_bytes(a, layout),
    }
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

/// `dense<..> : tensor<N x T>` 编码成字节
fn dense_bytes(a: &Attribute<'_>, layout: &Layout) -> Result<Vec<u8>, String> {
    let Attribute::Builtin { ty: Some(Type::Shaped(s)), .. } = a else { return Err(format!("不支持的初值 {a:?}")) };
    let mut count = 1u64;
    for d in s.shape.as_deref().unwrap_or(&[]) {
        let Dim::Static(n) = d else { return Err("初值的形状不是静态的".into()) };
        count *= u64::try_from(*n).map_err(|_| "负的维度")?;
    }
    encode_dense(a, &s.elem, count, layout).map_err(|e| e.to_string())
}

/// 求初值时不变的东西：目标的布局、正在求的全局量的名字（相对偏移以它为基准）
struct InitCx<'a> {
    layout: &'a Layout,
    me: &'a str,
}

/// 把值 `v`（类型为 `ty`）算出来，写进 `bytes[at..]`；地址记进 `relocs`。
/// 聚合是一条 `insertvalue` 链（一个元素一环，几千上万个元素很常见）：顺着容器走到链头，先写链头，再从里到外写各环放进去的
/// 值，后写的盖住先写的。放进去的值自己也可以是一条链，待写的都放在 `todo` 里，不占线程栈
fn eval(ssa: &SsaCfg<'_>, v: ValueId, ty: &Type<'_>, at: u64, bytes: &mut [u8], relocs: &mut Vec<DataReloc>, cx: &InitCx<'_>) -> Result<(), String> {
    let mut todo = vec![(v, ty.to_static(), at)];
    while let Some((mut v, ty, at)) = todo.pop() {
        while let Some(ins) = ssa.value(v).defining::<InsertValueOp>() {
            let pos = ins.position.ints().ok_or("坏的 position")?;
            let (off, field) = field_at(&ty, &pos, cx.layout).ok_or_else(|| format!("{ty} 里找不到字段 {pos:?}"))?;
            todo.push((ins.value, field, at + off));
            v = ins.container;
        }
        eval_leaf(ssa, v, &ty, at, bytes, relocs, cx)?;
    }
    Ok(())
}

/// [`eval`] 的一个值，不是 `insertvalue`
fn eval_leaf(ssa: &SsaCfg<'_>, v: ValueId, ty: &Type<'_>, at: u64, bytes: &mut [u8], relocs: &mut Vec<DataReloc>, cx: &InitCx<'_>) -> Result<(), String> {
    let Some(op) = ssa.value(v).defining_op() else { return Err("初值用到块参数".into()) };
    match ssa.op(op).name() {
        "llvm.mlir.undef" | "llvm.mlir.zero" | "llvm.mlir.poison" => Ok(()),
        "llvm.mlir.constant" => {
            let c = ssa.op(op).get::<ConstantOp>().ok_or("坏的 llvm.mlir.constant")?;
            let b = value_bytes(&c.value, ty, cx.layout)?;
            let end = at as usize + b.len();
            bytes.get_mut(at as usize..end).ok_or("常量越界")?.copy_from_slice(&b);
            Ok(())
        }
        "llvm.mlir.addressof" => {
            let a = ssa.op(op).get::<AddressOfOp>().ok_or("坏的 llvm.mlir.addressof")?;
            relocs.push(DataReloc::new(at, symbol_of(&a)?, 0));
            Ok(())
        }
        // 相对偏移表的一格：`trunc (sub (ptrtoint @x), (ptrtoint @本全局量)) to i32`（同 LLVM 的相对查找表）。
        // 链接时算 `x + 这一格的偏移 − 这一格的地址`，就是 `x − 表头`
        "llvm.trunc" => {
            let sym = |v: ValueId| {
                let p = ssa.value(v).defining::<PtrToIntOp>()?;
                symbol_of(&ssa.value(p.arg).defining::<AddressOfOp>()?).ok()
            };
            let d = ssa.value(ssa.op(op).operand(0)).defining::<SubOp>().ok_or("initializer 里的 trunc 只认两个地址之差")?;
            let (Some(x), Some(base)) = (sym(d.lhs), sym(d.rhs)) else { return Err("initializer 里的 trunc 只认两个地址之差".into()) };
            if base != cx.me || !matches!(ty, Type::Integer { width: 32, .. }) {
                return Err("地址之差只认减去本全局量自己、截成 i32 的".into());
            }
            relocs.push(DataReloc::pcrel32(at, x, i64::try_from(at).map_err(|_| "偏移太大")?));
            Ok(())
        }
        // 整数当地址：就是那个整数，按指针宽编码。整数只能是常量或零（别的整数运算这里都不认），不会再往下走
        "llvm.inttoptr" => {
            let x = ssa.op(op).operand(0);
            let int = ssa.value(x).ty();
            let n = size_of(int, cx.layout).ok_or_else(|| format!("不支持的类型 {int}"))? as usize;
            let w = cx.layout.ptr_bytes as usize;
            let mut tmp = vec![0u8; n.max(w)];
            eval_leaf(ssa, x, int, 0, &mut tmp, relocs, cx)?;
            bytes.get_mut(at as usize..at as usize + w).ok_or("常量越界")?.copy_from_slice(&tmp[..w]);
            Ok(())
        }
        other => Err(format!("initializer 里不认识 {other}")),
    }
}

/// `addressof` 的符号名；不是裸标识符的名字（`@".str"`）带着引号，去掉（同 `sym_name`）
fn symbol_of(a: &AddressOfOp) -> Result<String, String> {
    let Attribute::SymbolRef(path) = &a.global_name else { return Err("addressof 的不是符号".into()) };
    path.last().map(|s| String::from(s.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(s))).ok_or_else(|| "空的符号".into())
}

/// llvm 类型的字节数：整数、浮点、指针、数组、结构体（有名字的也认；不是 packed 时按自然对齐补齐）
fn size_of(ty: &Type<'_>, layout: &Layout) -> Option<u64> {
    match ty {
        Type::Integer { width, .. } => return Some(u64::from(*width).div_ceil(8).max(1)),
        Type::Float(FloatKind::F16 | FloatKind::BF16) => return Some(2),
        Type::Float(FloatKind::F32) => return Some(4),
        Type::Float(FloatKind::F64) => return Some(8),
        _ if ty.llvm_ptr_space().is_some() => return Some(u64::from(layout.ptr_bytes)),
        _ => {}
    }
    if let Some(n) = ty.llvm_array_len() {
        return Some(n * size_of(&ty.llvm_array_elem()?, layout)?);
    }
    let s = ty.llvm_struct_fields()?;
    let mut off = 0u64;
    for f in s.fields.as_ref()? {
        off = off.next_multiple_of(if s.packed { 1 } else { align_of(f, layout)? }) + size_of(f, layout)?;
    }
    Some(off.next_multiple_of(if s.packed { 1 } else { align_of(ty, layout)? }))
}

/// llvm 类型的对齐（同 LLVM 的 RISC-V 数据布局：整数、浮点按自身大小取 2 的幂，最多 16；指针按指针宽）
fn align_of(ty: &Type<'_>, layout: &Layout) -> Option<u64> {
    if ty.llvm_ptr_space().is_some() {
        return Some(u64::from(layout.ptr_bytes));
    }
    if ty.llvm_array_len().is_some() {
        return align_of(&ty.llvm_array_elem()?, layout);
    }
    if let Some(s) = ty.llvm_struct_fields() {
        if s.packed {
            return Some(1);
        }
        return s.fields?.iter().map(|f| align_of(f, layout)).try_fold(1, |a, b| Some(a.max(b?)));
    }
    Some(size_of(ty, layout)?.next_power_of_two().min(16))
}

/// 聚合类型 `ty` 里按 `pos` 走到的字段：（偏移，字段类型）
fn field_at(ty: &Type<'_>, pos: &[i64], layout: &Layout) -> Option<(u64, Type<'static>)> {
    let mut ty = ty.to_static();
    let mut off = 0u64;
    for &p in pos {
        let p = usize::try_from(p).ok()?;
        let next = if ty.llvm_array_len().is_some() {
            let elem = ty.llvm_array_elem()?;
            off += p as u64 * size_of(&elem, layout)?;
            elem
        } else {
            let s = ty.llvm_struct_fields()?;
            let fields = s.fields?;
            let mut at = 0u64;
            for (i, f) in fields.iter().enumerate() {
                at = at.next_multiple_of(if s.packed { 1 } else { align_of(f, layout)? });
                if i == p {
                    break;
                }
                at += size_of(f, layout)?;
            }
            off += at;
            fields.into_iter().nth(p)?
        };
        ty = next;
    }
    Some((off, ty))
}
