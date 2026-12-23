//! The signature of a release. The release workflow (script/sign-release.sh)
//! writes `SHA256SUMS`, the version and the SHA-256 of every asset, and signs
//! it with minisign (`SHA256SUMS.minisig`). An update is installed only when
//! one of the keys in this app signed that file, for that version, and the
//! download is the file it lists. Every system goes through this; macOS also
//! checks the app's code signature (`updater`).

use std::io::Read as _;
use std::path::Path;

use minisign_verify::{PublicKey, Signature};
use sha2::{Digest as _, Sha256};

use crate::pi::Version;

pub const SUMS_FILE: &str = "SHA256SUMS";
pub const SIGNATURE_FILE: &str = "SHA256SUMS.minisig";

/// Keys whose signature is accepted, as minisign writes them (`*.pub`). To
/// change the key, first release an app that has the new one next to the old
/// one, and sign with the new one after that.
const PUBLIC_KEYS: &[&str] = &[include_str!("../assets/update-signing.pub")];

/// The SHA-256 (lowercase hex) the signed `sums` give `asset` of `version`.
/// Fails unless a key of this app signed them, for this version, and it is
/// newer than `current`.
pub fn signed_sha256(
    sums: &[u8],
    signature: &[u8],
    asset: &str,
    version: Version,
    current: Version,
) -> Result<String, String> {
    // Testing aid: trust another key, to try updates that a test key signed.
    #[cfg(debug_assertions)]
    if let Ok(key) = std::env::var("PI_GPUI_UPDATE_KEY") {
        let key = format!("untrusted comment: test key\n{key}");
        return signed_sha256_with(&[&key], sums, signature, asset, version, current);
    }
    signed_sha256_with(PUBLIC_KEYS, sums, signature, asset, version, current)
}

fn signed_sha256_with(
    keys: &[&str],
    sums: &[u8],
    signature: &[u8],
    asset: &str,
    version: Version,
    current: Version,
) -> Result<String, String> {
    let signed = std::str::from_utf8(signature)
        .ok()
        .and_then(|text| Signature::decode(text).ok())
        .is_some_and(|signature| {
            keys.iter()
                .filter_map(|key| PublicKey::decode(key).ok())
                .any(|key| key.verify(sums, &signature, false).is_ok())
        });
    if !signed {
        return Err(t!("update-signature-not-valid", version = version));
    }
    let sums = String::from_utf8_lossy(sums);
    let mut lines = sums.lines();
    // An older release put in the place of a new one is signed too.
    let signed_version = lines
        .next()
        .and_then(|line| line.strip_prefix("# pi-gpui "))
        .and_then(Version::find_in);
    if signed_version != Some(version) || version <= current {
        return Err(t!(
            "update-signature-other-version",
            version = version,
            found = signed_version.map_or_else(|| "?".to_string(), |found| found.to_string())
        ));
    }
    lines
        .filter_map(|line| line.split_once("  "))
        .find(|(_, name)| *name == asset)
        .map(|(sha256, _)| sha256.to_ascii_lowercase())
        .ok_or_else(|| t!("update-signature-other-file", file = asset))
}

