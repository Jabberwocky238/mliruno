//! What the test dialect's types, attributes and ops are checked by besides their ODS
//! constraints (TestTypes.cpp, TestAttributes.cpp): a plugin's [`DialectRules`]

use mlirformat::ods::{C, K};
use mlirformat::{Attribute, DialectRules, Invalid, MlirOpt, Parser, Signedness, Type, Verifier, R};

#[path = "infos.gen.rs"]
pub mod infos;

/// Enums of keywords: each read from its keyword and printed as it
macro_rules! keywords {
    ($(enum $name:ident { $($var:ident = $s:literal),* $(,)? })*) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum $name { $($var),* }

        impl ::core::fmt::Display for $name {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(match self { $(Self::$var => $s),* })
            }
        }

        impl TryFrom<&str> for $name {
            type Error = ();
            #[inline]
            fn try_from(s: &str) -> Result<Self, ()> {
                match s { $($s => Ok(Self::$var),)* _ => Err(()) }
            }
        }
    )*};
}

keywords! {
    enum AttrKind {
        CustomStruct = "custom_struct",
        CustomFloat = "custom_float",
        BitEnum = "bit_enum",
        DecimalShape = "decimal_shape",
        DynamicSingleton = "dynamic_singleton",
        DynamicPair = "dynamic_pair",
    }
}

keywords! {
    enum TypeKind {
        TypeVerification = "type_verification",
        Struct = "struct",
        DynamicSingleton = "dynamic_singleton",
        DynamicPair = "dynamic_pair",
        PredTrait = "type_pred_trait",
        PredTraitMulti = "type_pred_trait_multi",
        PredTraitCombined = "type_pred_trait_combined",
    }
}

keywords! {
    enum StructParam {
        TypeStr = "type_str",
        Value = "value",
        OptValue = "opt_value",
    }
}

keywords! {
    enum BitCase {
        Read = "read",
        Write = "write",
        Execute = "execute",
    }
}

keywords! {
    enum FloatName {
        Float = "float",
        Double = "double",
        Fp80 = "fp80",
    }
}

impl FloatName {
    #[inline]
    fn bits(self) -> u32 {
        match self {
            FloatName::Float => 32,
            FloatName::Double => 64,
            FloatName::Fp80 => 80,
        }
    }
}

struct TestText<'a, 'd> {
    p: Parser<'a, 'd>,
}

impl TestText<'_, '_> {
    fn close(&mut self) -> R<()> {
        self.p.expect(">")?;
        self.p.ws();
        if self.p.rest().is_empty() { Ok(()) } else { self.p.err("expected end of the attribute") }
    }

    fn custom_struct(&mut self) -> R<()> {
        self.p.expect("<")?;
        let mut seen: Vec<StructParam> = Vec::new();
        loop {
            let Ok(name) = self.p.ident() else { return self.p.err("expected valid keyword") };
            let param = match StructParam::try_from(name) {
                Ok(k) if !seen.contains(&k) => k,
                _ => return self.p.err(format!("duplicate or unknown struct parameter name: {name}")),
            };
            self.p.expect("=").or_else(|_| self.p.err("expected '='"))?;
            match param {
                StructParam::TypeStr => drop(self.p.string()?),
                StructParam::Value if self.p.eat("?") => {}
                StructParam::Value => {
                    self.p.eat("-");
                    self.p.number::<u64>()?;
                }
                StructParam::OptValue => drop(self.p.bare_attr()?),
            }
            seen.push(param);
            if !self.p.eat(",") {
                break;
            }
        }
        if let Some(missing) = [StructParam::TypeStr, StructParam::Value].into_iter().find(|k| !seen.contains(k)) {
            return self.p.err(format!("struct is missing required parameter: {missing}"));
        }
        self.close()
    }

