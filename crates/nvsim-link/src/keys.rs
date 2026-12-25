// SPDX-License-Identifier: GPL-3.0-only

//! Who is who: the key of a host, and the secret word of its session.
//!
//! Both sides show who they are in the handshake of TLS 1.3, with a raw public key (RFC 7250) and no certificate. The
//! host makes its key anew for every session. A guest makes the key of its side from the word, so whoever finishes the
//! handshake knows the word, and no message is read before that. A guest shows its key only to the machine that it was
//! looking for, and nobody can use what it showed a second time.

use std::fmt;
use std::io;
use std::sync::Arc;

use quinn_proto::ConnectionId;
use quinn_proto::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn_proto::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use quinn_proto::rustls::client::{AlwaysResolvesClientRawPublicKeys, Resumption};
use quinn_proto::rustls::crypto::{
    CryptoProvider, WebPkiSupportedAlgorithms, ring as provider,
    verify_tls13_signature_with_raw_key,
};
use quinn_proto::rustls::pki_types::{
    CertificateDer, PrivatePkcs8KeyDer, ServerName, SubjectPublicKeyInfoDer, UnixTime,
};
use quinn_proto::rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use quinn_proto::rustls::server::{AlwaysResolvesServerRawPublicKeys, NoServerSessionStorage};
use quinn_proto::rustls::sign::CertifiedKey;
use quinn_proto::rustls::version::TLS13;
use quinn_proto::rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig,
    SignatureScheme,
};
use ring::hmac;
use ring::rand::{SecureRandom as _, SystemRandom};

/// What both sides speak. A version that says something else on the streams has another name.
const PROTOCOL: &[u8] = b"nvsim-link/1";

/// The version of a private Ed25519 key with nothing but the 32 bytes that follow (RFC 8410, section 7).
const PRIVATE_KEY: [u8; 16] = [
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
];

/// The secret word of a session. Whoever knows it may knock.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Word(pub [u8; Self::BYTES]);

/// What a guest recognises the host by: a hash of its public key, and of the word. Without the word nobody can find out
/// whether a key has this fingerprint.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Fingerprint(pub [u8; Self::BYTES]);

impl Word {
    pub const BYTES: usize = 8;

    /// A word that nobody can guess.
    pub fn random() -> io::Result<Self> {
        random().map(Self)
    }

    /// 32 bytes that nobody can work out who does not know the word. Each use has a name of its own.
    fn makes(self, name: &str, of: &[u8]) -> [u8; 32] {
        let key = hmac::Key::new(hmac::HMAC_SHA256, &self.0);
        let mut context = hmac::Context::with_key(&key);
        context.update(name.as_bytes());
        context.update(&[0]);
        context.update(of);
        let mut made = [0; 32];
        made.copy_from_slice(context.sign().as_ref());
        made
    }

    /// What a guest writes on its first packet, in the place of the id that QUIC lets it choose: 8 random bytes, and 12
    /// that only the word makes of them. So a host sees whether a stranger knocks before it works out anything.
    pub fn knock(self) -> io::Result<ConnectionId> {
        Ok(self.knock_with(random()?))
    }

    fn knock_with(self, chance: [u8; 8]) -> ConnectionId {
        let mut knock = [0; 20];
        knock[..8].copy_from_slice(&chance);
        knock[8..].copy_from_slice(&self.makes("knock", &chance)[..12]);
        ConnectionId::new(&knock)
    }

    /// Whether whoever wrote this knows the word, or has seen somebody else's packet.
    pub fn is_knock(self, knock: &[u8]) -> bool {
        let chance = knock.first_chunk();
        chance.is_some_and(|chance| {
            let right = self.knock_with(*chance);
            // It takes as long for a wrong one as for the right one.
            let differs = right
                .iter()
                .zip(knock)
                .fold(0, |bits, (a, b)| bits | (a ^ b));
            knock.len() == right.len() && differs == 0
        })
    }

    /// The key that all guests share.
    pub fn key_of_guests(self) -> Arc<CertifiedKey> {
        key(&self.makes("guest", &[]))
    }
}

impl Fingerprint {
    pub const BYTES: usize = 8;

    fn of(public_key: &[u8], word: Word) -> Self {
        let mut short = [0; Self::BYTES];
        short.copy_from_slice(&word.makes("host", public_key)[..Self::BYTES]);
        Self(short)
    }
}

/// Neither may stand in a log.
impl fmt::Debug for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Word(..)")
    }
}

impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fingerprint(..)")
    }
}

/// The cryptography of the ring crate, with the one key exchange that is fast.
#[expect(
    deprecated,
    reason = "it warns of quantum computers, and nobody will want to read an old game session with one"
)]
fn crypto() -> CryptoProvider {
    CryptoProvider {
        kx_groups: vec![provider::kx_group::X25519],
        ..provider::default_provider()
    }
}

/// Bytes from the system that nobody can guess.
fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    let filled = SystemRandom::new().fill(&mut bytes);
    filled.map_err(|_| io::Error::other("the system gives no random numbers"))?;
    Ok(bytes)
}

