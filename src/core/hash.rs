use anyhow::{Result, anyhow, bail};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

enum Algorithm {
    Md5(Md5),
    Sha1(Sha1),
    Sha256(Sha256),
}

pub struct HashVerifier {
    algorithm: Algorithm,
    expected_value: String,
}

impl HashVerifier {
    pub fn new(prefixed_hash: &str) -> Result<Self> {
        let (algorithm, expected_value) = validate_hash(prefixed_hash)?;

        let algorithm = match algorithm.as_str() {
            "md5" => Algorithm::Md5(Md5::new()),
            "sha1" => Algorithm::Sha1(Sha1::new()),
            "sha256" => Algorithm::Sha256(Sha256::new()),
            _ => unreachable!(),
        };

        Ok(Self { algorithm, expected_value })
    }

    pub fn update(&mut self, data: &[u8]) {
        match &mut self.algorithm {
            Algorithm::Md5(h) => h.update(data),
            Algorithm::Sha1(h) => h.update(data),
            Algorithm::Sha256(h) => h.update(data),
        }
    }

    pub fn verify(self) -> Result<()> {
        let actual = match self.algorithm {
            Algorithm::Md5(h) => hex::encode(h.finalize()),
            Algorithm::Sha1(h) => hex::encode(h.finalize()),
            Algorithm::Sha256(h) => hex::encode(h.finalize()),
        };

        if actual != self.expected_value {
            bail!("Hash verification failed: hash mismatch");
        }

        Ok(())
    }
}

pub fn verify_file(path: impl AsRef<Path>, prefixed_hash: &str) -> Result<()> {
    let mut verifier = HashVerifier::new(prefixed_hash)?;
    let mut file = std::fs::File::open(path)?;
    let mut buffer = [0u8; 8192];

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        verifier.update(&buffer[..bytes_read]);
    }

    verifier.verify()
}

fn validate_hash(prefixed_hash: &str) -> Result<(String, String)> {
    let (algorithm, expected_value) =
        prefixed_hash.split_once(':').ok_or_else(|| anyhow!("Invalid hash: {}", prefixed_hash))?;

    let algorithm = algorithm.to_ascii_lowercase();
    let expected_value = expected_value.to_ascii_lowercase();

    let expected_length = match algorithm.as_str() {
        "md5" => 32,
        "sha1" => 40,
        "sha256" => 64,
        _ => bail!("Unsupported hash algorithm: {}", algorithm),
    };

    if expected_value.len() != expected_length || !expected_value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("Invalid {} hash", algorithm);
    }

    Ok((algorithm, expected_value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_md5() {
        let result = validate_hash("md5:d41d8cd98f00b204e9800998ecf8427e");

        assert_eq!(result.unwrap(), ("md5".to_string(), "d41d8cd98f00b204e9800998ecf8427e".to_string()));
    }

    #[test]
    fn test_validate_sha1() {
        let hash = "sha1:da39a3ee5e6b4b0d3255bfef95601890afd80709";

        assert!(validate_hash(hash).is_ok());
    }

    #[test]
    fn test_validate_sha256() {
        let hash = "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

        assert!(validate_hash(hash).is_ok());
    }

    #[test]
    fn test_validate_normalizes_to_lowercase() {
        let hash = "SHA256:E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855";

        let (algorithm, expected_value) = validate_hash(hash).unwrap();

        assert_eq!(algorithm, "sha256");
        assert_eq!(expected_value, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn test_validate_missing_separator() {
        let result = validate_hash("sha256");

        assert!(result.is_err());
    }

    #[test]
    fn test_validate_unsupported_algorithm() {
        let result = validate_hash("sha512:abcd");

        assert!(result.is_err());
    }

    #[test]
    fn test_validate_invalid_length() {
        let result = validate_hash("md5:abcd");

        assert!(result.is_err());
    }

    #[test]
    fn test_validate_non_hexadecimal_value() {
        let result = validate_hash("md5:zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz");

        assert!(result.is_err());
    }

    #[test]
    fn test_verify_sha256() {
        let mut verifier =
            HashVerifier::new("sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855").unwrap();

        verifier.update(b"");

        assert!(verifier.verify().is_ok());
    }

    #[test]
    fn test_verify_mismatch() {
        let mut verifier =
            HashVerifier::new("sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855").unwrap();

        verifier.update(b"Hello World");

        assert!(verifier.verify().is_err());
    }

    #[test]
    fn test_verify_multiple_updates() {
        let mut verifier =
            HashVerifier::new("sha256:a591a6d40bf420404a011733cfb7b190d62c65bf0bcda32b57b277d9ad9f146e").unwrap();

        verifier.update(b"Hello ");
        verifier.update(b"World");

        assert!(verifier.verify().is_ok());
    }

    #[test]
    fn test_verify_file() {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), b"Hello World").unwrap();

        let result =
            verify_file(file.path(), "sha256:a591a6d40bf420404a011733cfb7b190d62c65bf0bcda32b57b277d9ad9f146e");

        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_file_mismatch() {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), b"Hello World").unwrap();

        let result =
            verify_file(file.path(), "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");

        assert!(result.is_err());
    }

    #[test]
    fn test_verify_file_not_found() {
        let result = verify_file(
            "/nonexistent/file.txt",
            "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_verify_empty_file() {
        let file = tempfile::NamedTempFile::new().unwrap();

        let result =
            verify_file(file.path(), "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");

        assert!(result.is_ok());
    }
}
