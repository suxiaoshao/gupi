use super::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signer, SigningKey};
use std::fs;
use std::fs::OpenOptions;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::System::ApplicationInstallationAndServicing::{
    MSIDBOPEN_CREATE, MSIDBOPEN_READONLY, MsiCloseHandle, MsiDatabaseCommit, MsiOpenDatabaseW,
};

#[test]
fn only_a_verified_and_locked_msi_reaches_installation() {
    let parent = tempfile::tempdir().unwrap();
    let directory = parent.path().join("staging");
    fs::create_dir(&directory).unwrap();
    let installer = directory.join("update.msi");
    let path: Vec<_> = installer.as_os_str().encode_wide().chain([0]).collect();
    let mut database = 0;
    unsafe {
        assert_eq!(
            MsiOpenDatabaseW(path.as_ptr(), MSIDBOPEN_CREATE, &mut database),
            0
        );
        assert_eq!(MsiDatabaseCommit(database), 0);
        assert_eq!(MsiCloseHandle(database), 0);
    }
    let expected = fs::read(&installer).unwrap();
    let signing_key = SigningKey::from_bytes(&[7; 32]);
    let public_key = STANDARD.encode(signing_key.verifying_key().as_bytes());
    let signature = STANDARD.encode(signing_key.sign(&expected).to_bytes());
    let plan: InstallPlan = serde_json::from_value(serde_json::json!({
        "parent": 1,
        "installer": installer,
        "executable": parent.path().join("Gupi.exe"),
        "log": parent.path().join("update.log"),
        "failure_message": "The update could not be installed.",
        "signature": { "length": expected.len(), "encoded": signature },
    }))
    .unwrap();

    fs::write(&installer, vec![0; expected.len()]).unwrap();
    let rejected: io::Result<()> =
        plan.verify_and_install(&public_key, |_| panic!("unverified MSI was used"));
    assert_eq!(rejected.unwrap_err().kind(), io::ErrorKind::InvalidData);

    fs::write(&installer, &expected).unwrap();
    plan.verify_and_install(&public_key, |path| {
        assert_eq!(fs::read(path)?, expected);
        assert!(OpenOptions::new().write(true).open(path).is_err());
        assert!(fs::rename(&directory, parent.path().join("renamed")).is_err());
        let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut database = 0;
        unsafe {
            assert_eq!(
                MsiOpenDatabaseW(path.as_ptr(), MSIDBOPEN_READONLY, &mut database),
                0
            );
            assert_eq!(MsiCloseHandle(database), 0);
        }
        Ok(())
    })
    .unwrap();
    fs::remove_file(&installer).unwrap();
}