/// The key pair that these 32 bytes stand for, in the form that a handshake wants.
pub fn key(secret: &[u8; 32]) -> Arc<CertifiedKey> {
    let private = [&PRIVATE_KEY[..], secret].concat();
    let private = provider::sign::any_eddsa_type(&PrivatePkcs8KeyDer::from(private));
    let private = private.expect("any 32 bytes are an Ed25519 key");
    let public = private.public_key().expect("Ed25519 keys have this form");
    let public = CertificateDer::from(public.to_vec());
    Arc::new(CertifiedKey::new(vec![public], private))
}

fn public(key: &CertifiedKey) -> &[u8] {
    key.cert.first().map_or(&[], AsRef::as_ref)
}

/// What a host needs for the handshake, with a key that nobody had before, and the fingerprint of that key.
pub fn host(word: Word) -> io::Result<(QuicServerConfig, Fingerprint)> {
    Ok(host_with(key(&random()?), word))
}

/// `key` is what the host shows. A test shows a wrong one.
pub fn host_with(key: Arc<CertifiedKey>, word: Word) -> (QuicServerConfig, Fingerprint) {
    let fingerprint = Fingerprint::of(public(&key), word);
    let provider = Arc::new(crypto());
    let guests = Guests {
        key: public(&word.key_of_guests()).to_vec(),
        algorithms: provider.signature_verification_algorithms,
    };
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&TLS13])
        .expect("ring has TLS 1.3")
        .with_client_cert_verifier(Arc::new(guests))
        .with_cert_resolver(Arc::new(AlwaysResolvesServerRawPublicKeys::new(key)));
    config.alpn_protocols = vec![PROTOCOL.to_vec()];
    // Everybody shows that they know the word, also who was here before.
    config.session_storage = Arc::new(NoServerSessionStorage {});
    config.send_tls13_tickets = 0;
    let config = QuicServerConfig::try_from(config);
    (config.expect("ring has what QUIC starts with"), fingerprint)
}

/// What a guest needs for the handshake with the host that has this fingerprint.
pub fn guest(word: Word, host: Fingerprint) -> QuicClientConfig {
    guest_with(word.key_of_guests(), word, host)
}

/// `key` is what the guest shows. A test shows a wrong one.
pub fn guest_with(key: Arc<CertifiedKey>, word: Word, host: Fingerprint) -> QuicClientConfig {
    let provider = Arc::new(crypto());
    let host = Host {
        word,
        fingerprint: host,
        algorithms: provider.signature_verification_algorithms,
    };
    let key = AlwaysResolvesClientRawPublicKeys::new(key);
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&TLS13])
        .expect("ring has TLS 1.3")
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(host))
        .with_client_cert_resolver(Arc::new(key));
    config.alpn_protocols = vec![PROTOCOL.to_vec()];
    config.resumption = Resumption::disabled();
    config.enable_sni = false;
    QuicClientConfig::try_from(config).expect("ring has what QUIC starts with")
}

/// A guest lets in the machine with the fingerprint of the code.
#[derive(Debug)]
struct Host {
    word: Word,
    fingerprint: Fingerprint,
    algorithms: WebPkiSupportedAlgorithms,
}

/// A host lets in whoever has the key that the word gives.
struct Guests {
    key: Vec<u8>,
    algorithms: WebPkiSupportedAlgorithms,
}

impl fmt::Debug for Guests {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Guests(..)")
    }
}

/// Looks whether the machine that showed this public key also has the private one.
fn has_the_key(
    signed: &[u8],
    public_key: &CertificateDer<'_>,
    signature: &DigitallySignedStruct,
    algorithms: &WebPkiSupportedAlgorithms,
) -> Result<HandshakeSignatureValid, Error> {
    let public_key = SubjectPublicKeyInfoDer::from(public_key.as_ref());
    verify_tls13_signature_with_raw_key(signed, &public_key, signature, algorithms)
}

fn somebody_else() -> Error {
    CertificateError::ApplicationVerificationFailure.into()
}

/// TLS 1.2 is not compiled in, and QUIC has no use for it.
fn too_old() -> Error {
    Error::General("only TLS 1.3 is spoken here".into())
}

impl ServerCertVerifier for Host {
    fn verify_server_cert(
        &self,
        public_key: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        if Fingerprint::of(public_key, self.word) == self.fingerprint {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(somebody_else())
        }
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(too_old())
    }

    fn verify_tls13_signature(
        &self,
        signed: &[u8],
        public_key: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        has_the_key(signed, public_key, signature, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}

impl ClientCertVerifier for Guests {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        public_key: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        if public_key.as_ref() == self.key {
            Ok(ClientCertVerified::assertion())
        } else {
            Err(somebody_else())
        }
    }

    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(too_old())
    }

    fn verify_tls13_signature(
        &self,
        signed: &[u8],
        public_key: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        has_the_key(signed, public_key, signature, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}
