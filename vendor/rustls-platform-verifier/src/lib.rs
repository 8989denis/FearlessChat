//! Lokalny zamiennik `rustls-platform-verifier` (patch w Cargo.toml).
//!
//! Oryginał na Androidzie wymaga mostu do JVM i dodatkowego komponentu
//! Kotlin w projekcie Gradle, którego `dx` nie generuje – weryfikacja TLS
//! kończyła się paniką „Expect rustls-platform-verifier to be initialized”.
//! Ten zamiennik sprawdza łańcuch certyfikatów korzeniami Mozilli
//! (`webpki-roots`) i działa na każdej platformie bez zależności od systemowego
//! magazynu certyfikatów. Publiczne API pokrywa to, czego używa `reqwest`.

use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::WebPkiServerVerifier;
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, Error as TlsError, RootCertStore, SignatureScheme};

/// Błąd budowy weryfikatora (kompatybilny z `?` w reqwest).
#[derive(Debug)]
pub struct Error(String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// Weryfikator certyfikatów serwera: wbudowane korzenie Mozilli + opcjonalne
/// dodatkowe certyfikaty podane przez aplikację.
#[derive(Debug)]
pub struct Verifier {
    inner: Arc<WebPkiServerVerifier>,
}

impl Verifier {
    /// Weryfikator z korzeniami Mozilli i domyślnym dostawcą kryptografii.
    pub fn new(provider: Arc<CryptoProvider>) -> Result<Self, Error> {
        Self::with_extra_roots(provider, Vec::new())
    }

    /// Jak [`Verifier::new`], plus dodatkowe certyfikaty zaufane aplikacji.
    pub fn new_with_extra_roots(
        extra_roots: Vec<CertificateDer<'static>>,
        provider: Arc<CryptoProvider>,
    ) -> Result<Self, Error> {
        Self::with_extra_roots(provider, extra_roots)
    }

    fn with_extra_roots(
        provider: Arc<CryptoProvider>,
        extra_roots: Vec<CertificateDer<'static>>,
    ) -> Result<Self, Error> {
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        // Nieczytelne dodatkowe certyfikaty nie są błędem – po prostu je pomijamy.
        let _ = roots.add_parsable_certificates(extra_roots);
        let inner = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider)
            .build()
            .map_err(|error| Error(error.to_string()))?;
        Ok(Self { inner })
    }
}

impl ServerCertVerifier for Verifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        self.inner
            .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }

    fn requires_raw_public_keys(&self) -> bool {
        self.inner.requires_raw_public_keys()
    }

    fn root_hint_subjects(&self) -> Option<&[rustls::DistinguishedName]> {
        self.inner.root_hint_subjects()
    }
}
