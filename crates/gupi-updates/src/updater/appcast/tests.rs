use super::*;
use ed25519_dalek::{Signer, SigningKey};

#[test]
fn the_selected_release_signature_authenticates_only_the_published_installer() {
    let version = "1.2.3";
    let package =
        "https://github.com/suxiaoshao/gupi/releases/download/v1.2.3/Gupi_1.2.3_x64_en-US.msi";
    let installer = b"signed file";
    let signing_key = SigningKey::from_bytes(&[7; 32]);
    let public_key = STANDARD.encode(signing_key.verifying_key().as_bytes());
    let signature = STANDARD.encode(signing_key.sign(installer).to_bytes());
    let xml = format!(
        r#"<rss xmlns:s="{SPARKLE}"><channel><item><s:version>{version}</s:version>
            <enclosure url="{package}" length="{}" s:edSignature="{signature}" />
        </item></channel></rss>"#,
        installer.len(),
    );

    let proof = parse(&xml, version, package).unwrap();
    assert!(proof.verify(&public_key, installer).is_ok());
    assert!(proof.verify(&public_key, b"other bytes").is_err());
    assert!(parse(&xml, "1.2.2", package).is_err());
    assert!(parse(&xml, version, "https://example.com/unrelated.msi").is_err());
    let wrong_namespace = xml.replace(SPARKLE, "https://example.com/metadata");
    assert!(parse(&wrong_namespace, version, package).is_err());
}
