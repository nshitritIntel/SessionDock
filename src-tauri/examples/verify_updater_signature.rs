use std::{env, error::Error, fs, io};

use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn decode_envelope(value: &str, message: &'static str) -> Result<String, Box<dyn Error>> {
    let decoded = STANDARD
        .decode(value.trim())
        .map_err(|_| invalid(message))?;
    String::from_utf8(decoded)
        .map_err(|_| invalid(message))
        .map_err(Into::into)
}

fn require_exact_version<'a>(
    trusted_comment: &'a str,
    expected_version: &str,
) -> Result<&'a str, Box<dyn Error>> {
    let mut versions = trusted_comment
        .split('\t')
        .filter_map(|field| field.strip_prefix("version:"));
    let version = versions
        .next()
        .ok_or_else(|| invalid("The updater signature has no signed version."))?;
    if versions.next().is_some() {
        return Err(invalid("The updater signature has multiple signed versions.").into());
    }
    if version != expected_version {
        return Err(invalid("The updater signature version does not match.").into());
    }
    Ok(version)
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args_os().skip(1);
    let installer_path = arguments
        .next()
        .ok_or_else(|| invalid("The installer path is required."))?;
    let signature_path = arguments
        .next()
        .ok_or_else(|| invalid("The signature path is required."))?;
    let expected_version = arguments
        .next()
        .ok_or_else(|| invalid("The expected version is required."))?
        .into_string()
        .map_err(|_| invalid("The expected version is invalid."))?;
    if arguments.next().is_some() {
        return Err(invalid("Unexpected signature verifier arguments.").into());
    }

    let encoded_public_key = if cfg!(feature = "dev-updater") {
        env::var("SESSIONDOCK_DEV_UPDATER_PUBLIC_KEY")
            .map_err(|_| invalid("The Dev updater public key is required."))?
    } else if cfg!(feature = "dev-edition") {
        return Err(invalid("This Dev build has no updater trust key.").into());
    } else {
        let config: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json"))?;
        config["plugins"]["updater"]["pubkey"]
            .as_str()
            .ok_or_else(|| invalid("The bundled Stable updater public key is required."))?
            .to_owned()
    };
    let public_key_document = decode_envelope(
        &encoded_public_key,
        "The updater public key encoding is invalid.",
    )?;
    let public_key = PublicKey::decode(&public_key_document)?;

    let encoded_signature = fs::read_to_string(signature_path)?;
    let signature_document = decode_envelope(
        &encoded_signature,
        "The updater signature encoding is invalid.",
    )?;
    let signature = Signature::decode(&signature_document)?;
    let installer = fs::read(installer_path)?;
    public_key.verify(&installer, &signature, true)?;
    require_exact_version(signature.trusted_comment(), &expected_version)?;

    println!("Verified updater signature for {expected_version}.");
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Updater signature verification failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::require_exact_version;

    #[test]
    fn requires_one_exact_signed_version() {
        assert_eq!(
            require_exact_version(
                "timestamp:1\tfile:SessionDock.exe\tversion:2.1.3-dev.16",
                "2.1.3-dev.16"
            )
            .unwrap(),
            "2.1.3-dev.16"
        );
        assert!(
            require_exact_version("timestamp:1\tfile:SessionDock.exe", "2.1.3-dev.16").is_err()
        );
        assert!(require_exact_version("version:2.1.3-dev.15", "2.1.3-dev.16").is_err());
        assert!(require_exact_version(
            "version:2.1.3-dev.16\tversion:2.1.3-dev.16",
            "2.1.3-dev.16"
        )
        .is_err());
    }
}
