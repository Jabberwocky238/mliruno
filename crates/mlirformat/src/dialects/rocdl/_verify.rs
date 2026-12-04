use alloc::string::ToString;

use crate::{Invalid, VerifyCx};
use crate::Attribute;

keywords! {
    enum OobAttr {
        Mode = "buffer_oob_mode",
        Flag = "buffer_oob_mode_flag",
        TFlag = "tbuffer_oob_mode_flag",
    }
}

keywords! {
    enum OobMode {
        Any = "any",
        Relaxed = "relaxed",
        Strict = "strict",
    }
}

impl crate::VerifyDialect for super::RocdlDialect<'_> {
    fn verify_attr<'a, O: crate::Registry<'a>>(_v: &crate::VerifyCx<'_, 'a, O>, a: &Attribute<'_>) -> Result<(), Invalid> {
        let Attribute::Extended { ext, .. } = a else { return Ok(()) };
        if OobAttr::try_from(ext.mnemonic()).is_err() {
            return Ok(());
        }
        let case = ext.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>')).unwrap_or("").trim();
        match OobMode::try_from(case) {
            Ok(_) => Ok(()),
            Err(()) => Err(Invalid::DialectAttr { attr: a.to_string(), why: alloc::format!("expected one of [any, relaxed, strict] for ROCDL buffer out-of-bounds mode, got: {case}") }),
        }
    }
}
