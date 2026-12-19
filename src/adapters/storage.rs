//! What is kept on this computer between two runs: its certificate and the
//! devices it is paired with.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

use phonepaste::Memory;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

pub(crate) struct Identity {
    pub(crate) certificate: CertificateDer<'static>,
    pub(crate) key: PrivateKeyDer<'static>,
}

pub(crate) struct File<Changed> {
    path: PathBuf,
    changed: Changed,
}

impl<Changed: Fn() + Send + Sync> Memory for File<Changed> {
    fn read(&self) -> String {
        fs::read_to_string(&self.path).unwrap_or_default()
    }

    fn write(&self, text: &str) -> bool {
        (self.changed)();
        replace(&self.path, text.as_bytes()).is_ok()
    }
}

pub(crate) fn devices<Changed>(changed: Changed) -> io::Result<File<Changed>> {
    let path = folder()?.join("devices");
    Ok(File { path, changed })
}

/// `Updates` says itself when it changes.
pub(crate) fn updates() -> io::Result<File<fn()>> {
    let path = folder()?.join("updates");
    Ok(File {
        path,
        changed: || {},
    })
}

/// This computer's certificate, made the first time. One that cannot be read
/// is an error rather than a new one: every phone would have to pair again.
pub(crate) fn identity() -> io::Result<Identity> {
    let folder = folder()?;
    let (key_file, certificate_file) = (folder.join("key"), folder.join("certificate"));
    if !certificate_file.exists() {
        let key = rcgen::KeyPair::generate().map_err(io::Error::other)?;
        let certificate = rcgen::CertificateParams::new(vec!["phonepaste".to_owned()])
            .and_then(|params| params.self_signed(&key))
            .map_err(io::Error::other)?;
        replace(&key_file, &key.serialize_der())?;
        // Last, because it is what says that both are there.
        replace(&certificate_file, certificate.der())?;
    }
    Ok(Identity {
        certificate: CertificateDer::from(fs::read(certificate_file)?),
        key: PrivatePkcs8KeyDer::from(fs::read(key_file)?).into(),
    })
}

fn folder() -> io::Result<PathBuf> {
    let home = env::home_dir().ok_or(io::ErrorKind::NotFound)?;
    let folder = home.join(if cfg!(target_os = "macos") {
        "Library/Application Support/PhonePaste"
    } else if cfg!(windows) {
        "AppData/Local/PhonePaste"
    } else {
        ".local/share/phonepaste"
    });
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// Through a second file, so that a crash never leaves half of one.
fn replace(file: &Path, content: &[u8]) -> io::Result<()> {
    let draft = file.with_extension("new");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut open = options.open(&draft)?;
    open.write_all(content)?;
    open.sync_all()?;
    fs::rename(draft, file)
}
