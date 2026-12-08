//! `llvm.mlir.global`：llvm 方言的全局变量 / 常量。
//!
//! - 初值是属性 `value`：`dense<..> : tensor<..>` 按元素编码；标量的整数、浮点、布尔，与字符串（`\XX` 转义）照类型编码。
//! - 初值在 initializer region 里：从 `llvm.return` 的值往回算，认 `llvm.mlir.constant`（`dense`）、
//!   `llvm.mlir.addressof`（成为数据里的地址）、`llvm.mlir.undef` / `llvm.mlir.zero`（零）与
//!   `llvm.insertvalue`（按 packed 结构体 / 数组的字段偏移放进去）。
//! - 都没有：外部声明。
//! - `constant` 放只读节；`internal` / `private` 链接为局部符号；对齐取 `alignment`，否则 1。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, OpId, Type, ValueId};
use mlirformat::{SsaCfg, Symbol};
use mlirformat::dialects::llvm::{AddressOfOp, ConstantOp, GlobalOp, InsertValueOp, ReturnOp};

use super::{DataReloc, Global, GlobalData, Init, encode_dense};
use crate::{Layout, TargetError};

impl<'a> GlobalData<'a> for GlobalOp {
    fn global(&self, ssa: &SsaCfg<'a>, _: OpId, layout: &Layout) -> Result<Global, TargetError> {
        let err = |why: &str| TargetError::new(format!("llvm.mlir.global @{}：{why}", self.sym_name));
        let ty = self.global_type.to_string();
        let size = size_of(&ty, layout).ok_or_else(|| err(&format!("不支持的类型 {ty}")))?;
        let init = if let Some(v) = &self.value {
            let bytes = value_bytes(v, &ty, layout).map_err(|e| err(&e))?;
            if bytes.len() as u64 != size {
                return Err(err(&format!("初值 {} 字节，类型 {size} 字节", bytes.len())));
            }
            if !self.constant && bytes.iter().all(|&b| b == 0) { Init::Zero(size) } else { Init::Bytes { bytes, relocs: Vec::new() } }
        } else if let Some(&entry) = ssa.region(self.initializer).blocks().first() {
            let ret = ssa.block(entry).ops().last().and_then(|o| ssa.op(o).get::<ReturnOp>()).ok_or_else(|| err("initializer 没有以 llvm.return 结束"))?;
            let &[v] = ret.arg.as_slice() else { return Err(err("llvm.return 应返回一个值")) };
            let mut bytes = vec![0u8; size as usize];
            let mut relocs = Vec::new();
            eval(ssa, v, &ty, 0, &mut bytes, &mut relocs, layout).map_err(|e| err(&e))?;
            Init::Bytes { bytes, relocs }
        } else {
            Init::External
        };
        let align = match &self.alignment {
            Some(Attribute::Int { lit, .. }) => lit.parse().map_err(|_| err("坏的 alignment"))?,
            _ => 1,
        };
        let section = match &self.section {
            Some(Attribute::Str { lit, .. }) => Some(String::from(&**lit)),
            _ => None,
        };
        Ok(Global {
            name: String::from(&*self.sym_name),
            linkage: self.linkage(),
            init,
            align,
            read_only: self.constant,
            section,
        })
    }
}

