//! `#sparse_tensor.encoding<{ .. }>`（MLIR 的 `SparseTensorEncodingAttr`）：读成结构，按上游的规整形式打印。
//!
//! ```text
//! <{ map = [s0, ..] {l0, ..} (d0 : #sparse_tensor<slice(..)>, d1) -> (l0 = d0 floordiv 2 : compressed(nonunique), ..),
//!    posWidth = 32, crdWidth = 32, explicitVal = 1.0 : f32, implicitVal = 0.0 : f32 }>
//! ```
//!
//! map 里的维、符号、层可以起任意名字，读入时换成 `d<i>` / `s<i>`；打印同上游 `print`：`<{ map = [s..](d..) -> (表达式 : 层类型, ..)`，
//! 再只写非缺省的 `posWidth` / `crdWidth` / `explicitVal` / `implicitVal`。

use mlircontext::{Attr, AttrData, AttrTrait, Context, Slot, Ty};

use crate::{AffineExpr, AffineMap, Cursor, ParseError, Printer, PropValue, mlir};

/// 层的存储格式（上游 `LevelFormat`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelFormat {
    Dense,
    Batch,
    Compressed,
    LooseCompressed,
    Singleton,
    /// `structured[n, m]`
    NOutOfM(u32, u32),
}

/// 层类型：格式与非缺省性质（上游 `LevelType`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelType {
    pub format: LevelFormat,
    pub nonunique: bool,
    pub nonordered: bool,
    pub soa: bool,
}

impl LevelType {
    fn read(text: &str) -> Option<Self> {
        let text = text.trim();
        let (head, props) = match text.find('(') {
            Some(i) => (text[..i].trim(), Some(text[i + 1..].trim().strip_suffix(')')?)),
            None => (text, None),
        };
        let format = match head {
            "dense" => LevelFormat::Dense,
            "batch" => LevelFormat::Batch,
            "compressed" => LevelFormat::Compressed,
            "loose_compressed" => LevelFormat::LooseCompressed,
            "singleton" => LevelFormat::Singleton,
            h => {
                let nm = h.strip_prefix("structured")?.trim().strip_prefix('[')?.strip_suffix(']')?;
                let (n, m) = nm.split_once(',')?;
                LevelFormat::NOutOfM(n.trim().parse().ok()?, m.trim().parse().ok()?)
            }
        };
        let mut t = LevelType { format, nonunique: false, nonordered: false, soa: false };
        for p in props.into_iter().flat_map(|p| p.split(',')).map(str::trim).filter(|p| !p.is_empty()) {
            match p {
                "nonunique" => t.nonunique = true,
                "nonordered" => t.nonordered = true,
                "soa" => t.soa = true,
                _ => return None,
            }
        }
        Some(t)
    }

    /// 上游 `toMLIRString`
    pub fn show(&self) -> String {
        let mut s = String::from(match self.format {
            LevelFormat::Dense => "dense",
            LevelFormat::Batch => "batch",
            LevelFormat::Compressed => "compressed",
            LevelFormat::LooseCompressed => "loose_compressed",
            LevelFormat::Singleton => "singleton",
            LevelFormat::NOutOfM(..) => "structured",
        });
        if let LevelFormat::NOutOfM(n, m) = self.format {
            s.push_str(&format!("[{n}, {m}]"));
        }
        let props: Vec<&str> = [(self.nonunique, "nonunique"), (self.nonordered, "nonordered"), (self.soa, "soa")].iter().filter(|p| p.0).map(|p| p.1).collect();
        if !props.is_empty() {
            s.push_str(&format!("({})", props.join(", ")));
        }
        s
    }

    /// 带坐标数组的层（compressed / loose_compressed / singleton / n-out-of-m）
    pub fn has_coordinates(&self) -> bool {
        !matches!(self.format, LevelFormat::Dense | LevelFormat::Batch)
    }

    /// 带位置数组的层（compressed / loose_compressed）
    pub fn has_positions(&self) -> bool {
        matches!(self.format, LevelFormat::Compressed | LevelFormat::LooseCompressed)
    }
}

