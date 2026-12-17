//! Read only the executable headers and bounded load tables. Never load an
//! image or decompress its sections. These checks cannot establish runtime ABI.

use super::Platform;
use object::{
    LittleEndian as LE, elf, macho, pe,
    read::{
        elf::{Dyn, FileHeader, ProgramHeader},
        macho::MachHeader,
        pe::ImageNtHeaders,
    },
};

pub(super) fn matches(data: &[u8], (os, arch, abi, _): Platform) -> bool {
    let arm = match arch {
        "x86_64" => false,
        "aarch64" => true,
        _ => return false,
    };
    match os {
        "linux" => linux(data, arm, abi),
        "macos" => macos(data, arm),
        "windows" => windows(data, arm),
        _ => None,
    }
    .is_some()
}

fn linux(data: &[u8], arm: bool, abi: &str) -> Option<()> {
    let h = elf::FileHeader64::<LE>::parse(data).ok()?;
    let cpu = if arm { elf::EM_AARCH64 } else { elf::EM_X86_64 };
    if !h.is_little_endian()
        || h.e_machine(LE) != cpu
        || !matches!(h.e_ident().os_abi, elf::ELFOSABI_NONE | elf::ELFOSABI_LINUX)
        || h.e_version(LE) != u32::from(elf::EV_CURRENT)
        || h.e_ehsize(LE) != 64
        || !matches!(h.e_type(LE), elf::ET_EXEC | elf::ET_DYN)
        || h.e_entry(LE) == 0
        || h.e_phoff(LE) < 64
        || !(1..=1024).contains(&h.e_phnum(LE))
    {
        return None;
    }
    let mut entry = false;
    let mut interpreter = false;
    let mut dynamic = false;
    let mut pie = false;
    for segment in h.program_headers(LE, data).ok()? {
        let size = segment.p_filesz(LE);
        if size != 0 {
            segment.data(LE, data).ok()?;
        }
        match segment.p_type(LE) {
            elf::PT_LOAD => {
                if size > segment.p_memsz(LE) {
                    return None;
                }
                entry |= segment.p_flags(LE) & elf::PF_X != 0
                    && h.e_entry(LE)
                        .checked_sub(segment.p_vaddr(LE))
                        .is_some_and(|n| n < size);
            }
            elf::PT_INTERP => {
                if interpreter || !(2..=4096).contains(&size) {
                    return None;
                }
                interpreter = true;
                let path = segment.interpreter(LE, data).ok()??;
                if !path.starts_with(b"/") || path.len() + 1 != size as usize {
                    return None;
                }
                let name = path.rsplit(|&v| v == b'/').next()?;
                if name.is_empty()
                    || (name.starts_with(b"ld-musl-") && abi != "musl")
                    || (name.starts_with(b"ld-linux") && abi != "gnu")
                    || (name.windows(7).any(|w| w == b"aarch64") && !arm)
                    || (name.windows(6).any(|w| w == b"x86-64" || w == b"x86_64") && arm)
                {
                    return None;
                }
            }
            elf::PT_DYNAMIC => {
                if dynamic || size > 65536 || !size.is_multiple_of(16) {
                    return None;
                }
                dynamic = true;
                let mut terminated = false;
                for item in segment.dynamic(LE, data).ok()?? {
                    if item.tag(LE) == elf::DT_NULL {
                        terminated = true;
                        break;
                    }
                    pie |= item.tag(LE) == elf::DT_FLAGS_1
                        && item.d_val(LE) & u64::from(elf::DF_1_PIE) != 0;
                }
                if !terminated {
                    return None;
                }
            }
            _ => {}
        }
    }
    // ET_DYN also covers ordinary shared libraries. Require positive evidence
    // of an executable, including DF_1_PIE for static PIE without PT_INTERP.
    (entry && (h.e_type(LE) == elf::ET_EXEC || interpreter || pie)).then_some(())
}