/// 初值属性 `a`（类型的文字为 `ty`）编码成字节：标量按类型的大小，字符串按字节（`\XX` 转义），其余是 `dense`
fn value_bytes(a: &Attribute<'_>, ty: &str, layout: &Layout) -> Result<Vec<u8>, String> {
    let size = || size_of(ty, layout).map(|n| n as usize).ok_or_else(|| format!("不支持的类型 {ty}"));
    let order = |mut b: Vec<u8>| {
        if layout.big_endian {
            b.reverse();
        }
        b
    };
    match a {
        Attribute::Int { lit, .. } => {
            let x: i128 = match lit.strip_prefix("0x") {
                Some(h) => u128::from_str_radix(h, 16).map(|u| u as i128),
                None => lit.parse(),
            }
            .map_err(|_| format!("坏的整数 {lit}"))?;
            Ok(order(x.to_le_bytes()[..size()?].to_vec()))
        }
        Attribute::Bool(b) => Ok(order({
            let mut v = vec![0u8; size()?];
            v[0] = u8::from(*b);
            v
        })),
        Attribute::Float { lit, .. } => {
            let bits: u64 = match (lit.strip_prefix("0x"), size()?) {
                (Some(h), _) => u64::from_str_radix(h, 16).map_err(|_| format!("坏的浮点 {lit}"))?,
                (None, 4) => u64::from(lit.parse::<f32>().map_err(|_| format!("坏的浮点 {lit}"))?.to_bits()),
                (None, 8) => lit.parse::<f64>().map_err(|_| format!("坏的浮点 {lit}"))?.to_bits(),
                (None, n) => return Err(format!("{n} 字节的浮点初值不支持")),
            };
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

/// 把值 `v`（类型的文字为 `ty`）算出来，写进 `bytes[at..]`；地址记进 `relocs`
fn eval(ssa: &SsaCfg<'_>, v: ValueId, ty: &str, at: u64, bytes: &mut [u8], relocs: &mut Vec<DataReloc>, layout: &Layout) -> Result<(), String> {
    let Some(op) = ssa.value(v).defining_op() else { return Err("初值用到块参数".into()) };
    match ssa.op(op).name() {
        "llvm.mlir.undef" | "llvm.mlir.zero" | "llvm.mlir.poison" => Ok(()),
        "llvm.mlir.constant" => {
            let c = ssa.op(op).get::<ConstantOp>().ok_or("坏的 llvm.mlir.constant")?;
            let b = value_bytes(&c.value, ty, layout)?;
            let end = at as usize + b.len();
            bytes.get_mut(at as usize..end).ok_or("常量越界")?.copy_from_slice(&b);
            Ok(())
        }
        "llvm.mlir.addressof" => {
            let a = ssa.op(op).get::<AddressOfOp>().ok_or("坏的 llvm.mlir.addressof")?;
            let Attribute::SymbolRef(path) = &a.global_name else { return Err("addressof 的不是符号".into()) };
            // 不是裸标识符的名字（`@".str"`）带着引号，去掉（同 `sym_name`）
            let symbol = path.last().map(|s| String::from(s.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(s))).ok_or("空的符号")?;
            relocs.push(DataReloc { offset: at, symbol, addend: 0 });
            Ok(())
        }
        "llvm.insertvalue" => {
            let ins = ssa.op(op).get::<InsertValueOp>().ok_or("坏的 llvm.insertvalue")?;
            let pos = ins.position.dense_values().ok_or("坏的 position")?;
            eval(ssa, ins.container, ty, at, bytes, relocs, layout)?;
            let (off, field) = field_at(ty, &pos, layout).ok_or_else(|| format!("{ty} 里找不到字段 {pos:?}"))?;
            eval(ssa, ins.value, &field, at + off, bytes, relocs, layout)
        }
        other => Err(format!("initializer 里不认识 {other}")),
    }
}

/// llvm 类型（文字）的字节数：整数、浮点、指针、数组、packed 结构体。嵌在别的 llvm 类型里的类型不带 `!llvm.`
/// 前缀（`!llvm.array<4 x array<5 x i16>>`），两种写法都认
fn size_of(ty: &str, layout: &Layout) -> Option<u64> {
    let ty = ty.trim();
    match ty.strip_prefix("!llvm.").unwrap_or(ty) {
        "ptr" => return Some(u64::from(layout.ptr_bytes)),
        "f16" | "bf16" => return Some(2),
        "f32" => return Some(4),
        "f64" => return Some(8),
        _ => {}
    }
    if let Some(w) = ty.strip_prefix('i').and_then(|w| w.parse::<u64>().ok()) {
        return Some(w.div_ceil(8).max(1));
    }
    if let Some((n, elem)) = array(ty) {
        return Some(n * size_of(elem, layout)?);
    }
    let fields = packed(ty)?;
    fields.iter().map(|f| size_of(f, layout)).sum()
}

/// `!llvm.array<N x T>` → (N, T)
fn array(ty: &str) -> Option<(u64, &str)> {
    let ty = ty.trim();
    let body = ty.strip_prefix("!llvm.").unwrap_or(ty).strip_prefix("array<")?.strip_suffix('>')?;
    let (n, elem) = body.split_once(" x ")?;
    Some((n.trim().parse().ok()?, elem.trim()))
}

/// `!llvm.struct<packed (A, B, ..)>` → 各字段（只认 packed：字段间没有填充）
fn packed(ty: &str) -> Option<Vec<&str>> {
    let ty = ty.trim();
    let body = ty.strip_prefix("!llvm.").unwrap_or(ty).strip_prefix("struct<packed (")?.strip_suffix(")>")?;
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    for (i, c) in body.char_indices() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(body[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    if !body.trim().is_empty() {
        out.push(body[start..].trim());
    }
    Some(out)
}

/// 聚合类型 `ty` 里按 `pos` 走到的字段：（偏移，字段类型）
fn field_at(ty: &str, pos: &[i64], layout: &Layout) -> Option<(u64, String)> {
    let mut ty = String::from(ty);
    let mut off = 0u64;
    for &p in pos {
        let p = usize::try_from(p).ok()?;
        let next = if let Some((_, elem)) = array(&ty) {
            off += p as u64 * size_of(elem, layout)?;
            String::from(elem)
        } else {
            let fields = packed(&ty)?;
            for f in &fields[..p] {
                off += size_of(f, layout)?;
            }
            String::from(*fields.get(p)?)
        };
        ty = next;
    }
    Some((off, ty))
}
