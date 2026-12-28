//! Why the system's trash did not take a file, in plain words.

/// Windows' own codes for it, as `trash` hands them on (`0x8027....` are in Windows' `sherrors.h`).
mod code {
    pub const CANCELLED: [u32; 3] = [0x8027_0000, 0x8027_0001, 0x8007_04C7];
    pub const IN_USE: [u32; 4] = [0x8027_0027, 0x8027_0028, 0x8007_0020, 0x8007_0021];
    pub const NOT_ALLOWED: [u32; 5] =
        [0x8027_0002, 0x8027_0021, 0x8027_0022, 0x8027_003F, 0x8007_0005];
    // Not 0x8027_0035: it also stands for an error the Recycle Bin does not know.
    pub const AWAY: [u32; 5] = [0x8027_0023, 0x8027_0025, 0x8007_0002, 0x8007_0003, 0x8007_0035];
    pub const NO_BIN: [u32; 2] = [0x8027_0036, 0x8027_003A];
    pub const TOO_BIG: [u32; 1] = [0x8027_0037];
    pub const TOO_LONG: [u32; 3] = [0x8027_001D, 0x8027_001E, 0x8027_0038];
    pub const FULL: [u32; 3] = [0x8027_0032, 0x8027_0033, 0x8007_0070];
}

const NOT_ALLOWED: &str = "because you are not allowed to delete it.";
const FULL: &str = "because the disk is full.";
const AWAY: &str = "because it cannot be found or reached.";
const REFUSED: &str = "because the system refused it.";

/// The end of a sentence that says what could not be sent to the trash: "because ...".
pub(super) fn because(why: &trash::Error) -> String {
    match why {
        trash::Error::Os { code, .. } => by_code(*code as u32),
        trash::Error::CouldNotAccess { .. } | trash::Error::CanonicalizePath { .. } => {
            AWAY.to_string()
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        trash::Error::FileSystem { source, .. } => by_kind(source.kind()).to_string(),
        _ => REFUSED.to_string(),
    }
}

fn by_code(code: u32) -> String {
    let words = [
        (&code::CANCELLED[..], "because it was cancelled."),
        (&code::IN_USE, "because another program is using it."),
        (&code::NOT_ALLOWED, NOT_ALLOWED),
        (&code::AWAY, AWAY),
        (&code::NO_BIN, "because there is none for the place it is in."),
        (&code::TOO_BIG, "because it is too big."),
        (&code::TOO_LONG, "because its name, with its folders, is too long."),
        (&code::FULL, FULL),
    ];
    match words.iter().find(|(codes, _)| codes.contains(&code)) {
        Some((_, words)) => words.to_string(),
        // The number is all there is to look the reason up by.
        None => format!("because the system refused it (error {code:#X})."),
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn by_kind(kind: std::io::ErrorKind) -> &'static str {
    use std::io::ErrorKind;
    match kind {
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => NOT_ALLOWED,
        ErrorKind::StorageFull => FULL,
        ErrorKind::NotFound => AWAY,
        _ => REFUSED,
    }
}

#[cfg(test)]
mod tests {
    use super::because;

    fn windows(code: u32) -> String {
        because(&trash::Error::Os { code: code as i32, description: "windows error".to_string() })
    }

    #[test]
    fn windows_codes_become_words() {
        for (code, words) in [
            (0x8027_0028, "because another program is using it."),
            (0x8027_0027, "because another program is using it."),
            (0x8027_0022, "because you are not allowed to delete it."),
            (0x8027_0036, "because there is none for the place it is in."),
            (0x8027_0037, "because it is too big."),
            (0x8027_0035, "because the system refused it (error 0x80270035)."),
            (0x8027_0099, "because the system refused it (error 0x80270099)."),
        ] {
            assert_eq!(windows(code), words);
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn a_full_disk_and_a_folder_not_allowed_are_said() {
        let refused = |kind: std::io::ErrorKind| {
            because(&trash::Error::FileSystem { path: "/a".into(), source: kind.into() })
        };
        assert_eq!(refused(std::io::ErrorKind::StorageFull), "because the disk is full.");
        assert!(refused(std::io::ErrorKind::PermissionDenied).contains("not allowed"));
    }
}
