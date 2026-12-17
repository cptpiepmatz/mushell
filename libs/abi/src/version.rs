use std::ffi::CString;

include!(concat!(env!("OUT_DIR"), "/version.rs"));

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoreVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Version {
    pub core: CoreVersion,
    pub pre: CString,
    pub build: CString,
}

impl From<CoreVersion> for Version {
    fn from(core: CoreVersion) -> Self {
        Self {
            core,
            pre: CString::default(),
            build: CString::default(),
        }
    }
}

#[cfg(feature = "semver")]
#[derive(Debug)]
pub enum UnsupportedVersionSuffixError {
    Prerelease(semver::Prerelease),
    BuildMetadata(semver::BuildMetadata),
}

#[cfg(feature = "semver")]
impl TryFrom<semver::Version> for CoreVersion {
    type Error = UnsupportedVersionSuffixError;

    fn try_from(version: semver::Version) -> Result<Self, Self::Error> {
        if !version.pre.is_empty() {
            return Err(UnsupportedVersionSuffixError::Prerelease(version.pre));
        }

        if !version.build.is_empty() {
            return Err(UnsupportedVersionSuffixError::BuildMetadata(version.build));
        }

        Ok(CoreVersion {
            major: version.major,
            minor: version.minor,
            patch: version.patch,
        })
    }
}

#[cfg(feature = "semver")]
impl From<CoreVersion> for semver::Version {
    fn from(version: CoreVersion) -> Self {
        semver::Version {
            major: version.major,
            minor: version.minor,
            patch: version.patch,
            pre: Default::default(),
            build: Default::default(),
        }
    }
}

#[cfg(feature = "semver")]
impl From<semver::Version> for Version {
    fn from(version: semver::Version) -> Self {
        Self {
            core: CoreVersion {
                major: version.major,
                minor: version.minor,
                patch: version.patch,
            },
            pre: CString::new(version.pre.as_str())
                .expect("semver prerelease cannot contain NUL bytes"),
            build: CString::new(version.build.as_str())
                .expect("semver build metadata cannot contain NUL bytes"),
        }
    }
}

#[cfg(feature = "semver")]
#[derive(Debug)]
pub enum ParseVersionError {
    InvalidUtf8(std::str::Utf8Error),
    InvalidSemver(semver::Error),
}

#[cfg(feature = "semver")]
impl TryFrom<Version> for semver::Version {
    type Error = ParseVersionError;

    fn try_from(version: Version) -> Result<Self, Self::Error> {
        Ok(Self {
            major: version.core.major,
            minor: version.core.minor,
            patch: version.core.patch,
            pre: semver::Prerelease::new(
                version
                    .pre
                    .to_str()
                    .map_err(ParseVersionError::InvalidUtf8)?,
            )
            .map_err(ParseVersionError::InvalidSemver)?,
            build: semver::BuildMetadata::new(
                version
                    .build
                    .to_str()
                    .map_err(ParseVersionError::InvalidUtf8)?,
            )
            .map_err(ParseVersionError::InvalidSemver)?,
        })
    }
}
