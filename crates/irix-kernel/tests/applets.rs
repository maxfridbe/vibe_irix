use irix_kernel::{FileSystem, FsError, run};
use std::collections::BTreeMap;
#[derive(Default)]
struct Files(BTreeMap<String, Option<Vec<u8>>>);
impl FileSystem for Files {
    fn read(&self, p: &str) -> Result<Vec<u8>, FsError> {
        self.0
            .get(p)
            .ok_or(FsError::NotFound)?
            .clone()
            .ok_or(FsError::IsDirectory)
    }
    fn list(&self, p: &str) -> Result<Vec<(String, bool)>, FsError> {
        match self.0.get(p) {
            Some(None) => {}
            Some(_) => return Err(FsError::NotDirectory),
            None => return Err(FsError::NotFound),
        };
        let prefix = format!("{}/", p.trim_end_matches('/'));
        Ok(self
            .0
            .iter()
            .filter_map(|(k, v)| {
                let name = k.strip_prefix(&prefix)?;
                (!name.is_empty() && !name.contains('/')).then(|| (k.clone(), v.is_none()))
            })
            .collect())
    }
    fn write(&mut self, p: &str, b: &[u8]) -> Result<(), FsError> {
        if !p.starts_with("/tmp/") {
            return Err(FsError::ReadOnly);
        }
        self.0.insert(p.into(), Some(b.to_vec()));
        Ok(())
    }
    fn mkdir(&mut self, p: &str) -> Result<(), FsError> {
        if !p.starts_with("/tmp/") {
            return Err(FsError::ReadOnly);
        }
        self.0.insert(p.into(), None);
        Ok(())
    }
}
fn files() -> Files {
    Files(BTreeMap::from([
        ("/".into(), None),
        ("/tmp".into(), None),
        ("/etc".into(), None),
        ("/etc/motd".into(), Some(b"hello\nworld\n".to_vec())),
    ]))
}
#[test]
fn real_busybox_applets_use_virtual_files_and_standard_streams() {
    for (args, input, expected) in [
        (vec!["echo", "hello"], "", "hello"),
        (vec!["cat", "/etc/motd"], "", "world"),
        (vec!["wc", "-l"], "a\nb\n", "2"),
        (vec!["ls", "/etc"], "", "motd"),
    ] {
        let result = run(
            files(),
            &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            input.as_bytes(),
            "/etc",
        )
        .unwrap();
        assert_eq!(result.exit_code, 0, "{args:?}: {}", result.stderr);
        assert!(
            result.stdout.contains(expected),
            "{args:?}: {}",
            result.stdout
        );
    }
}
#[test]
fn file_writes_cannot_escape_the_supplied_filesystem() {
    let args = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let result = run(
        files(),
        &args(&["cp", "/etc/motd", "/tmp/copied"]),
        &[],
        "/",
    )
    .unwrap();
    assert_eq!(result.exit_code, 0, "{}", result.stderr);
    assert_eq!(result.files.read("/tmp/copied").unwrap(), b"hello\nworld\n");
    let result = run(
        files(),
        &args(&["cp", "/etc/motd", "/etc/blocked"]),
        &[],
        "/",
    )
    .unwrap();
    assert_ne!(result.exit_code, 0);
    assert!(result.files.read("/etc/blocked").is_err());
}