    fn custom_float(&mut self) -> R<()> {
        self.p.expect("<")?;
        let name = self.p.string()?;
        self.p.expect(":")?;
        let Ok(kind) = FloatName::try_from(name) else { return self.p.err("unknown float type, expected 'float', 'double' or 'fp80'") };
        let neg = self.p.eat("-");
        self.p.ws();
        let text = self.p.rest();
        let len = text.bytes().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'+' | b'-')).count();
        let lit = &text[..len];
        match lit.strip_prefix("0x") {
            _ if lit.is_empty() || !lit.starts_with(|c: char| c.is_ascii_digit()) => return self.p.err("expected floating point literal"),
            Some(_) if neg => return self.p.err("hexadecimal float literal should not have a leading minus"),
            Some(hex) => {
                let digits = hex.trim_start_matches('0');
                let top = digits.chars().next().and_then(|c| c.to_digit(16)).map_or(0, |d| 32 - d.leading_zeros());
                if (digits.len() as u32).saturating_sub(1) * 4 + top > kind.bits() {
                    return self.p.err("hexadecimal float constant out of range for type");
                }
            }
            None if !lit.contains(['.', 'e', 'E']) => return self.p.err("unexpected decimal integer literal for a floating point value"),
            None => {}
        }
        self.p.seek(self.p.pos() + len);
        self.close()
    }

    fn bit_enum(&mut self) -> R<()> {
        self.p.expect("<")?;
        loop {
            let w = self.p.ident()?;
            if BitCase::try_from(w).is_err() {
                return self.p.err(format!("expected one of [read, write, execute] for a test bit enum, got: {w}"));
            }
            if !self.p.eat(",") {
                break;
            }
        }
        self.close()
    }

    fn decimal_shape(&mut self) -> R<()> {
        self.p.expect("<")?;
        self.p.ws();
        if self.p.eat(">") {
            return Ok(());
        }
        loop {
            let digits = self.p.rest().bytes().take_while(u8::is_ascii_digit).count();
            // `0xb` is one hexadecimal integer to MLIR's lexer, not a dimension
            let hex = self.p.rest().strip_prefix("0x").is_some_and(|r| r.starts_with(|c: char| c.is_ascii_hexdigit()));
            if digits == 0 || hex {
                return self.p.err("expected an integer");
            }
            self.p.seek(self.p.pos() + digits);
            if self.p.rest().starts_with('x') {
                self.p.seek(self.p.pos() + 1);
                continue;
            }
            break;
        }
        self.close()
    }

    fn structure(&mut self) -> R<()> {
        self.p.expect("<")?;
        while self.p.eat("{") {
            self.p.ident().or_else(|_| self.p.err("expected valid keyword"))?;
            self.p.expect(",")?;
            self.p.ty()?;
            self.p.expect("}")?;
            if !self.p.eat(",") {
                break;
            }
        }
        self.close()
    }
}

