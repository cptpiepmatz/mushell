include!(concat!(env!("OUT_DIR"), "/version.rs"));

#[repr(C)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

#[cfg(feature = "semver")]
pub enum UnsupportedVersionSuffixError {
    Prerelease(semver::Prerelease),
    BuildMetadata(semver::BuildMetadata)
}

#[cfg(feature = "semver")]
impl TryFrom<semver::Version> for Version {
    type Error = UnsupportedVersionSuffixError;
    
    fn try_from(version: semver::Version) -> Result<Self, Self::Error> {
        if !version.pre.is_empty() {
            return Err(UnsupportedVersionSuffixError::Prerelease(version.pre));
        }

        if !version.build.is_empty() {
            return Err(UnsupportedVersionSuffixError::BuildMetadata(version.build));
        }
        
        Ok(Version {
            major: version.major,
            minor: version.minor,
            patch: version.patch,
        })
    }
}

#[cfg(feature = "semver")]
impl From<Version> for semver::Version {
    fn from(version: Version) -> Self {
        semver::Version {
            major: version.major,
            minor: version.minor,
            patch: version.patch,
            pre: Default::default(),
            build: Default::default(),
        }
    }
}
