//! Local NTFS ownership and single-link, non-reparse journal access (ADR-158).
use super::super::token::{Sid, User};
use std::{
    fs::{self, File, OpenOptions},
    io,
    os::windows::{
        ffi::OsStrExt,
        fs::{FileExt, MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, Prefix},
    ptr,
};
use windows_sys::Win32::{
    Foundation::{GENERIC_ALL, GENERIC_WRITE},
    Security::{
        ACCESS_ALLOWED_ACE, ACE_HEADER, ACL_REVISION, AddAccessAllowedAceEx, CONTAINER_INHERIT_ACE,
        DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetKernelObjectSecurity,
        GetSecurityDescriptorDacl, GetSecurityDescriptorOwner, INHERIT_ONLY_ACE, InitializeAcl,
        InitializeSecurityDescriptor, IsValidAcl, IsValidSecurityDescriptor, IsValidSid,
        IsWellKnownSid, OBJECT_INHERIT_ACE, OWNER_SECURITY_INFORMATION, PSID, SE_DACL_PROTECTED,
        SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR, SetSecurityDescriptorControl,
        SetSecurityDescriptorDacl, SetSecurityDescriptorOwner, WinBuiltinAdministratorsSid,
        WinLocalSystemSid,
    },
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, CreateDirectoryW, DELETE, FILE_ALL_ACCESS, FILE_APPEND_DATA,
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_DELETE_CHILD, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
        FILE_WRITE_ATTRIBUTES, FILE_WRITE_DATA, FILE_WRITE_EA, GetDriveTypeW,
        GetFileInformationByHandle, READ_CONTROL, WRITE_DAC, WRITE_OWNER,
    },
    System::{
        SystemServices::{
            ACCESS_ALLOWED_ACE_TYPE, ACCESS_DENIED_ACE_TYPE, SECURITY_DESCRIPTOR_REVISION,
        },
        WindowsProgramming::DRIVE_FIXED,
    },
};

fn denied() -> io::Error {
    io::ErrorKind::PermissionDenied.into()
}

pub(super) fn check_home(home: &Path) -> io::Result<()> {
    if !home.is_absolute()
        || home.components().any(|part| match part {
            Component::ParentDir => true,
            Component::Normal(name) => name.as_encoded_bytes().contains(&b':'),
            _ => false,
        })
    {
        return Err(denied());
    }
    let Some(Component::Prefix(prefix)) = home.components().next() else {
        return Err(denied());
    };
    let (Prefix::Disk(drive) | Prefix::VerbatimDisk(drive)) = prefix.kind() else {
        return Err(denied());
    };
    let volume = [u16::from(drive), b':' as u16, b'\\' as u16, 0];
    // SAFETY: local drive root with a terminating NUL.
    if unsafe { GetDriveTypeW(volume.as_ptr()) } != DRIVE_FIXED {
        return Err(denied());
    }
    let mut current = home.ancestors().collect::<Vec<_>>();
    // Reject junctions in parents too. A mapped drive or a reparse point
    // could otherwise redirect the private profile to a different volume.
    current.reverse();
    for path in current {
        if path.symlink_metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(denied());
        }
    }
    Ok(())
}