fn param_count(body: Option<&str>) -> usize {
    let Some(inner) = body.and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>')) else { return 0 };
    if inner.trim().is_empty() {
        return 0;
    }
    let mut depth = 0i32;
    1 + inner
        .chars()
        .filter(|c| {
            match c {
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
            *c == ',' && depth == 0
        })
        .count()
}

/// The test dialect's rules
pub struct Test;

impl Test {
    fn dynamic(body: Option<&str>, want: usize, what: &str) -> Result<(), String> {
        match param_count(body) {
            n if n == want => Ok(()),
            n => Err(format!("expected {want} {what} arguments, but had {n}")),
        }
    }

    fn pred_trait(kind: TypeKind, body: &str) -> Result<(), String> {
        let r = Parser::read(body.trim(), |p| {
            p.expect("<")?;
            let first: i64 = p.number()?;
            let out = match kind {
                TypeKind::PredTrait => (first > 0).then_some(()).ok_or("failed to verify that value must be positive"),
                TypeKind::PredTraitMulti => {
                    p.expect(",")?;
                    let min: i64 = p.number()?;
                    (first >= min).then_some(()).ok_or("failed to verify that value must be at least min")
                }
                _ => {
                    p.expect(",")?;
                    p.expect("[")?;
                    let mut n = 0;
                    if !p.eat("]") {
                        loop {
                            p.eat("-");
                            let _: i64 = p.number()?;
                            n += 1;
                            if !p.eat(",") {
                                break;
                            }
                        }
                        p.expect("]")?;
                    }
                    p.expect(",")?;
                    match p.ty()? {
                        Type::Integer { signedness: Signedness::Signless, width: 16 | 32 } if n == first => Ok(()),
                        Type::Integer { signedness: Signedness::Signless, width: 16 | 32 } => Err("failed to verify that count must match number of elements"),
                        _ => Err("failed to verify 'elementType': 16-bit signless integer or 32-bit signless integer"),
                    }
                }
            };
            p.expect(">")?;
            Ok(out)
        });
        match r {
            Ok(r) => r.map_err(String::from),
            Err(e) => Err(e.placed(body).to_string()),
        }
    }

    fn read<'a, 'd>(opt: &'d MlirOpt, body: &'a str, f: impl FnOnce(&mut TestText<'a, 'd>) -> R<()>) -> Result<(), String> {
        let mut t = TestText { p: Parser::new(body, opt) };
        f(&mut t).map_err(|e| e.placed(body).to_string())
    }
}

impl DialectRules for Test {
    #[inline]
    fn namespace(&self) -> &str {
        "test"
    }

    fn ty(&self, v: &Verifier<'_>, t: &Type<'_>) -> Result<(), Invalid> {
        let Type::Extended(e) = t else { return Ok(()) };
        let body = e.body.as_deref();
        let r = match TypeKind::try_from(e.mnemonic()) {
            Ok(TypeKind::DynamicSingleton) => Self::dynamic(body, 0, "type"),
            Ok(TypeKind::DynamicPair) => Self::dynamic(body, 2, "type"),
            Ok(TypeKind::Struct) => Self::read(v.opt, body.unwrap_or(""), TestText::structure),
            Ok(k @ (TypeKind::PredTrait | TypeKind::PredTraitMulti | TypeKind::PredTraitCombined)) => Self::pred_trait(k, body.unwrap_or("")),
            Ok(TypeKind::TypeVerification) => match body.and_then(|b| Parser::read(b.trim().strip_prefix('<')?.strip_suffix('>')?, |p| p.ty()).ok()) {
                Some(Type::Integer { signedness: Signedness::Signless, width: 16 | 32 }) | None => Ok(()),
                Some(_) => Err("failed to verify 'param': 16-bit signless integer or 32-bit signless integer".into()),
            },
            Err(()) => Ok(()),
        };
        r.map_err(|why| Invalid::DialectType { ty: t.to_string(), why })
    }

    fn attr(&self, v: &Verifier<'_>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let Attribute::Extended { ext, .. } = a else { return Ok(()) };
        let body = ext.body.as_deref();
        let r = match AttrKind::try_from(ext.mnemonic()) {
            Ok(AttrKind::DynamicSingleton) => Self::dynamic(body, 0, "attribute"),
            Ok(AttrKind::DynamicPair) => Self::dynamic(body, 2, "attribute"),
            Ok(AttrKind::CustomStruct) => Self::read(v.opt, body.unwrap_or(""), TestText::custom_struct),
            Ok(AttrKind::CustomFloat) => Self::read(v.opt, body.unwrap_or(""), TestText::custom_float),
            Ok(AttrKind::BitEnum) => Self::read(v.opt, body.unwrap_or(""), TestText::bit_enum),
            Ok(AttrKind::DecimalShape) => Self::read(v.opt, body.unwrap_or(""), TestText::decimal_shape),
            Err(()) => Ok(()),
        };
        r.map_err(|why| Invalid::DialectAttr { attr: a.to_string(), why })
    }

    /// `!test.dense_element` holds 32-bit integers (`TestDenseElementType`'s
    /// `DenseElementTypeInterface`)
    fn dense_element(&self, elem: &Type<'_>, a: &Attribute<'_>) -> Option<bool> {
        match elem {
            Type::Extended(e) if e.name == "test.dense_element" => Some(matches!(a, Attribute::Int { ty: Some(t), .. } if t.bit_width() == Some(32))),
            _ => None,
        }
    }

    fn attr_constraints(&self, name: &str) -> &[(&str, C<'_>)] {
        infos::OPS.binary_search_by(|(n, _)| (*n).cmp(name)).map_or(&[], |i| infos::OPS[i].1)
    }

    fn value_kinds(&self, name: &str) -> (Option<&[K]>, Option<&[K]>) {
        infos::KINDS.binary_search_by(|(n, _, _)| (*n).cmp(name)).map_or((None, None), |i| (infos::KINDS[i].1, infos::KINDS[i].2))
    }
}
