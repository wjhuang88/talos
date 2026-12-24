//! Copy token identities into owned, aligned storage. Never retain a pointer
//! into a token query buffer or infer a user's identity from a display name.
use std::{
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr,
};
use windows_sys::Win32::{
    Foundation::HANDLE,
    Security::{
        CopySid, GetLengthSid, GetTokenInformation, IsValidSid, PSID, SECURITY_MAX_SID_SIZE,
        SID_AND_ATTRIBUTES, TOKEN_INFORMATION_CLASS, TOKEN_QUERY, TokenIntegrityLevel,
        TokenSessionId, TokenUser,
    },
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

#[derive(PartialEq)]
pub(super) struct Sid([u32; SECURITY_MAX_SID_SIZE as usize / 4]);

impl Sid {
    /// Only for Win32 APIs that borrow this SID as an input.
    pub(super) fn as_ptr(&self) -> PSID {
        self.0.as_ptr().cast_mut().cast()
    }
}

#[derive(PartialEq)]
pub(super) struct User {
    pub(super) sid: Sid,
    pub(super) session: u32,
    integrity: Sid,
}

impl User {
    pub(super) fn current() -> Option<Self> {
        // SAFETY: the pseudo-handle is borrowed, never transferred or closed.
        query(unsafe { GetCurrentProcess() })
    }

    pub(super) fn process(process: &OwnedHandle) -> Option<Self> {
        query(process.as_raw_handle())
    }
}

fn query(process: HANDLE) -> Option<User> {
    let mut raw = ptr::null_mut();
    // SAFETY: process remains live throughout. Successful OpenProcessToken
    // returns a new token handle, immediately transferred to OwnedHandle.
    let token = unsafe {
        if OpenProcessToken(process, TOKEN_QUERY, &mut raw) == 0 || raw.is_null() {
            return None;
        }
        OwnedHandle::from_raw_handle(raw)
    };
    let mut session = 0u32;
    let mut length = 0;
    // SAFETY: TokenSessionId returns a DWORD into the exclusive output.
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenSessionId,
            ptr::from_mut(&mut session).cast(),
            size_of::<u32>() as u32,
            &mut length,
        )
    } == 0
        || length as usize != size_of::<u32>()
    {
        return None;
    }
    Some(User {
        sid: sid(&token, TokenUser)?,
        session,
        integrity: sid(&token, TokenIntegrityLevel)?,
    })
}

fn sid(token: &OwnedHandle, class: TOKEN_INFORMATION_CLASS) -> Option<Sid> {
    // TOKEN_USER and TOKEN_MANDATORY_LABEL both begin with SID_AND_ATTRIBUTES.
    // The variable-length SID follows inside this same, pointer-aligned buffer.
    let mut storage = [0usize; 32];
    let mut length = 0;
    let start = storage.as_mut_ptr();
    // SAFETY: token is borrowed. Check the returned length, then require the
    // SID's header and body to lie within the initialized response before copying.
    unsafe {
        if GetTokenInformation(
            token.as_raw_handle(),
            class,
            start.cast(),
            size_of_val(&storage) as u32,
            &mut length,
        ) == 0
            || (length as usize) < size_of::<SID_AND_ATTRIBUTES>()
            || length as usize > size_of_val(&storage)
        {
            return None;
        }
        let source = (*start.cast::<SID_AND_ATTRIBUTES>()).Sid;
        let offset = source.addr().checked_sub(start.addr())?;
        let remaining = (length as usize).checked_sub(offset)?;
        if remaining < 8
            || offset < size_of::<SID_AND_ATTRIBUTES>()
            || !source.cast::<u32>().is_aligned()
            || 8 + usize::from(*source.cast::<u8>().add(1)) * 4 > remaining
            || IsValidSid(source) == 0
            || GetLengthSid(source) as usize > remaining
        {
            return None;
        }
        let mut result = Sid([0; _]);
        (CopySid(SECURITY_MAX_SID_SIZE, result.0.as_mut_ptr().cast(), source) != 0)
            .then_some(result)
    }
}
