//! A file server for this computer only, since a browser will not run the game from a folder.

use std::{
    fs::File,
    io::{BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

/// Asked of a server already on the port, to learn whether it is this game.
pub const HELLO: &str = "/blaze-valley-launcher";

pub fn serve(listener: TcpListener, root: PathBuf) {
    for stream in listener.incoming().flatten() {
        let root = root.clone();
        thread::spawn(move || {
            let _ = answer(stream, &root);
        });
    }
}

/// The file a request names, or nothing if it points outside the game's folder. A folder,
/// asked for with its closing slash, means the page inside it.
pub fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
    let path = decode(target.split(['?', '#']).next()?)?;
    let mut file = root.to_path_buf();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        if part.starts_with('.') || part.contains(['\\', ':', '\0']) {
            return None;
        }
        file.push(part);
    }
    if path.ends_with('/') {
        file.push("index.html");
    }
    Some(file)
}

fn decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(if byte == b'%' {
            let mut digit = || (rest.next()? as char).to_digit(16);
            (digit()? * 16 + digit()?) as u8
        } else {
            byte
        });
    }
    String::from_utf8(bytes).ok()
}

/// The first and last byte asked for. Music is fetched in ranges.
pub fn range(header: &str, size: u64) -> Option<(u64, u64)> {
    let (from, to) = header.trim().strip_prefix("bytes=")?.split_once('-')?;
    let last = size.checked_sub(1)?;
    let (from, to) = match (from.parse::<u64>(), to.parse::<u64>()) {
        (Ok(from), Ok(to)) => (from, to.min(last)),
        (Ok(from), Err(_)) if to.is_empty() => (from, last),
        (Err(_), Ok(tail)) if from.is_empty() && tail > 0 => (size.saturating_sub(tail), last),
        _ => return None,
    };
    (from <= to).then_some((from, to))
}

fn kind(file: &Path) -> &'static str {
    match file.extension().and_then(|end| end.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "ogg" => "audio/ogg",
        _ => "application/octet-stream",
    }
}

fn answer(stream: TcpStream, root: &Path) -> std::io::Result<()> {
    // Whole replies, sent at once: a header in pieces waits on the network between them.
    stream.set_nodelay(true)?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut stream = BufWriter::with_capacity(1 << 16, stream);
    loop {
        stream.flush()?;
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let mut words = line.split_whitespace();
        let (method, target) = (
            words.next().unwrap_or("").to_owned(),
            words.next().unwrap_or("").to_owned(),
        );
        let mut wanted = None;
        loop {
            let mut header = String::new();
            if reader.read_line(&mut header)? == 0 || header == "\r\n" {
                break;
            }
            if let Some((name, value)) = header.split_once(':')
                && name.eq_ignore_ascii_case("range")
            {
                wanted = Some(value.to_owned());
            }
        }
        if method != "GET" && method != "HEAD" {
            write!(
                stream,
                "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n"
            )?;
            continue;
        }
        if target == HELLO {
            let name = crate::NAME;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{name}",
                name.len()
            )?;
            continue;
        }
        let found = resolve(root, &target)
            .filter(|file| file.is_file())
            .and_then(|file| File::open(&file).ok().map(|open| (file, open)));
        let Some((file, mut open)) = found else {
            write!(
                stream,
                "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n"
            )?;
            continue;
        };
        let size = open.metadata()?.len();
        let part = wanted.and_then(|header| range(&header, size));
        let (from, length) = part.map_or((0, size), |(from, to)| (from, to - from + 1));
        let status = if part.is_some() {
            "206 Partial Content"
        } else {
            "200 OK"
        };
        write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {length}\r\nAccept-Ranges: bytes\r\nCache-Control: no-cache\r\n",
            kind(&file),
        )?;
        if let Some((from, to)) = part {
            write!(stream, "Content-Range: bytes {from}-{to}/{size}\r\n")?;
        }
        write!(stream, "\r\n")?;
        if method == "GET" {
            open.seek(SeekFrom::Start(from))?;
            std::io::copy(&mut open.take(length), &mut stream)?;
        }
    }
}

/// Whether the server on this port is this game's.
pub fn ours(port: u16) -> bool {
    let ask = || -> std::io::Result<bool> {
        let mut stream = TcpStream::connect(("127.0.0.1", port))?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.write_all(format!("GET {HELLO} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes())?;
        let (mut reply, mut part) = (Vec::new(), [0; 256]);
        // The reply may come in pieces, and the connection stays open after it.
        while reply.len() < 1024 {
            let length = stream.read(&mut part)?;
            if length == 0 {
                break;
            }
            reply.extend_from_slice(&part[..length]);
            if reply.ends_with(crate::NAME.as_bytes()) {
                return Ok(true);
            }
        }
        Ok(false)
    };
    ask().unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_start_knows_the_first_and_nothing_else() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || serve(listener, PathBuf::from("nowhere")));
        assert!(ours(port));

        let stranger = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = stranger.local_addr().unwrap().port();
        thread::spawn(move || {
            for stream in stranger.incoming().flatten() {
                let _ = (&stream).write_all(b"HTTP/1.1 404 Not Found\r\n\r\n");
            }
        });
        assert!(!ours(port));
    }

    #[test]
    fn requests_stay_inside_the_game_folder() {
        let root = Path::new("game");
        assert_eq!(
            resolve(root, "/?graphics=low"),
            Some(root.join("index.html"))
        );
        assert_eq!(
            resolve(root, "/assets/a%20b.glb"),
            Some(root.join("assets").join("a b.glb"))
        );
        // The Town editor is opened by its folder.
        assert_eq!(
            resolve(root, "/workspace/?embed"),
            Some(root.join("workspace").join("index.html"))
        );
        for escape in [
            "/../x",
            "/%2e%2e/x",
            "/a/..%5Cx",
            "/C:/x",
            "/%zz",
            "/.git/config",
        ] {
            assert_eq!(resolve(root, escape), None, "{escape}");
        }
    }

    #[test]
    fn ranges_cover_what_was_asked() {
        assert_eq!(range("bytes=0-", 10), Some((0, 9)));
        assert_eq!(range("bytes=2-99", 10), Some((2, 9)));
        assert_eq!(range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(range("bytes=10-", 10), None);
        assert_eq!(range("bytes=0-", 0), None);
    }
}
