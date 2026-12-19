//! The commitment and the code that both screens show, as `protocol/pairing.md`
//! agrees them.

use sha2::{Digest, Sha256};

use crate::Fingerprint;

pub(crate) fn commitment(
    computer: &Fingerprint,
    phone: &Fingerprint,
    secret: &[u8; 32],
) -> [u8; 32] {
    Sha256::new()
        .chain_update(b"phonepaste commitment 1")
        .chain_update(computer.bytes())
        .chain_update(phone.bytes())
        .chain_update(secret)
        .finalize()
        .into()
}

pub(crate) fn code(
    computer: &Fingerprint,
    phone: &Fingerprint,
    ours: &[u8; 32],
    theirs: &[u8; 32],
) -> String {
    let hash = Sha256::new()
        .chain_update(b"phonepaste code 1")
        .chain_update(computer.bytes())
        .chain_update(phone.bytes())
        .chain_update(ours)
        .chain_update(theirs)
        .finalize();
    let number = hash
        .iter()
        .take(8)
        .fold(0_u64, |n, byte| (n << 8) | u64::from(*byte));
    format!("{:06}", number % 1_000_000)
}