fn macos(data: &[u8], arm: bool) -> Option<()> {
    let h = macho::MachHeader64::<LE>::parse(data, 0).ok()?;
    let cpu = if arm {
        macho::CPU_TYPE_ARM64
    } else {
        macho::CPU_TYPE_X86_64
    };
    if !h.is_little_endian()
        || h.cputype(LE) != cpu
        || h.filetype(LE) != macho::MH_EXECUTE
        || !(1..=4096).contains(&h.ncmds(LE))
    {
        return None;
    }
    let mut commands = h.load_commands(LE, data, 0).ok()?;
    let mut size = 0u32;
    let mut entry = None;
    let mut ranges = Vec::new();
    while let Some(cmd) = commands.next().ok()? {
        if !cmd.cmdsize().is_multiple_of(8) {
            return None;
        }
        size = size.checked_add(cmd.cmdsize())?;
        match cmd.cmd() {
            macho::LC_VERSION_MIN_IPHONEOS
            | macho::LC_VERSION_MIN_TVOS
            | macho::LC_VERSION_MIN_WATCHOS => return None,
            macho::LC_BUILD_VERSION => {
                if cmd.build_version().ok()??.platform.get(LE) != macho::PLATFORM_MACOS {
                    return None;
                }
            }
            macho::LC_SEGMENT_64 => {
                let (segment, sections) = cmd.segment_64().ok()??;
                let start = segment.fileoff.get(LE);
                let end = start.checked_add(segment.filesize.get(LE))?;
                if end > data.len() as u64
                    || segment.filesize.get(LE) > segment.vmsize.get(LE)
                    || sections.len()
                        != (segment.nsects.get(LE) as usize)
                            .checked_mul(size_of::<macho::Section64<LE>>())?
                {
                    return None;
                }
                if segment.initprot.get(LE) & macho::VM_PROT_EXECUTE != 0 {
                    ranges.push(start..end);
                }
            }
            macho::LC_MAIN if entry.is_some() => return None,
            macho::LC_MAIN => entry = Some(cmd.entry_point().ok()??.entryoff.get(LE)),
            _ => {}
        }
    }
    let offset = entry?;
    (size == h.sizeofcmds(LE)
        && offset >= 32 + u64::from(size)
        && ranges.iter().any(|range| range.contains(&offset)))
    .then_some(())
}

fn windows(data: &[u8], arm: bool) -> Option<()> {
    let mut offset = u64::from(pe::ImageDosHeader::parse(data).ok()?.nt_headers_offset());
    if offset < 64 {
        return None;
    }
    let (h, _) = pe::ImageNtHeaders64::parse(data, &mut offset).ok()?;
    let cpu = if arm {
        pe::IMAGE_FILE_MACHINE_ARM64
    } else {
        pe::IMAGE_FILE_MACHINE_AMD64
    };
    let kind = h.file_header.characteristics.get(LE);
    let address = h.optional_header.address_of_entry_point.get(LE);
    // Firmware, drivers and boot applications also use PE32+.
    if h.file_header.machine.get(LE) != cpu
        || !matches!(
            h.optional_header.subsystem.get(LE),
            pe::IMAGE_SUBSYSTEM_WINDOWS_GUI | pe::IMAGE_SUBSYSTEM_WINDOWS_CUI
        )
        || kind & pe::IMAGE_FILE_EXECUTABLE_IMAGE == 0
        || kind & (pe::IMAGE_FILE_DLL | pe::IMAGE_FILE_32BIT_MACHINE) != 0
        || address == 0
        || !(1..=96).contains(&h.file_header.number_of_sections.get(LE))
    {
        return None;
    }
    let mut entry = false;
    for s in h.sections(data, offset).ok()?.iter() {
        let size = s.size_of_raw_data.get(LE);
        if size > 0 && s.pointer_to_raw_data.get(LE).checked_add(size)? as usize > data.len() {
            return None;
        }
        entry |= s.characteristics.get(LE) & pe::IMAGE_SCN_MEM_EXECUTE != 0
            && address
                .checked_sub(s.virtual_address.get(LE))
                .is_some_and(|n| n < size && n < s.virtual_size.get(LE));
    }
    entry.then_some(())
}
