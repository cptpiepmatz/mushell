use crate::String;

include!(concat!(env!("OUT_DIR"), "/version.rs"));

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoreVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

#[repr(C)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Version {
    pub core: CoreVersion,
    pub pre: String,
    pub build: String,
}

impl From<CoreVersion> for Version {
    fn from(core: CoreVersion) -> Self {
        Self {
            core,
            pre: String::default(),
            build: String::default(),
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
            pre: version.pre.as_str().to_owned().into(),
            build: version.build.as_str().to_owned().into(),
        }
    }
}

#[cfg(feature = "semver")]
#[derive(Debug)]
pub enum ParseVersionError {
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
            pre: semver::Prerelease::new(&version.pre).map_err(ParseVersionError::InvalidSemver)?,
            build: semver::BuildMetadata::new(&version.build)
                .map_err(ParseVersionError::InvalidSemver)?,
        })
    }
}
