//! Chromium's sandboxed processes on Windows may read their own program files only if the folder says
//! so. Its installer sets these rights; a game from Steam or from a zip has no installer.

use std::path::Path;

/// "All restricted application packages", and the two capabilities that Chromium gives its own
/// processes (`chromeInstallFiles` and `lpacChromeInstallFiles`).
#[cfg(windows)]
const READERS: [&str; 3] = [
    "S-1-15-2-2",
    "S-1-15-3-1024-3424233489-972189580-2057154623-747635277-1604371224-316187997-3786583170-1043257646",
    "S-1-15-3-1024-2302894289-466761758-1166120688-1039016420-2430351297-4240214049-4028510897-3317428798",
];

#[cfg(not(windows))]
pub fn allow_sandboxes(_: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Lets the sandboxes read and run the files in `folder`. Changes nothing if they already may.
#[cfg(windows)]
pub fn allow_sandboxes(folder: &Path) -> std::io::Result<()> {
    use std::io::Error;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSidToSidW, EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW, SE_FILE_OBJECT,
        SetEntriesInAclW, SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
    };
    use windows_sys::Win32::Security::{
        ACL, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
    };
    use windows_sys::Win32::Storage::FileSystem::{FILE_GENERIC_EXECUTE, FILE_GENERIC_READ};

    /// Memory that a Windows call gave and that must go back with LocalFree.
    struct Given(*mut core::ffi::c_void);
    impl Drop for Given {
        fn drop(&mut self) {
            // SAFETY: it came from a call that says to free it this way, and nobody else frees it.
            unsafe { LocalFree(self.0) };
        }
    }
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
    let ok = |code: u32| if code == 0 { Ok(()) } else { Err(Error::from_raw_os_error(code as i32)) };

    let name = wide(folder.as_os_str());
    let (mut acl, mut descriptor): (*mut ACL, PSECURITY_DESCRIPTOR) = (null_mut(), null_mut());
    // SAFETY: `name` ends with 0 and all results have a place. `acl` points into `descriptor`.
    ok(unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut acl,
            null_mut(),
            &mut descriptor,
        )
    })?;
    let _descriptor = Given(descriptor);
    if acl.is_null() {
        return Ok(()); // no list at all: everybody may do everything
    }

    let mut sids = Vec::new();
    for reader in READERS {
        let mut sid: PSID = null_mut();
        // SAFETY: the text ends with 0 and the result has a place.
        if unsafe { ConvertStringSidToSidW(wide(reader.as_ref()).as_ptr(), &mut sid) } == 0 {
            return Err(Error::last_os_error());
        }
        sids.push(Given(sid));
    }
    let rights = FILE_GENERIC_READ | FILE_GENERIC_EXECUTE;
    // SAFETY: `acl` is valid while `_descriptor` lives, and each SID while `sids` lives.
    if sids.iter().all(|sid| unsafe { may_read(acl, sid.0, rights) }) {
        return Ok(());
    }

    let entries: Vec<EXPLICIT_ACCESS_W> = sids
        .iter()
        .map(|sid| EXPLICIT_ACCESS_W {
            grfAccessPermissions: rights,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_UNKNOWN,
                ptstrName: sid.0.cast(),
                ..Default::default()
            },
        })
        .collect();
    let mut longer: *mut ACL = null_mut();
    // SAFETY: the entries and the old list are valid, and the result has a place.
    ok(unsafe { SetEntriesInAclW(entries.len() as u32, entries.as_ptr(), acl, &mut longer) })?;
    let _longer = Given(longer.cast());
    // SAFETY: as above. Windows also gives the new entries to everything that is in the folder already.
    ok(unsafe {
        SetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            longer,
            null(),
        )
    })
}

/// Is there an entry that allows `sid` all of `rights`, for the folder and for all that is in it?
#[cfg(windows)]
unsafe fn may_read(
    acl: *const windows_sys::Win32::Security::ACL,
    sid: windows_sys::Win32::Security::PSID,
    rights: u32,
) -> bool {
    use windows_sys::Win32::Security::{
        ACCESS_ALLOWED_ACE, EqualSid, GetAce, INHERIT_ONLY_ACE, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
    };
    const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
    // SAFETY: the caller gives a valid list and a valid SID. An entry of this type has this layout,
    // with the SID at `SidStart`.
    unsafe {
        (0..u32::from((*acl).AceCount)).any(|i| {
            let mut entry = std::ptr::null_mut();
            if GetAce(acl, i, &mut entry) == 0 {
                return false;
            }
            let entry = entry.cast::<ACCESS_ALLOWED_ACE>();
            let flags = u32::from((*entry).Header.AceFlags);
            (*entry).Header.AceType == ACCESS_ALLOWED_ACE_TYPE
                && flags & INHERIT_ONLY_ACE == 0
                && flags & SUB_CONTAINERS_AND_OBJECTS_INHERIT == SUB_CONTAINERS_AND_OBJECTS_INHERIT
                && (*entry).Mask & rights == rights
                && EqualSid((&raw const (*entry).SidStart).cast_mut().cast(), sid) != 0
        })
    }
}
