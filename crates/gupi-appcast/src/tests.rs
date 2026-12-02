use super::*;
use ed25519_dalek::{Signature, Verifier};

fn write_sums(dir: &Path, names: &[&str]) {
    let sums: String = names
        .iter()
        .map(|name| format!("{}  {name}\n", sha256(&dir.join(name)).unwrap()))
        .collect();
    fs::write(dir.join("SHA256SUMS"), sums).unwrap();
}

#[test]
fn appcasts_sign_exact_package_bytes_and_reject_a_different_public_key() {
    let directory = tempfile::tempdir().unwrap();
    let key = SigningKey::from_bytes(&[7; 32]);
    let public = BASE64_STANDARD.encode(key.verifying_key().as_bytes());
    assert_eq!(public_key(&public).unwrap(), public);
    assert!(signing_key(&BASE64_STANDARD.encode([7; 32]), &public).is_ok());
    assert!(signing_key(&BASE64_STANDARD.encode([8; 32]), &public).is_err());
    let packages = [
        "Gupi_1.2.3_aarch64_macos.zip",
        "Gupi_1.2.3_x86_64_macos.zip",
        "Gupi_1.2.3_x86_64_macos_development.zip",
        "Gupi_1.2.3_x64_zh-CN.msi",
        "Gupi_1.2.3_amd64.deb",
    ];
    for name in packages {
        fs::write(directory.path().join(name), b"signed package bytes").unwrap();
    }
    write_sums(directory.path(), &packages);
    let feeds = write_appcasts(directory.path(), "1.2.3", "suxiaoshao/gupi", &key).unwrap();
    assert_eq!(
        feeds,
        [
            "appcast-macos-aarch64.xml",
            "appcast-macos-x86_64.xml",
            "appcast-windows-zh-CN.xml"
        ]
    );
    for feed in feeds {
        let xml = fs::read_to_string(directory.path().join(&feed)).unwrap();
        assert_eq!(
            xml.contains("<sparkle:minimumSystemVersion>12.0</sparkle:minimumSystemVersion>"),
            feed.starts_with("appcast-macos-")
        );
        let signature = xml
            .split("sparkle:edSignature=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let signature = Signature::from_slice(&BASE64_STANDARD.decode(signature).unwrap()).unwrap();
        assert!(
            key.verifying_key()
                .verify(b"signed package bytes", &signature)
                .is_ok()
        );
        assert!(
            key.verifying_key()
                .verify(b"tampered package bytes", &signature)
                .is_err()
        );
        assert!(xml.contains("releases/download/v1.2.3/"));
    }
}

#[test]
fn only_packages_matching_the_collected_checksums_are_signed() {
    let directory = tempfile::tempdir().unwrap();
    let dir = directory.path();
    for name in ["Gupi_1.2.3_x64_en-US.msi", "Gupi_1.2.3_amd64.deb"] {
        fs::write(dir.join(name), name).unwrap();
    }
    write_sums(dir, &["Gupi_1.2.3_x64_en-US.msi", "Gupi_1.2.3_amd64.deb"]);
    let key = SigningKey::from_bytes(&[7; 32]);
    let sign = || write_appcasts(dir, "1.2.3", "suxiaoshao/gupi", &key);

    fs::write(
        dir.join("Gupi_1.2.3_x64_en-US.msi"),
        b"replaced after collection",
    )
    .unwrap();
    assert!(sign().is_err());
    assert!(!dir.join("appcast-windows-en-US.xml").exists());

    fs::write(dir.join("SHA256SUMS"), "0000  ../outside.msi\n").unwrap();
    assert!(sign().is_err());

    fs::write(dir.join("SHA256SUMS"), "").unwrap();
    assert!(sign().is_err());

    fs::remove_file(dir.join("SHA256SUMS")).unwrap();
    assert!(sign().is_err());
}
