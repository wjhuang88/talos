//! Inspect core module types without compiling or instantiating the guest.

use super::ArchiveError;
use talos_text::wasm_provider::{
    WASM_LANGUAGE_ABI_EXPORT, WASM_LANGUAGE_ALLOC_EXPORT, WASM_LANGUAGE_ALLOCATED_ABI_VERSION,
    WASM_LANGUAGE_RUN_EXPORT,
};
use wasmparser::{CompositeInnerType, Parser, ValType, Validator, types::EntityType};

pub(super) fn check(bytes: &[u8], abi: u32) -> super::Result<()> {
    if !Parser::is_core_wasm(bytes) {
        return Err(ArchiveError::invalid("expected a core WASM binary".into()));
    }
    let validated = Validator::new()
        .validate_all(bytes)
        .map_err(|_| ArchiveError::invalid("malformed WASM module".into()))?;
    let types = validated.as_ref();
    if types
        .core_imports()
        .is_none_or(|mut imports| imports.next().is_some())
    {
        return Err(ArchiveError::unsupported(
            "language providers cannot import host functions".into(),
        ));
    }
    let mut memory = false;
    let mut version = false;
    let mut run = false;
    let mut allocate = false;
    for (name, export) in types
        .core_exports()
        .ok_or_else(|| ArchiveError::unsupported("missing module exports".into()))?
    {
        if let ("memory", EntityType::Memory(m)) = (name, export) {
            memory = !m.memory64 && !m.shared;
        }
        let EntityType::Func(id) = export else {
            continue;
        };
        let Some(ty) = types.get(id) else {
            return Err(ArchiveError::invalid("invalid export type".into()));
        };
        let CompositeInnerType::Func(func) = &ty.composite_type.inner else {
            continue;
        };
        let signature = (func.params(), func.results());
        match name {
            WASM_LANGUAGE_ABI_EXPORT => version = matches!(signature, ([], [ValType::I32])),
            WASM_LANGUAGE_ALLOC_EXPORT => {
                allocate = matches!(signature, ([ValType::I32], [ValType::I32]))
            }
            WASM_LANGUAGE_RUN_EXPORT => {
                run = matches!(signature, ([ValType::I32, ValType::I32], [ValType::I64]))
            }
            _ => {}
        }
    }
    if !memory || !version || !run || (abi == WASM_LANGUAGE_ALLOCATED_ABI_VERSION && !allocate) {
        return Err(ArchiveError::unsupported(
            "missing or incompatible language ABI exports".into(),
        ));
    }
    Ok(())
}

// A portable module has already passed type validation with zero imports.
// In the producer's release profile the ABI is a literal, so we can check
// its value before replacing a file without ever starting the guest.
pub(super) fn release_abi(bytes: &[u8]) -> wasmparser::Result<bool> {
    use crate::language_limits::{MAX_MEMORY_BYTES, MAX_TABLE_ELEMENTS, MAX_TABLES};
    use wasmparser::{Operator, Payload};
    let mut function = 0;
    let mut probe = None;
    for payload in Parser::new(0).parse_all(bytes) {
        match payload? {
            Payload::StartSection { .. } => return Ok(false),
            Payload::MemorySection(section) => {
                if section.count() != 1 {
                    return Ok(false);
                }
                for memory in section {
                    if memory?.initial > (MAX_MEMORY_BYTES / 65536) as u64 {
                        return Ok(false);
                    }
                }
            }
            Payload::TableSection(section) => {
                if section.count() as usize > MAX_TABLES {
                    return Ok(false);
                }
                for table in section {
                    if table?.ty.initial > MAX_TABLE_ELEMENTS as u64 {
                        return Ok(false);
                    }
                }
            }
            Payload::ExportSection(section) => {
                for entry in section {
                    let entry = entry?;
                    if entry.name == WASM_LANGUAGE_ABI_EXPORT {
                        probe = Some(entry.index);
                    }
                }
            }
            Payload::CodeSectionEntry(body) if Some(function) == probe => {
                let mut ops = body.get_operators_reader()?;
                return Ok(matches!(ops.read()?, Operator::I32Const { value: 2 })
                    && matches!(ops.read()?, Operator::End)
                    && ops.eof());
            }
            Payload::CodeSectionEntry(_) => function += 1,
            _ => {}
        }
    }
    Ok(false)
}

#[test]
fn release_profile_checks_start_probe_and_initial_resource_limits() {
    for (pages, start, code, expected) in [
        (1, "", "i32.const 2", true),
        (1, "(start 0)", "i32.const 2", false),
        (1, "", "i32.const 1", false),
        (1, "", "i32.const 1 i32.const 1 i32.add", false),
        (1024, "(table 16384 funcref)", "i32.const 2", true),
        (1025, "", "i32.const 2", false),
        (1, "(table 16385 funcref)", "i32.const 2", false),
        (
            1,
            "(table 1 funcref) (table 1 funcref)",
            "i32.const 2",
            false,
        ),
    ] {
        let wasm = wat::parse_str(format!(
            r#"(module (memory (export "memory") {pages}) (func) {start}
            (func (export "talos_language_abi_version") (result i32) {code})
            (func (export "talos_language_alloc") (param i32) (result i32) i32.const 0)
            (func (export "talos_language_run") (param i32 i32) (result i64) i64.const 0))"#
        ))
        .expect("valid test module");
        check(&wasm, 2).expect("structural checks");
        assert_eq!(release_abi(&wasm).expect("release profile"), expected);
    }
}
