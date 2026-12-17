use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

pub(crate) fn profile_path(dir: &str, name: &str) -> Result<PathBuf> {
    // Keep names in one directory and on one line when listed.
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.chars().any(|c| matches!(c, '/' | '\0' | '\n' | '\r'))
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("Invalid profile name: {name:?}"),
        ));
    }
    Ok(Path::new(dir).join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_names_are_single_path_components() {
        for invalid in [
            "",
            ".",
            "..",
            "../other",
            "/absolute",
            "a/b",
            "a\0b",
            "a\nb",
            "a\rb",
        ] {
            assert!(profile_path("/profiles", invalid).is_err(), "{invalid:?}");
        }
        for valid in ["com.example.app", "template-1", "local_profile"] {
            assert_eq!(
                profile_path("/profiles", valid).unwrap(),
                Path::new("/profiles").join(valid)
            );
        }
    }
}