pub(super) fn create_dir(_: &Path, path: &Path, private: bool) -> io::Result<()> {
    if !private {
        return fs::create_dir(path);
    }
    let user = User::current().ok_or_else(denied)?;
    let mut name: Vec<u16> = path.as_os_str().encode_wide().collect();
    if name.contains(&0) {
        return Err(denied());
    }
    name.push(0);
    let mut storage = [0u32; 32];
    let acl = storage.as_mut_ptr().cast();
    let mut descriptor = SECURITY_DESCRIPTOR::default();
    let sd = ptr::from_mut(&mut descriptor).cast();
    // SAFETY: use an absolute descriptor and a DWORD-aligned ACL with room
    // for a single maximum-sized SID. All buffers stay live through synchronous
    // creation. Restrict access at creation, never repair an existing profile.
    unsafe {
        if InitializeAcl(acl, size_of_val(&storage) as u32, ACL_REVISION) == 0
            || AddAccessAllowedAceEx(
                acl,
                ACL_REVISION,
                CONTAINER_INHERIT_ACE | OBJECT_INHERIT_ACE,
                FILE_ALL_ACCESS,
                user.sid.as_ptr(),
            ) == 0
            || InitializeSecurityDescriptor(sd, SECURITY_DESCRIPTOR_REVISION) == 0
            || SetSecurityDescriptorOwner(sd, user.sid.as_ptr(), 0) == 0
            || SetSecurityDescriptorDacl(sd, 1, acl, 0) == 0
            || SetSecurityDescriptorControl(sd, SE_DACL_PROTECTED, SE_DACL_PROTECTED) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        if CreateDirectoryW(name.as_ptr(), &attributes) == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

// SAFETY: caller supplies a SID from a validated Windows security descriptor.
unsafe fn trusted(sid: PSID, user: &Sid) -> bool {
    // SAFETY: both inputs are borrowed, neither is modified by these predicates.
    unsafe {
        !sid.is_null()
            && IsValidSid(sid) != 0
            && (EqualSid(sid, user.as_ptr()) != 0
                || IsWellKnownSid(sid, WinLocalSystemSid) != 0
                || IsWellKnownSid(sid, WinBuiltinAdministratorsSid) != 0)
    }
}

fn check_acl(file: &File, private: bool) -> io::Result<()> {
    let user = User::current().ok_or_else(denied)?;
    const MUTATE: u32 = GENERIC_WRITE
        | GENERIC_ALL
        | WRITE_DAC
        | WRITE_OWNER
        | DELETE
        | FILE_DELETE_CHILD
        | FILE_WRITE_DATA
        | FILE_APPEND_DATA
        | FILE_WRITE_ATTRIBUTES
        | FILE_WRITE_EA;
    let mut storage = vec![0u32; 16_384];
    let sd = storage.as_mut_ptr().cast();
    let (mut bytes, mut present, mut defaulted) = (0, 0, 0);
    let (mut owner, mut acl) = (ptr::null_mut(), ptr::null_mut());
    // SAFETY: Windows returns a self-relative descriptor in the aligned buffer.
    // Access only valid descriptors and ACLs, use the reported count and check
    // the type and size before interpreting an ACE. All pointers are borrowed.
    unsafe {
        if GetKernelObjectSecurity(
            file.as_raw_handle(),
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            sd,
            size_of_val(storage.as_slice()) as u32,
            &mut bytes,
        ) == 0
            || bytes as usize > size_of_val(storage.as_slice())
            || IsValidSecurityDescriptor(sd) == 0
            || GetSecurityDescriptorOwner(sd, &mut owner, &mut defaulted) == 0
            || !trusted(owner, &user.sid)
            || GetSecurityDescriptorDacl(sd, &mut present, &mut acl, &mut defaulted) == 0
            || present == 0
            || acl.is_null()
            || IsValidAcl(acl) == 0
        {
            return Err(denied());
        }
        for index in 0..(*acl).AceCount {
            let mut ace = ptr::null_mut();
            if GetAce(acl, u32::from(index), &mut ace) == 0 || ace.is_null() {
                return Err(denied());
            }
            if !ace.cast::<ACCESS_ALLOWED_ACE>().is_aligned() {
                return Err(denied());
            }
            let header = *ace.cast::<ACE_HEADER>();
            if u32::from(header.AceType) == ACCESS_DENIED_ACE_TYPE
                || (!private && u32::from(header.AceFlags) & INHERIT_ONLY_ACE != 0)
            {
                continue;
            }
            // The SID extends past the fixed SidStart field. Preserve the
            // whole ACE pointer and bound the variable subauthority array.
            let offset = std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart);
            let size = usize::from(header.AceSize);
            if u32::from(header.AceType) != ACCESS_ALLOWED_ACE_TYPE || size < offset + 8 {
                return Err(denied());
            }
            let sid = ace.cast::<u8>().add(offset);
            let count = usize::from(*sid.add(1));
            let mask = (*ace.cast::<ACCESS_ALLOWED_ACE>()).Mask;
            if offset + 8 + count * 4 > size
                || ((private || mask & MUTATE != 0) && !trusted(sid.cast(), &user.sid))
            {
                return Err(denied());
            }
        }
    }
    Ok(())
}

pub(super) fn owned_dir(path: &Path, private: bool) -> io::Result<()> {
    let directory = OpenOptions::new()
        .access_mode(READ_CONTROL | FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let meta = directory.metadata()?;
    if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(denied());
    }
    check_acl(&directory, private)
}

pub(super) fn open_record(path: &Path, create: bool) -> io::Result<File> {
    let file = OpenOptions::new()
        .create(create)
        .read(true)
        .write(create)
        .truncate(false)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    check_private_file(&file)?;
    Ok(file)
}

pub(in crate::computer_host::local) fn check_private_file(file: &File) -> io::Result<()> {
    let meta = file.metadata()?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the file remains open throughout the fixed-size metadata query.
    if !meta.is_file()
        || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0
        || info.nNumberOfLinks != 1
    {
        return Err(denied());
    }
    check_acl(file, true)
}

pub(super) fn read_flag(record: &File, byte: &mut [u8; 1]) -> io::Result<()> {
    if record.seek_read(byte, 0)? != 1 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_absolute_local_path_without_streams_may_stage_code() {
        for name in [
            r"C:relative.tbnd",
            r"\\server\share\asset.tbnd",
            r"C:\dir\..\file",
            r"C:\Users\file:stream.tbnd",
            r"\\.\pipe\example",
        ] {
            assert_eq!(
                check_home(Path::new(name)).expect_err("invalid").kind(),
                io::ErrorKind::PermissionDenied
            );
        }
        let (_root, home) = super::super::test_home();
        let path = home.join("only.tbnd");
        fs::write(&path, b"fixture").expect("file");
        check_home(&path).expect("no junction");
        let file = open_record(&path, false).expect("single private file");
        drop(file);
        fs::hard_link(&path, home.join("alias")).expect("test link");
        assert!(open_record(&path, false).is_err());
    }
}
