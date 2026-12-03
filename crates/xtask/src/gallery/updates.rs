use super::UpdateScenario;
use crate::error::{Result, XtaskError};
use base64::{Engine, prelude::BASE64_STANDARD};
use clap::ValueEnum as _;
use semver::Version;
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const CONTROL: &str = "/__gupi_gallery/scenario";
const LATEST: &str = "/repos/suxiaoshao/gupi/releases/latest";
const RELEASE: &str = "/suxiaoshao/gupi/releases";
const ARCHIVE: &str = "gupi-gallery-macos.zip";

pub(super) struct Server {
    address: SocketAddr,
    stopped: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Server {
    pub(super) fn start(scenario: UpdateScenario, repo: &Path) -> Result<Self> {
        let manifest: toml::Table =
            toml::from_str(&std::fs::read_to_string(repo.join("Cargo.toml"))?)?;
        let version = manifest
            .get("workspace")
            .and_then(|workspace| workspace.get("package"))
            .and_then(|package| package.get("version"))
            .and_then(toml::Value::as_str)
            .and_then(|version| Version::parse(version).ok())
            .ok_or_else(|| XtaskError::msg("Cannot read the Gupi version for the update mock"))?;

        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let address = listener.local_addr()?;
        let stopped = Arc::new(AtomicBool::new(false));
        let worker_stop = stopped.clone();
        let worker = thread::Builder::new()
            .name("gallery-updates".into())
            .spawn(move || {
                let mut fixture = Fixture::new(scenario, version, address);
                for connection in listener.incoming() {
                    if worker_stop.load(Ordering::Acquire) {
                        break;
                    }
                    let Ok(stream) = connection else { break };
                    if let Err(error) = fixture.serve(stream) {
                        tracing::debug!(%error, "update mock request ended");
                    }
                }
            })?;
        Ok(Self {
            address,
            stopped,
            worker: Some(worker),
        })
    }

    pub(super) fn endpoint(&self) -> String {
        format!("http://{}", self.address)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        // Wake accept() so the mock releases its port with this Gallery.
        let _ = TcpStream::connect(self.address);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

struct Fixture {
    scenario: UpdateScenario,
    current: Version,
    next: Version,
    download: String,
    appcast: String,
    archive: Vec<u8>,
}

impl Fixture {
    fn new(scenario: UpdateScenario, current: Version, address: SocketAddr) -> Self {
        let next = Version::new(current.major, current.minor, current.patch + 1);
        let download = format!("{RELEASE}/download/v{next}/");
        let signature = BASE64_STANDARD.encode([0; 64]);
        // A valid ZIP containing only README.txt. Its appcast deliberately uses a wrong signature.
        let archive = BASE64_STANDARD
            .decode("UEsDBBQAAAAAAAAAIQBH4mCONQAAADUAAAAKAAAAUkVBRE1FLnR4dEd1cGkgR2FsbGVyeSBmaXh0dXJlLiBUaGlzIGFyY2hpdmUgaXMgbm90IGFuIHVwZGF0ZS4KUEsBAhQDFAAAAAAAAAAhAEfiYI41AAAANQAAAAoAAAAAAAAAAAAAAIABAAAAAFJFQURNRS50eHRQSwUGAAAAAAEAAQA4AAAAXQAAAAAA")
            .expect("valid test ZIP");
        let appcast = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>Gupi Gallery</title>
    <item>
      <title>Gupi {next}</title>
      <sparkle:version>{next}</sparkle:version>
      <sparkle:shortVersionString>{next}</sparkle:shortVersionString>
      <enclosure url="http://{address}{download}{ARCHIVE}" length="{}" type="application/octet-stream" sparkle:edSignature="{signature}" />
    </item>
  </channel>
</rss>"#,
            archive.len(),
        );
        Self {
            scenario,
            current,
            next,
            download,
            appcast,
            archive,
        }
    }

    fn serve(&mut self, mut stream: TcpStream) -> io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let Some((method, target)) = request_line(&mut stream)? else {
            return Ok(());
        };
        let path = target.split('?').next().unwrap_or_default();
        if method == "POST" {
            if let Some(value) = path
                .strip_prefix(CONTROL)
                .and_then(|path| path.strip_prefix('/'))
            {
                if let Ok(scenario) = UpdateScenario::from_str(value, false) {
                    self.scenario = scenario;
                    return response(&mut stream, "200 OK", "text/plain", value.as_bytes());
                }
                return response(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain",
                    b"Unknown update scenario",
                );
            }
        } else if method == "GET" {
            return self.get(path, &mut stream);
        }
        not_found(&mut stream)
    }

    fn get(&self, path: &str, stream: &mut TcpStream) -> io::Result<()> {
        if path == CONTROL {
            let scenario = self
                .scenario
                .to_possible_value()
                .expect("named update scenario");
            return response(
                stream,
                "200 OK",
                "text/plain",
                scenario.get_name().as_bytes(),
            );
        }
        if path == LATEST {
            // Leave time to see the app's real in-flight state in the Gallery.
            thread::sleep(Duration::from_secs(1));
            return self.latest(stream);
        }
        if path.starts_with(&format!("{RELEASE}/tag/")) {
            return response(
                stream,
                "200 OK",
                "text/plain",
                b"Gupi Gallery release fixture",
            );
        }
        if let Some(asset) = path.strip_prefix(&self.download) {
            return match (self.scenario, asset) {
                (UpdateScenario::ConnectionDrop, _) => Ok(()),
                (UpdateScenario::DownloadFailed, ARCHIVE) => response(
                    stream,
                    "503 Service Unavailable",
                    "text/plain",
                    b"Update archive unavailable",
                ),
                (UpdateScenario::SignatureMismatch, ARCHIVE) => {
                    response(stream, "200 OK", "application/zip", &self.archive)
                }
                (UpdateScenario::DownloadFailed | UpdateScenario::SignatureMismatch, name)
                    if name.starts_with("appcast-") && name.ends_with(".xml") =>
                {
                    response(
                        stream,
                        "200 OK",
                        "application/rss+xml",
                        self.appcast.as_bytes(),
                    )
                }
                _ => not_found(stream),
            };
        }
        not_found(stream)
    }

    fn latest(&self, stream: &mut TcpStream) -> io::Result<()> {
        let version = match self.scenario {
            UpdateScenario::Unpublished => return not_found(stream),
            UpdateScenario::RateLimited => {
                return response(
                    stream,
                    "429 Too Many Requests",
                    "text/plain",
                    b"Rate limited",
                );
            }
            UpdateScenario::InvalidResponse => {
                return response(stream, "200 OK", "application/json", b"{not JSON}");
            }
            UpdateScenario::ConnectionDrop => return Ok(()),
            UpdateScenario::Current => &self.current,
            UpdateScenario::Available
            | UpdateScenario::DownloadFailed
            | UpdateScenario::SignatureMismatch => &self.next,
        };
        let payload = serde_json::json!({
            "tag_name": format!("v{version}"),
            "draft": false,
            "prerelease": false,
        });
        response(
            stream,
            "200 OK",
            "application/json",
            payload.to_string().as_bytes(),
        )
    }
}

fn request_line(stream: &mut TcpStream) -> io::Result<Option<(String, String)>> {
    let mut reader = BufReader::new(stream.take(8192));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_ascii_whitespace();
    let Some((method, target)) = parts.next().zip(parts.next()) else {
        return Ok(None);
    };
    let request = (method.to_owned(), target.to_owned());
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        if line == "\r\n" {
            return Ok(Some(request));
        }
    }
}

fn not_found(stream: &mut TcpStream) -> io::Result<()> {
    response(stream, "404 Not Found", "text/plain", b"Not found")
}

fn response(stream: &mut TcpStream, status: &str, mime: &str, body: &[u8]) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}
