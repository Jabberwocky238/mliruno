//! llvm 方言类型的结构化查询（`!llvm.ptr<n>` 的地址空间、`!llvm.array<n x T>` 的长度与元素、`!llvm.func` 是否变参）：llvm 类型在 [`Type`] 里存成
//! 名字 + 尖括号正文（[`Type::Extended`]），读正文的逻辑只在这里

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Interners, Ty, TypeData};

use crate::Printer;

/// `!llvm.ptr` / `!llvm.ptr<N>`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmPtr {
    /// 地址空间；没写为 0
    pub space: u32,
}

/// 名为 `want` 的方言类型的尖括号正文（没写为空串）；不是这种类型为 `None`
fn body<'t>(t: Ty, want: &str, itn: &'t Interners) -> Option<&'t str> {
    match itn.ty_data(t) {
        TypeData::Extended { name, body, .. } if itn.sym_str(*name) == want => Some(body.map_or("", |b| itn.sym_str(b)).trim()),
        _ => None,
    }
}

impl LlvmPtr {
    /// 不是指针为 `None`
    pub fn of(t: Ty, itn: &Interners) -> Option<Self> {
        let space = body(t, "llvm.ptr", itn)?.strip_prefix('<').and_then(|b| b.strip_suffix('>')?.trim().parse().ok()).unwrap_or(0);
        Some(Self { space })
    }
}

/// `!llvm.struct<["name",] [packed] (T, ..)>` 读出来的结构
pub struct LlvmStruct {
    /// 具名结构体的名字（去掉引号）；字面结构体为 `None`
    pub name: Option<String>,
    pub packed: bool,
    /// 具名结构体写的是 `opaque`（没有字段）
    pub opaque: bool,
    /// 字段类型；`opaque`、只写名字的引用为 `None`
    pub fields: Option<Vec<Ty>>,
}

/// `!llvm.array<len x elem>`
pub struct LlvmArray {
    pub len: u64,
    pub elem: Ty,
}

impl LlvmArray {
    /// 按结构建类型（元素是 llvm 类型时照 llvm 类型体的写法省略 `!llvm.` 前缀）
    pub fn ty(&self, itn: &Interners) -> Ty {
        let e = Printer::type_text(itn, self.elem);
        let e = e.strip_prefix("!llvm.").unwrap_or(&e);
        crate::text::parse_type(itn, &alloc::format!("!llvm.array<{} x {e}>", self.len)).unwrap_or(Ty::NONE)
    }
}

/// `!llvm.func<ret (args, ...)>`（结果为空时 `void`）
pub struct LlvmFunc {
    pub inputs: Vec<Ty>,
    pub result: Option<Ty>,
    pub variadic: bool,
}

impl LlvmFunc {
    /// 按结构建类型
    pub fn ty(&self, itn: &Interners) -> Ty {
        super::common::llvm_func_type(itn, &self.inputs, self.result, self.variadic)
    }
}

impl LlvmStruct {
    /// 按结构建 `!llvm.struct<..>`（字段里的 llvm 类型照 llvm 类型体的写法省略 `!llvm.` 前缀）
    pub fn ty(&self, itn: &Interners) -> Ty {
        let mut body = String::new();
        if let Some(n) = &self.name {
            body.push('"');
            body.push_str(n);
            body.push('"');
        }
        match &self.fields {
            Some(fs) => {
                if self.name.is_some() {
                    body.push_str(", ");
                }
                if self.packed {
                    body.push_str("packed ");
                }
                let fs: Vec<String> = fs
                    .iter()
                    .map(|t| {
                        let s = Printer::type_text(itn, *t);
                        String::from(s.strip_prefix("!llvm.").unwrap_or(&s))
                    })
                    .collect();
                body.push('(');
                body.push_str(&fs.join(", "));
                body.push(')');
            }
            None if self.opaque => body.push_str(", opaque"),
            None => {}
        }
        crate::text::parse_type(itn, &alloc::format!("!llvm.struct<{body}>")).unwrap_or(Ty::NONE)
    }
}

impl LlvmArray {
    /// `!llvm.array<N x T>`；不是数组为 `None`
    pub fn of(t: Ty, itn: &Interners) -> Option<Self> {
        let (len, elem) = body(t, "llvm.array", itn)?.strip_prefix('<')?.strip_suffix('>')?.split_once('x')?;
        Some(Self { len: len.trim().parse().ok()?, elem: super::common::llvm_nested_type(itn, elem.trim())? })
    }
}

impl LlvmFunc {
    /// `!llvm.func<R (T, ..)>`；不是函数类型为 `None`
    pub fn of(t: Ty, itn: &Interners) -> Option<Self> {
        let (inputs, result, variadic) = super::common::llvm_func_parts(itn, t)?;
        Some(Self { inputs, result, variadic })
    }
}

impl LlvmStruct {
    /// `!llvm.struct<..>`；不是结构体为 `None`
    pub fn of(t: Ty, itn: &Interners) -> Option<Self> {
        let body = body(t, "llvm.struct", itn)?;
        let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body).trim();
        let (name, rest) = match body.strip_prefix('"') {
            Some(r) => {
                let end = r.find('"')?;
                let rest = r[end + 1..].trim_start();
                (Some(String::from(&r[..end])), rest.strip_prefix(',').map_or(rest, str::trim_start))
            }
            None => (None, body),
        };
        let (packed, rest) = match rest.strip_prefix("packed") {
            Some(r) => (true, r.trim_start()),
            None => (false, rest),
        };
        let fields = match rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
            Some(fs) => Some(super::common::split_top(fs).into_iter().map(|f| super::common::llvm_nested_type(itn, f)).collect::<Option<Vec<_>>>()?),
            None => None,
        };
        Some(LlvmStruct { name, packed, opaque: fields.is_none() && rest == "opaque", fields })
    }
}