/// 存成一个整数：格式、`structured[n, m]` 的两个数、三个性质
impl PropValue for LevelType {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        let bits = a.and_then(|a| ctx.attr_data(a).as_i64()).ok_or(())?;
        let field = |shift: u32| ((bits >> shift) & 0xff_ffff) as u32;
        let format = match bits & 0xf {
            0 => LevelFormat::Dense,
            1 => LevelFormat::Batch,
            2 => LevelFormat::Compressed,
            3 => LevelFormat::LooseCompressed,
            4 => LevelFormat::Singleton,
            5 => LevelFormat::NOutOfM(field(8), field(32)),
            _ => return Err(()),
        };
        Ok(Self { format, nonunique: bits & 0x10 != 0, nonordered: bits & 0x20 != 0, soa: bits & 0x40 != 0 })
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        let format = match self.format {
            LevelFormat::Dense => 0,
            LevelFormat::Batch => 1,
            LevelFormat::Compressed => 2,
            LevelFormat::LooseCompressed => 3,
            LevelFormat::Singleton => 4,
            LevelFormat::NOutOfM(n, m) => 5 | i64::from(n) << 8 | i64::from(m) << 32,
        };
        let value = format | i64::from(self.nonunique) << 4 | i64::from(self.nonordered) << 5 | i64::from(self.soa) << 6;
        Some(ctx.attr(AttrData::Int { value, ty: None }))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        let at = p.pos();
        p.ident()?;
        if p.at(b'[') {
            p.group_text()?;
        }
        if p.at(b'(') {
            p.group_text()?;
        }
        let end = p.pos();
        p.seek(at);
        let text = p.text_until(end);
        Self::read(text).map_or_else(|| p.err("invalid level type"), Ok)
    }

    fn print(&self, _: &Context, _: &Slot) -> String {
        self.show()
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Self { format: LevelFormat::Dense, nonunique: false, nonordered: false, soa: false }
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.ws();
        p.peek().is_some_and(|c| c.is_ascii_alphabetic())
    }
}

/// 一维的切片 `#sparse_tensor<slice(1, 4, 1)>`（偏移、大小、步长）；`?` 是动态的
#[mlir::attr(
    "sparse_tensor.slice",
    format = custom
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DimSlice {
    pub offset: Option<i64>,
    pub size: Option<i64>,
    pub stride: Option<i64>,
}

impl Default for DimSlice {
    fn default() -> Self {
        Self { offset: Some(0), size: None, stride: Some(1) }
    }
}

impl DimSlice {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        let item = |p: &mut Cursor<'_, '_>| if p.eat("?") { Ok(None) } else { p.number().map(Some) };
        p.expect("(")?;
        let offset = item(p)?;
        p.expect(",")?;
        let size = item(p)?;
        p.expect(",")?;
        let stride = item(p)?;
        p.expect(")")?;
        Ok(Self { offset, size, stride })
    }

    fn print(&self, _: &Context, out: &mut String) {
        let text = |x: Option<i64>| x.map_or_else(|| String::from("?"), |x| format!("{x}"));
        out.push_str(&format!("({}, {}, {})", text(self.offset), text(self.size), text(self.stride)));
    }
}

/// 稀疏存储的字段种类（上游 `SparseTensorFieldKind`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Positions,
    Coordinates,
    Values,
    Specifier,
}

/// 编码
#[mlir::attr(
    "sparse_tensor.encoding",
    format = custom
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SparseEncoding {
    /// 维到层的映射（维为 `d<i>`、符号为 `s<i>`）
    pub dim_to_lvl: AffineMap,
    pub lvl_types: Vec<LevelType>,
    /// 各维的切片；都没写时为空
    pub dim_slices: Vec<DimSlice>,
    pub pos_width: u32,
    pub crd_width: u32,
    /// 显式存的值都是它
    pub explicit_val: Option<Attr>,
    /// 没存的值是它
    pub implicit_val: Option<Attr>,
}

/// 在顶层（不在括号里）按 `sep` 切开
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
    let mut prev = ' ';
    for (i, c) in s.char_indices() {
        let arrow = c == '>' && prev == '-';
        prev = c;
        match c {
            '>' if arrow => {}
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            c if c == sep && depth == 0 => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// 去掉开头的一对括号 `open`..`close`，返回（里面, 剩下）
fn take_group(s: &str, open: char, close: char) -> Option<(&str, &str)> {
    let s = s.trim_start();
    if !s.starts_with(open) {
        return None;
    }
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some((&s[1..i], &s[i + 1..]));
            }
        }
    }
    None
}

/// 把表达式里的名字换成 `d<i>` / `s<i>`（按词换）
fn rename(expr: &str, dims: &[String], syms: &[String]) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |w: &mut String, out: &mut String| {
        if let Some(i) = dims.iter().position(|d| d == w) {
            out.push_str(&format!("d{i}"));
        } else if let Some(i) = syms.iter().position(|d| d == w) {
            out.push_str(&format!("s{i}"));
        } else {
            out.push_str(w);
        }
        w.clear();
    };
    for c in expr.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

