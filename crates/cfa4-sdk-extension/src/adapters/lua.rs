// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lua adapter contract and hostile-source scanner. The SDK never starts a
//! Lua runtime. Forbidden libraries: `os`, `io`, `package`, `debug`.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, ExtensionAdapter, refuse_donor, unavailable};
use crate::{ExtensionError, ExtensionResult};

/// Upper bound for Lua source accepted by the scanner.
pub const MAX_LUA_SOURCE: usize = 65_536;

const FORBIDDEN: [&str; 8] = [
    "os", "io", "package", "debug", "dofile", "loadfile", "load", "require",
];

/// Result of a successful Lua source scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaScan {
    pub identifiers: usize,
}

/// Scan Lua source and reject bytecode, oversized input and forbidden names.
pub fn scan_lua_source(source: &str) -> ExtensionResult<LuaScan> {
    if source.len() > MAX_LUA_SOURCE {
        return Err(ExtensionError::limit("Lua source exceeds the size limit"));
    }
    if source.as_bytes().first() == Some(&0x1b) || source.starts_with("\u{1b}Lua") {
        return Err(ExtensionError::denied("Lua bytecode is denied"));
    }
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut identifiers = 0;
    while i < bytes.len() {
        let b = *bytes
            .get(i)
            .ok_or_else(|| ExtensionError::invalid("Lua source index is out of range"))?;
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            i = skip_comment(bytes, i)?;
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_string(bytes, i, b)?;
            continue;
        }
        if is_ident_start(b) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_ident_continue(*bytes.get(i).unwrap_or(&0)) {
                i += 1;
            }
            let ident = source
                .get(start..i)
                .ok_or_else(|| ExtensionError::invalid("Lua identifier is invalid"))?;
            identifiers += 1;
            if FORBIDDEN.contains(&ident) {
                return Err(ExtensionError::denied(format!(
                    "Lua identifier `{ident}` is denied"
                )));
            }
            continue;
        }
        i += 1;
    }
    Ok(LuaScan { identifiers })
}

fn skip_comment(bytes: &[u8], start: usize) -> ExtensionResult<usize> {
    let mut i = start + 2;
    if bytes.get(i) == Some(&b'[') && bytes.get(i + 1) == Some(&b'[') {
        i += 2;
        while i + 1 < bytes.len() {
            if bytes.get(i) == Some(&b']') && bytes.get(i + 1) == Some(&b']') {
                return Ok(i + 2);
            }
            i += 1;
        }
        return Err(ExtensionError::invalid("Lua long comment is truncated"));
    }
    while i < bytes.len() && bytes.get(i) != Some(&b'\n') {
        i += 1;
    }
    Ok(i)
}

fn skip_string(bytes: &[u8], start: usize, quote: u8) -> ExtensionResult<usize> {
    let mut i = start + 1;
    while i < bytes.len() {
        let b = *bytes
            .get(i)
            .ok_or_else(|| ExtensionError::invalid("Lua string is truncated"))?;
        if b == b'\\' {
            i = i
                .checked_add(2)
                .ok_or_else(|| ExtensionError::invalid("Lua string overflow"))?;
            continue;
        }
        if b == quote {
            return Ok(i + 1);
        }
        i += 1;
    }
    Err(ExtensionError::invalid("Lua string is truncated"))
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Adapter-boundary Lua contract. F7 scans source only.
#[derive(Debug, Default, Clone, Copy)]
pub struct LuaAdapter;

impl LuaAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ExtensionAdapter for LuaAdapter {
    fn donor_id(&self) -> &'static str {
        "lua"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("Lua is not started by the SDK")
    }

    fn start(&self) -> ExtensionResult<()> {
        Err(refuse_donor("Lua"))
    }
}
