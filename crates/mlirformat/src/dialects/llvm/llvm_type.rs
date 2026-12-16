//! llvm 方言类型的结构化查询（`!llvm.ptr<n>` 的地址空间、`!llvm.array<n x T>` 的长度与元素、`!llvm.func` 是否变参）：llvm 类型在 [`Type`] 里存成
//! 名字 + 尖括号正文（[`Type::Extended`]），读正文的逻辑只在这里

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Type;

/// llvm 方言类型的查询，实现在 [`Type`] 上。
///
/// 为什么是方言层的 trait、不是 [`Type`] 的固有方法：mlircontext 的 [`Type`] 不认识任何方言类型，llvm 的类型在那里只是
/// 通用的 [`Type::Extended`]（名字 + 尖括号正文）；"`llvm.ptr` 的正文是地址空间、`llvm.array` 的正文是 `n x T`"这层含义
/// 只有 llvm 方言知道，所以由方言给 [`Type`] 实现查询（数据在 mlircontext，解释在方言），不是另开的视图
pub trait LlvmType {
    /// `!llvm.ptr` / `!llvm.ptr<n>` 的地址空间（`!llvm.ptr` 为 0）；不是 llvm 指针为 `None`
    fn llvm_ptr_space(&self) -> Option<u32>;

    /// `!llvm.array<n x T>` 的长度；不是 llvm 定长数组为 `None`
    fn llvm_array_len(&self) -> Option<u64>;

    /// `!llvm.array<n x T>` 的元素类型 `T`；不是 llvm 定长数组为 `None`
    fn llvm_array_elem(&self) -> Option<Type<'static>>;

    /// `!llvm.func<ret (args)>` 是否变参（参数表最后一项是 `...`）；不是 llvm 函数类型为 `None`
    fn llvm_func_vararg(&self) -> Option<bool>;

    /// `!llvm.struct<..>` 的名字、packed 与字段类型；不是 llvm 结构体、或字段类型读不出时为 `None`
    fn llvm_struct_fields(&self) -> Option<LlvmStruct>;
}

/// `!llvm.struct<["name",] [packed] (T, ..)>` 读出来的结构
pub struct LlvmStruct {
    /// 具名结构体的名字（去掉引号）；字面结构体为 `None`
    pub name: Option<String>,
    pub packed: bool,
    /// 具名结构体写的是 `opaque`（没有字段）
    pub opaque: bool,
    /// 字段类型；`opaque`、只写名字的引用为 `None`
    pub fields: Option<Vec<Type<'static>>>,
}

/// `!llvm.array<len x elem>`
pub struct LlvmArray {
    pub len: u64,
    pub elem: Type<'static>,
}

impl LlvmArray {
    /// 按结构建类型（元素是 llvm 类型时照 llvm 类型体的写法省略 `!llvm.` 前缀）
    pub fn to_type(&self) -> Type<'static> {
        let e = alloc::format!("{}", self.elem);
        let e = e.strip_prefix("!llvm.").unwrap_or(&e);
        crate::text::parse_type(&alloc::format!("!llvm.array<{} x {e}>", self.len)).unwrap_or(Type::NoneType)
    }
}

/// `!llvm.func<ret (args, ...)>`（结果为空时 `void`）
pub struct LlvmFunc {
    pub inputs: Vec<Type<'static>>,
    pub result: Option<Type<'static>>,
    pub variadic: bool,
}

impl LlvmFunc {
    /// 按结构建类型
    pub fn to_type(&self) -> Type<'static> {
        super::common::llvm_func_type(&self.inputs, self.result.as_ref(), self.variadic)
    }
}

impl LlvmStruct {
    /// 按结构建 `!llvm.struct<..>`（字段里的 llvm 类型照 llvm 类型体的写法省略 `!llvm.` 前缀）
    pub fn to_type(&self) -> Type<'static> {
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
                        let s = alloc::format!("{t}");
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
        crate::text::parse_type(&alloc::format!("!llvm.struct<{body}>")).unwrap_or(Type::NoneType)
    }
}

impl LlvmType for Type<'_> {
    fn llvm_ptr_space(&self) -> Option<u32> {
        let e = self.extended().filter(|e| &*e.name == "llvm.ptr")?;
        Some(e.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>')?.trim().parse().ok()).unwrap_or(0))
    }

    fn llvm_array_len(&self) -> Option<u64> {
        let e = self.extended().filter(|e| &*e.name == "llvm.array")?;
        e.body.as_deref()?.trim().strip_prefix('<')?.split_whitespace().next()?.parse().ok()
    }

    fn llvm_array_elem(&self) -> Option<Type<'static>> {
        let e = self.extended().filter(|e| &*e.name == "llvm.array")?;
        let body = e.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
        super::common::llvm_nested_type(body.split_once('x')?.1.trim())
    }

    fn llvm_struct_fields(&self) -> Option<LlvmStruct> {
        let e = self.extended().filter(|e| &*e.name == "llvm.struct")?;
        let body = e.body.as_deref().unwrap_or("").trim();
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
            Some(fs) => Some(super::common::split_top(fs).into_iter().map(super::common::llvm_nested_type).collect::<Option<Vec<_>>>()?),
            None => None,
        };
        Some(LlvmStruct { name, packed, opaque: fields.is_none() && rest == "opaque", fields })
    }

    fn llvm_func_vararg(&self) -> Option<bool> {
        let e = self.extended().filter(|e| &*e.name == "llvm.func")?;
        // 参数表 `(..)` 收在正文末尾；`...` 只能是最后一项，它前面一定是 `,` 或 `(`
        let params = e.body.as_deref()?.trim().strip_suffix('>')?.trim_end().strip_suffix(')')?;
        Some(params.rsplit([',', '(']).next().is_some_and(|a| a.trim() == "..."))
    }
}