impl SparseEncoding {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        let body = p.group_text()?;
        Self::read(p.ctx(), body).map_or_else(|| p.err("invalid sparse tensor encoding"), Ok)
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&self.show(ctx));
    }

    /// 读 `<{ .. }>` 正文；不合语法为 `None`
    fn read(ctx: &Context, body: &str) -> Option<Self> {
        let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?.trim().strip_prefix('{')?.strip_suffix('}')?;
        let mut enc = SparseEncoding::default();
        for item in split_top(inner, ',').into_iter().map(str::trim).filter(|s| !s.is_empty()) {
            let (key, value) = item.split_once('=')?;
            let value = value.trim();
            match key.trim() {
                "map" => enc.parse_map(ctx, value)?,
                "posWidth" => enc.pos_width = value.parse().ok()?,
                "crdWidth" => enc.crd_width = value.parse().ok()?,
                "explicitVal" => enc.explicit_val = Some(Cursor::parse_attr(ctx, value).ok()?),
                "implicitVal" => enc.implicit_val = Some(Cursor::parse_attr(ctx, value).ok()?),
                _ => return None,
            }
        }
        Some(enc)
    }

    /// `[syms] {lvls} (dims) -> (levels)`
    fn parse_map(&mut self, ctx: &Context, text: &str) -> Option<()> {
        let mut rest = text;
        let mut syms: Vec<String> = Vec::new();
        if let Some((s, r)) = take_group(rest, '[', ']') {
            syms = split_top(s, ',').into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            rest = r;
        }
        if let Some((_, r)) = take_group(rest, '{', '}') {
            rest = r;
        }
        let (dims_text, r) = take_group(rest, '(', ')')?;
        let (_, lvls_text) = r.split_once("->")?;
        let (lvls_text, _) = take_group(lvls_text, '(', ')')?;
        let mut dims: Vec<String> = Vec::new();
        let mut slices: Vec<Option<DimSlice>> = Vec::new();
        for d in split_top(dims_text, ',').into_iter().map(str::trim).filter(|d| !d.is_empty()) {
            match d.split_once(':') {
                Some((name, slice)) => {
                    dims.push(name.trim().to_string());
                    slices.push(Some(DimSlice::of(Cursor::parse_attr(ctx, slice.trim()).ok()?, ctx)?));
                }
                None => {
                    dims.push(d.to_string());
                    slices.push(None);
                }
            }
        }
        let mut results = Vec::new();
        for l in split_top(lvls_text, ',').into_iter().map(str::trim).filter(|l| !l.is_empty()) {
            // `l0 = expr : type` 或 `expr : type`；层类型在最后一个顶层冒号之后
            let parts = split_top(l, ':');
            let ty = parts.last()?;
            let expr_text = l[..l.len() - ty.len() - 1].trim();
            let expr_text = match expr_text.split_once('=') {
                Some((_, e)) => e.trim(),
                None => expr_text,
            };
            self.lvl_types.push(LevelType::read(ty)?);
            let renamed = rename(expr_text, &dims, &syms);
            let dn: Vec<String> = (0..dims.len()).map(|i| format!("d{i}")).collect();
            let sn: Vec<String> = (0..syms.len()).map(|i| format!("s{i}")).collect();
            let map_text = if syms.is_empty() { format!("({}) -> ({renamed})", dn.join(", ")) } else { format!("({})[{}] -> ({renamed})", dn.join(", "), sn.join(", ")) };
            let m = AffineMap::parse(&map_text)?;
            results.push(m.results.into_iter().next()?);
        }
        self.dim_to_lvl = AffineMap { dims: dims.len() as u32, syms: syms.len() as u32, results };
        if slices.iter().any(Option::is_some) {
            self.dim_slices = slices.into_iter().map(Option::unwrap_or_default).collect();
        }
        Some(())
    }

    /// 上游的打印形式（含两端的 `<` `>`）
    fn show(&self, ctx: &Context) -> String {
        let m = &self.dim_to_lvl;
        let dn: Vec<String> = (0..m.dims).map(|i| format!("d{i}")).collect();
        let sn: Vec<String> = (0..m.syms).map(|i| format!("s{i}")).collect();
        let mut out = String::from("<{ map = ");
        if m.syms > 0 {
            out.push_str(&format!("[{}]", sn.join(", ")));
        }
        let dims: Vec<String> = if self.dim_slices.is_empty() { dn.clone() } else { dn.iter().zip(&self.dim_slices).map(|(d, s)| format!("{d} : {}", Printer::attr_text(ctx, s.attr(ctx)))).collect() };
        out.push_str(&format!("({}) -> (", dims.join(", ")));
        let lvls: Vec<String> = m.results.iter().zip(&self.lvl_types).map(|(e, t)| format!("{} : {}", e.show_with(&dn, &sn), t.show())).collect();
        out.push_str(&lvls.join(", "));
        out.push(')');
        if self.pos_width != 0 {
            out.push_str(&format!(", posWidth = {}", self.pos_width));
        }
        if self.crd_width != 0 {
            out.push_str(&format!(", crdWidth = {}", self.crd_width));
        }
        if let Some(v) = self.explicit_val {
            out.push_str(&format!(", explicitVal = {}", Printer::attr_text(ctx, v)));
        }
        if let Some(v) = self.implicit_val {
            out.push_str(&format!(", implicitVal = {}", Printer::attr_text(ctx, v)));
        }
        out.push_str(" }>");
        out
    }

    /// 位置数组的元素类型（`posWidth` 为 0 时是 index）
    pub fn pos_type(&self, ctx: &Context) -> Ty {
        if self.pos_width == 0 { Ty::INDEX } else { ctx.int(self.pos_width) }
    }

    /// 坐标数组的元素类型（`crdWidth` 为 0 时是 index）
    pub fn crd_type(&self, ctx: &Context) -> Ty {
        if self.crd_width == 0 { Ty::INDEX } else { ctx.int(self.crd_width) }
    }

    /// 打头的 batch 层数
    pub fn batch_lvl_rank(&self) -> usize {
        self.lvl_types.iter().take_while(|t| t.format == LevelFormat::Batch).count()
    }

    /// COO 段（上游 `getCOOSegments`）：从 compressed / loose_compressed 起、后面接着 singleton 的若干层，（起, 止, 是否 SoA）
    pub fn coo_segments(&self) -> Vec<(usize, usize, bool)> {
        let lts = &self.lvl_types;
        let mut out = Vec::new();
        if lts.len() <= 1 {
            return out;
        }
        let mut l = 0;
        while l < lts.len() {
            if matches!(lts[l].format, LevelFormat::Compressed | LevelFormat::LooseCompressed) {
                let end = (l + 1..lts.len()).find(|&k| lts[k].format != LevelFormat::Singleton).unwrap_or(lts.len());
                if end - l > 1 {
                    out.push((l, end, lts[l + 1].soa));
                }
                l = end;
            } else {
                l += 1;
            }
        }
        out
    }

    /// 存储里的各字段，按次序（上游 `StorageLayout::foreachField`）：各层的位置 / 坐标数组（AoS 的 COO 段只在起始层
    /// 有一个坐标数组），然后是取值数组、存储描述符
    pub fn fields(&self) -> Vec<(FieldKind, Option<usize>)> {
        let mut out = Vec::new();
        let segs = self.coo_segments();
        let mut seg = segs.iter().peekable();
        let mut l = 0;
        while l < self.lvl_types.len() {
            let t = self.lvl_types[l];
            if t.has_positions() {
                out.push((FieldKind::Positions, Some(l)));
            }
            if t.has_coordinates() {
                out.push((FieldKind::Coordinates, Some(l)));
            }
            match seg.peek() {
                Some(&&(start, end, soa)) if start == l => {
                    l = if soa { l + 1 } else { end };
                    seg.next();
                }
                _ => l += 1,
            }
        }
        out.push((FieldKind::Values, None));
        out.push((FieldKind::Specifier, None));
        out
    }

    /// 维数、层数
    pub fn dim_rank(&self) -> usize {
        self.dim_to_lvl.dims as usize
    }

    pub fn lvl_rank(&self) -> usize {
        self.lvl_types.len()
    }

    /// 维到层是恒等映射
    pub fn identity(&self) -> bool {
        self.dim_to_lvl.syms == 0 && self.dim_to_lvl.results.len() == self.dim_to_lvl.dims as usize && self.dim_to_lvl.results.iter().enumerate().all(|(i, e)| *e == AffineExpr::Dim(i as u32))
    }
}

