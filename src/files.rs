//! Where `charge` reads programs and `sauve` writes them: the disk for the
//! command-line interpreter, or memory in a browser, which has no disk.

use std::collections::BTreeMap;
use std::io;

/// The files `charge` and `sauve` work on.
pub trait Files {
    /// The whole content of the file at `path`.
    fn read(&mut self, path: &str) -> io::Result<Vec<u8>>;

    /// Creates or replaces the file at `path`.
    fn write(&mut self, path: &str, contents: &[u8]) -> io::Result<()>;

    /// The path as error messages show it: absolute, as Java's
    /// `File.getAbsolutePath` gives it.
    fn absolute(&self, path: &str) -> String;
}

/// The files of the disk, relative to the working directory.
#[derive(Debug, Default)]
pub struct Disk;

impl Files for Disk {
    fn read(&mut self, path: &str) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn write(&mut self, path: &str, contents: &[u8]) -> io::Result<()> {
        std::fs::write(path, contents)
    }

    fn absolute(&self, path: &str) -> String {
        let cwd = std::env::current_dir().unwrap_or_default();
        absolute_path(&cwd.to_string_lossy(), path)
    }
}

/// Files kept in memory, under a working directory of `/`. A path is found
/// whatever way it is written: `examples/a.lir`, `./examples//a.lir` and
/// `/examples/a.lir` name the same file.
#[derive(Debug, Default)]
pub struct Memory {
    files: BTreeMap<String, Vec<u8>>,
}

impl Memory {
    pub fn new() -> Self {
        Memory::default()
    }

    /// Adds a file, or replaces it.
    pub fn insert(&mut self, path: &str, contents: impl Into<Vec<u8>>) {
        self.files.insert(resolve(path), contents.into());
    }

    /// The content of a file, if there is one at `path`.
    pub fn get(&self, path: &str) -> Option<&[u8]> {
        self.files.get(&resolve(path)).map(Vec::as_slice)
    }
}

impl Files for Memory {
    fn read(&mut self, path: &str) -> io::Result<Vec<u8>> {
        self.get(path)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }

    fn write(&mut self, path: &str, contents: &[u8]) -> io::Result<()> {
        let key = resolve(path);
        // A file cannot sit where a directory is, as on a disk.
        let directory = format!("{key}/");
        if self.files.keys().any(|name| name.starts_with(&directory)) {
            return Err(io::Error::from(io::ErrorKind::IsADirectory));
        }
        self.files.insert(key, contents.to_vec());
        Ok(())
    }

    fn absolute(&self, path: &str) -> String {
        absolute_path("", path)
    }
}

/// The path as Java's `File.getAbsolutePath` shows it: joined to the working
/// directory unless absolute, with repeated slashes collapsed, and not
/// otherwise resolved (`./` stays).
fn absolute_path(cwd: &str, path: &str) -> String {
    let mut normal = String::new();
    for c in path.chars() {
        if !(c == '/' && normal.ends_with('/')) {
            normal.push(c);
        }
    }
    if normal.starts_with('/') {
        return normal;
    }
    format!("{cwd}/{normal}")
}

/// The key of a file in memory: an absolute path with `.` and `..` resolved.
fn resolve(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    format!("/{}", parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolute_paths_are_shown_as_in_java() {
        assert_eq!(absolute_path("/home/a", "x.lir"), "/home/a/x.lir");
        assert_eq!(absolute_path("/home/a", "./d//x.lir"), "/home/a/./d/x.lir");
        assert_eq!(absolute_path("/home/a", "/tmp/x.lir"), "/tmp/x.lir");
        assert_eq!(Memory::new().absolute("d/x.lir"), "/d/x.lir");
    }

    #[test]
    fn memory_finds_a_file_whatever_its_path() {
        let mut files = Memory::new();
        files.insert("examples/a.lir", "10 stop\n");
        for path in [
            "examples/a.lir",
            "./examples//a.lir",
            "/examples/a.lir",
            "x/../examples/a.lir",
        ] {
            assert_eq!(files.read(path).unwrap(), b"10 stop\n", "{path}");
        }
        assert_eq!(
            files.read("a.lir").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert!(files.read("examples").is_err());
    }

    #[test]
    fn memory_does_not_write_over_a_directory() {
        let mut files = Memory::new();
        files.insert("examples/a.lir", "");
        assert!(files.write("examples", b"").is_err());
        files.write("b.lir", b"10 stop\n").unwrap();
        assert_eq!(files.get("/b.lir"), Some(&b"10 stop\n"[..]));
    }
}
