//! Inspect core module types without compiling or instantiating the guest.

use talos_text::wasm_provider::{
    WASM_LANGUAGE_ABI_EXPORT, WASM_LANGUAGE_ALLOC_EXPORT, WASM_LANGUAGE_ALLOCATED_ABI_VERSION,
    WASM_LANGUAGE_RUN_EXPORT,
};
use wasmparser::{CompositeInnerType, Parser, ValType, Validator, types::EntityType};

pub(super) fn check(bytes: &[u8], abi: u32) -> Result<(), &'static str> {
    if !Parser::is_core_wasm(bytes) {
        return Err("expected a core WASM binary");
    }
    let validated = Validator::new()
        .validate_all(bytes)
        .map_err(|_| "malformed WASM module")?;
    let types = validated.as_ref();
    if types
        .core_imports()
        .is_none_or(|mut imports| imports.next().is_some())
    {
        return Err("language providers cannot import host functions");
    }
    let mut memory = false;
    let mut version = false;
    let mut run = false;
    let mut allocate = false;
    for (name, export) in types.core_exports().ok_or("missing module exports")? {
        if let ("memory", EntityType::Memory(m)) = (name, export) {
            memory = !m.memory64 && !m.shared;
        }
        let EntityType::Func(id) = export else {
            continue;
        };
        let Some(ty) = types.get(id) else {
            return Err("invalid export type");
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
        return Err("missing or incompatible language ABI exports");
    }
    Ok(())
}