#[cfg(test)]
mod tests {
    use super::{Context, SparseEncoding};

    fn norm(s: &str) -> String {
        SparseEncoding::read(&Context::new(), s).expect("能读").show(&Context::new())
    }

    #[test]
    fn canonical() {
        assert_eq!(norm("<{map = (d0) -> (d0 : compressed),posWidth=32}>"), "<{ map = (d0) -> (d0 : compressed), posWidth = 32 }>");
        assert_eq!(norm("<{ map = (i, j) -> (i : dense, j : compressed) }>"), "<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>");
        assert_eq!(norm("<{ map = (i, j) -> (j : compressed(nonunique), i : singleton(nonunique, soa)) }>"), "<{ map = (d0, d1) -> (d1 : compressed(nonunique), d0 : singleton(nonunique, soa)) }>");
        assert_eq!(
            norm("<{ map = (i, j) -> (i floordiv 2 : dense, j floordiv 3 : compressed, i mod 2 : dense, j mod 3 : dense) }>"),
            "<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>"
        );
        assert_eq!(norm("<{ map = {l0, l1} (d0, d1) -> (l0 = d0 : dense, l1 = d1 : structured[2, 4]) }>"), "<{ map = (d0, d1) -> (d0 : dense, d1 : structured[2, 4]) }>");
    }
}
