use std::fs;
use std::io::Read;
use std::net::TcpStream;
use std::time::Duration;
fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "targets.txt".into());
    let mut out = String::new();
    for host in fs::read_to_string(&path).unwrap_or_default().lines() {
        let mut buf = [0u8; 64];
        let ok = TcpStream::connect(host).and_then(|mut s| { s.set_read_timeout(Some(Duration::from_secs(1)))?; s.read(&mut buf) }).is_ok();
        out.push_str(&format!("{host}={ok}\n"));
    }
    fs::write("banners.tmp", &out).and_then(|_| fs::rename("banners.tmp", "banners.kv")).unwrap();
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