/// `file` is the one with this SHA-256. Reads the whole file: call it off the
/// UI thread.
pub fn check_sha256(file: &Path, sha256: &str) -> Result<(), String> {
    let mut reader = std::fs::File::open(file).map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    if format!("{:x}", hasher.finalize()) != sha256 {
        return Err(t!("update-download-changed"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made with minisign and a key that was thrown away afterwards:
    //   minisign -G -W -p test.pub -s test.key
    //   minisign -S -s test.key -m SHA256SUMS -t "Pi GPUI 1.2.3"
    const TEST_KEY: &str = "untrusted comment: minisign public key 42FE23310D2A2B90
RWSQKyoNMSP+Qt8Q6fOn+jlLTAnt11G8V5PD5ROl2MLJowTdQsQCceyG";
    const OTHER_KEY: &str = "untrusted comment: minisign public key 766238D0788C4282
RWSCQox40DhidocFz5kiDEfo8M1fF+/M162hjHZI0dbYDOZKP1fwiv1m";
    const SUMS: &str = "# pi-gpui 1.2.3
9e691d5adacf0e102f203100842ffaba4e2a7dfe3dbd536827d3c0db8c7e88f1  Pi-GPUI-1.2.3-aarch64.zip
d9298a10d1b0735837dc4bd85dac641b0f3cef27a47e5d53a54f2f3f5b2fcffa  pi-compat.json
";
    const SIGNATURE: &str = "untrusted comment: signature from minisign secret key
RUSQKyoNMSP+QkTVPISBmqRyy5malA+SH92moLec4pWjYZM9zV9w7VqkJyHx16702tJEBhve9PqnNjxbt43Tzw48ZHOD3gF0qwU=
trusted comment: Pi GPUI 1.2.3
25/h+iUnUGh9g681hynMa70hiXdMK0bDcnBM6N9m4RLVOtVMElowypSybGuNusNK/zrXKCtUu2153YnXXmydAg==
";
    const ASSET: &str = "Pi-GPUI-1.2.3-aarch64.zip";

    fn version(text: &str) -> Version {
        Version::find_in(text).unwrap()
    }

    /// The answer for release `release` in an app of version 1.2.2.
    fn check(
        keys: &[&str],
        sums: &str,
        signature: &str,
        asset: &str,
        release: &str,
    ) -> Result<String, String> {
        signed_sha256_with(
            keys,
            sums.as_bytes(),
            signature.as_bytes(),
            asset,
            version(release),
            version("1.2.2"),
        )
    }

    #[test]
    fn a_signed_release_gives_the_hash_of_its_asset() {
        let sha256 = "9e691d5adacf0e102f203100842ffaba4e2a7dfe3dbd536827d3c0db8c7e88f1";
        assert_eq!(
            check(&[TEST_KEY], SUMS, SIGNATURE, ASSET, "1.2.3").as_deref(),
            Ok(sha256)
        );
        // While the key is being changed, an app has two.
        assert_eq!(
            check(&[OTHER_KEY, TEST_KEY], SUMS, SIGNATURE, ASSET, "1.2.3").as_deref(),
            Ok(sha256)
        );
    }

    #[test]
    fn sums_nobody_trusted_signed_are_refused() {
        let refused = Err(t!("update-signature-not-valid", version = "1.2.3"));
        let changed = SUMS.replacen("9e69", "9e68", 1);
        let other_comment = SIGNATURE.replace("Pi GPUI 1.2.3", "Pi GPUI 1.2.4");
        for (keys, sums, signature) in [
            (&[OTHER_KEY][..], SUMS, SIGNATURE),
            (PUBLIC_KEYS, SUMS, SIGNATURE),
            (&[], SUMS, SIGNATURE),
            (&[TEST_KEY], changed.as_str(), SIGNATURE),
            (&[TEST_KEY], SUMS, other_comment.as_str()),
            (&[TEST_KEY], SUMS, ""),
            (&[TEST_KEY], SUMS, "Not Found"),
        ] {
            assert_eq!(check(keys, sums, signature, ASSET, "1.2.3"), refused);
        }
    }

    #[test]
    fn a_signature_counts_only_for_its_own_release() {
        // A signed older release served as a new one.
        assert_eq!(
            check(&[TEST_KEY], SUMS, SIGNATURE, ASSET, "1.2.4"),
            Err(t!(
                "update-signature-other-version",
                version = "1.2.4",
                found = "1.2.3"
            ))
        );
        // The version that runs already, and a newer one that runs.
        for current in ["1.2.3", "1.3.0"] {
            let answer = signed_sha256_with(
                &[TEST_KEY],
                SUMS.as_bytes(),
                SIGNATURE.as_bytes(),
                ASSET,
                version("1.2.3"),
                version(current),
            );
            assert!(answer.is_err(), "{current}");
        }
        let other = "Pi-GPUI-1.2.3-x86_64.zip";
        assert_eq!(
            check(&[TEST_KEY], SUMS, SIGNATURE, other, "1.2.3"),
            Err(t!("update-signature-other-file", file = other))
        );
    }

    #[test]
    fn a_changed_download_is_refused() {
        let file = std::env::temp_dir().join(format!("pi-gpui-sha256-{}", std::process::id()));
        let sha256 = check(&[TEST_KEY], SUMS, SIGNATURE, ASSET, "1.2.3").unwrap();
        std::fs::write(&file, "an archive").unwrap();
        assert_eq!(check_sha256(&file, &sha256), Ok(()));
        std::fs::write(&file, "an archivE").unwrap();
        assert_eq!(
            check_sha256(&file, &sha256),
            Err(t!("update-download-changed"))
        );
        std::fs::remove_file(&file).unwrap();
        assert!(check_sha256(&file, &sha256).is_err());
    }

    /// A key that cannot be read would refuse every update without a word.
    #[test]
    fn the_keys_of_this_app_can_be_read() {
        for key in PUBLIC_KEYS {
            assert!(PublicKey::decode(key).is_ok(), "{key}");
        }
    }
}
