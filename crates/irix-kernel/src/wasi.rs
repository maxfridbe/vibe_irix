//! WASI preview1 calls used by the pinned BusyBox build. Unsupported calls fail closed.
use super::*;
use wasmi::{Caller, Memory};
type Result<T> = std::result::Result<T, i32>;
fn memory<F>(c: &mut Caller<'_, Process<F>>) -> Result<Memory> {
    c.get_export("memory")
        .and_then(|e| e.into_memory())
        .ok_or(21)
}
fn read<F>(c: &mut Caller<'_, Process<F>>, p: u32, n: usize) -> Result<Vec<u8>> {
    if n > TRANSFER_LIMIT {
        return Err(27);
    }
    let m = memory(c)?;
    let data = m.data(&*c);
    let end = (p as usize).checked_add(n).ok_or(21)?;
    data.get(p as usize..end).map(|s| s.to_vec()).ok_or(21)
}
fn write<F>(c: &mut Caller<'_, Process<F>>, p: u32, data: &[u8]) -> Result<()> {
    memory(c)?.write(c, p as usize, data).map_err(|_| 21)
}
fn u32_at<F>(c: &mut Caller<'_, Process<F>>, p: u32) -> Result<u32> {
    let b = read(c, p, 4)?;
    Ok(u32::from_le_bytes(b.try_into().map_err(|_| 21)?))
}
fn put32<F>(c: &mut Caller<'_, Process<F>>, p: u32, v: u32) -> Result<()> {
    write(c, p, &v.to_le_bytes())
}
fn path<F>(c: &mut Caller<'_, Process<F>>, fd: u32, p: u32, n: u32) -> Result<String> {
    let text = String::from_utf8(read(c, p, n as usize)?).map_err(|_| 25)?;
    if text.contains('\0') {
        return Err(28);
    }
    let dir = c.data().descriptors.get(&fd).ok_or(8)?;
    if dir.bytes.is_some() {
        return Err(54);
    }
    Ok(resolve(&dir.path, &text))
}
fn stat<F: FileSystem>(c: &mut Caller<'_, Process<F>>, path: &str) -> Result<(u8, u64)> {
    match c.data().files.read(path) {
        Ok(data) => Ok((4, data.len() as u64)),
        Err(_) => c
            .data()
            .files
            .list(path)
            .map(|_| (3, 0))
            .map_err(FsError::errno),
    }
}
fn filestat<F>(c: &mut Caller<'_, Process<F>>, p: u32, kind: u8, size: u64) -> Result<()> {
    let mut b = [0; 64];
    b[16] = kind;
    b[24..32].copy_from_slice(&1_u64.to_le_bytes());
    b[32..40].copy_from_slice(&size.to_le_bytes());
    write(c, p, &b)
}
fn strings<F>(
    c: &mut Caller<'_, Process<F>>,
    values: Vec<String>,
    ptr: u32,
    buffer: u32,
) -> Result<()> {
    let mut offset = buffer;
    for (i, s) in values.iter().enumerate() {
        put32(c, ptr.checked_add(i as u32 * 4).ok_or(21)?, offset)?;
        let mut b = s.as_bytes().to_vec();
        b.push(0);
        write(c, offset, &b)?;
        offset = offset.checked_add(b.len() as u32).ok_or(21)?;
    }
    Ok(())
}
pub(super) fn call<F: FileSystem>(
    name: &str,
    c: &mut Caller<'_, Process<F>>,
    args: &[Val],
) -> std::result::Result<i32, wasmi::Error> {
    if name == "proc_exit" {
        return Err(wasmi::Error::i32_exit(
            args.first().and_then(Val::i32).unwrap_or(1),
        ));
    }
    Ok(dispatch(name, c, args).err().unwrap_or(0))
}
fn dispatch<F: FileSystem>(name: &str, c: &mut Caller<'_, Process<F>>, args: &[Val]) -> Result<()> {
    let a = |i: usize| args.get(i).and_then(Val::i32).unwrap_or(0) as u32;
    match name {
        "args_sizes_get" | "environ_sizes_get" => {
            let v = if name.starts_with("args") {
                &c.data().args
            } else {
                &c.data().env
            };
            let count = v.len() as u32;
            let size = v.iter().map(|s| s.len() + 1).sum::<usize>() as u32;
            put32(c, a(0), count)?;
            put32(c, a(1), size)
        }
        "args_get" | "environ_get" => strings(
            c,
            if name == "args_get" {
                c.data().args.clone()
            } else {
                c.data().env.clone()
            },
            a(0),
            a(1),
        ),
        "clock_time_get" => {
            let time = web_time::SystemTime::now()
                .duration_since(web_time::UNIX_EPOCH)
                .map_err(|_| 29)?
                .as_nanos() as u64;
            write(c, a(2), &time.to_le_bytes())
        }
        "fd_prestat_get" => {
            let len = match a(0) {
                3 | 4 => 1,
                _ => return Err(8),
            };
            let mut b = [0; 8];
            b[4..8].copy_from_slice(&(len as u32).to_le_bytes());
            write(c, a(1), &b)
        }
        "fd_prestat_dir_name" => {
            if a(2) < 1 {
                return Err(37);
            }
            write(
                c,
                a(1),
                match a(0) {
                    3 => b".",
                    4 => b"/",
                    _ => return Err(8),
                },
            )
        }
        "fd_close" => {
            if a(0) < 3 {
                return Ok(());
            }
            c.data_mut().descriptors.remove(&a(0)).map(|_| ()).ok_or(8)
        }
        "fd_fdstat_get" => {
            let mut b = [0; 24];
            b[0] = if a(0) < 3 {
                2
            } else {
                let d = c.data().descriptors.get(&a(0)).ok_or(8)?;
                if d.bytes.is_none() { 3 } else { 4 }
            };
            b[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
            b[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
            write(c, a(1), &b)
        }
        "fd_fdstat_set_flags" => {
            let d = c.data_mut().descriptors.get_mut(&a(0)).ok_or(8)?;
            if a(1) & !1 != 0 {
                return Err(52);
            }
            d.append = a(1) & 1 != 0;
            Ok(())
        }
        "fd_filestat_get" => {
            if a(0) < 3 {
                return filestat(c, a(1), 2, 0);
            }
            let d = c.data().descriptors.get(&a(0)).ok_or(8)?;
            let size = d.bytes.as_ref().map_or(0, Vec::len) as u64;
            let kind = if d.bytes.is_none() { 3 } else { 4 };
            filestat(c, a(1), kind, size)
        }
        "path_filestat_get" => {
            let p = path(c, a(0), a(2), a(3))?;
            let (k, s) = stat(c, &p)?;
            filestat(c, a(4), k, s)
        }
        "path_create_directory" => {
            let p = path(c, a(0), a(1), a(2))?;
            c.data_mut().files.mkdir(&p).map_err(FsError::errno)
        }
        "path_open" => {
            let p = path(c, a(0), a(2), a(3))?;
            let flags = a(4);
            let rights = args.get(5).and_then(Val::i64).unwrap_or(0) as u64;
            let writable = rights & 64 != 0;
            if c.data().descriptors.len() >= 128 {
                return Err(33);
            }
            let existing = stat(c, &p);
            if flags & 5 == 5 && existing.is_ok() {
                return Err(20);
            }
            let bytes = if flags & 2 != 0 {
                c.data().files.list(&p).map_err(FsError::errno)?;
                None
            } else if existing.as_ref().is_ok_and(|(kind, _)| *kind == 3) {
                None
            } else {
                let bytes = match c.data().files.read(&p) {
                    Ok(b) => b,
                    Err(FsError::NotFound) if flags & 1 != 0 => vec![],
                    Err(e) => return Err(e.errno()),
                };
                if flags & 8 != 0 && !writable {
                    return Err(2);
                }
                if bytes.len() > TRANSFER_LIMIT {
                    return Err(27);
                }
                let bytes = if flags & 8 != 0 { vec![] } else { bytes };
                if writable {
                    c.data_mut()
                        .files
                        .write(&p, &bytes)
                        .map_err(FsError::errno)?;
                }
                Some(bytes)
            };
            let fd = c.data().next_fd;
            put32(c, a(8), fd)?;
            c.data_mut().next_fd += 1;
            c.data_mut().descriptors.insert(
                fd,
                Descriptor {
                    path: p,
                    cursor: 0,
                    bytes,
                    writable,
                    append: a(7) & 1 != 0,
                },
            );
            Ok(())
        }
        "fd_read" => {
            if a(2) > 1024 {
                return Err(28);
            }
            let mut total = 0;
            for i in 0..a(2) {
                let ptr = a(1).checked_add(i * 8).ok_or(21)?;
                let target = u32_at(c, ptr)?;
                let len = u32_at(c, ptr.checked_add(4).ok_or(21)?)? as usize;
                let (data, at) = if a(0) == 0 {
                    (&c.data().stdin, c.data().input_at)
                } else {
                    let d = c.data().descriptors.get(&a(0)).ok_or(8)?;
                    (d.bytes.as_ref().ok_or(31)?, d.cursor)
                };
                let end = at.saturating_add(len).min(data.len());
                let bytes = data.get(at..end).unwrap_or_default().to_vec();
                write(c, target, &bytes)?;
                if a(0) == 0 {
                    c.data_mut().input_at += bytes.len();
                } else {
                    c.data_mut().descriptors.get_mut(&a(0)).ok_or(8)?.cursor += bytes.len();
                }
                total += bytes.len();
            }
            put32(c, a(3), total as u32)
        }
        "fd_write" => {
            if a(2) > 1024 {
                return Err(28);
            }
            let mut bytes = vec![];
            for i in 0..a(2) {
                let ptr = a(1).checked_add(i * 8).ok_or(21)?;
                let p = u32_at(c, ptr)?;
                let n = u32_at(c, ptr.checked_add(4).ok_or(21)?)?;
                if bytes.len() + n as usize > TRANSFER_LIMIT {
                    return Err(27);
                }
                bytes.extend(read(c, p, n as usize)?);
            }
            match a(0) {
                1 | 2 => {
                    let out = if a(0) == 1 {
                        &mut c.data_mut().stdout
                    } else {
                        &mut c.data_mut().stderr
                    };
                    if out.len() + bytes.len() > TRANSFER_LIMIT {
                        return Err(27);
                    }
                    out.extend_from_slice(&bytes);
                }
                fd => {
                    let d = c.data().descriptors.get(&fd).ok_or(8)?;
                    if !d.writable {
                        return Err(2);
                    }
                    let mut content = d.bytes.clone().ok_or(31)?;
                    let at = if d.append { content.len() } else { d.cursor };
                    let end = at.checked_add(bytes.len()).ok_or(27)?;
                    if end > TRANSFER_LIMIT {
                        return Err(27);
                    }
                    content.resize(content.len().max(end), 0);
                    content[at..end].copy_from_slice(&bytes);
                    let p = d.path.clone();
                    c.data_mut()
                        .files
                        .write(&p, &content)
                        .map_err(FsError::errno)?;
                    let d = c.data_mut().descriptors.get_mut(&fd).ok_or(8)?;
                    d.cursor = end;
                    d.bytes = Some(content);
                }
            }
            put32(c, a(3), bytes.len() as u32)
        }
        "fd_seek" => {
            let offset = args.get(1).and_then(Val::i64).unwrap_or(0);
            let d = c.data_mut().descriptors.get_mut(&a(0)).ok_or(8)?;
            let len = d.bytes.as_ref().ok_or(70)?.len();
            let base = match a(2) {
                0 => 0,
                1 => d.cursor,
                2 => len,
                _ => return Err(28),
            };
            let at = (base as i64)
                .checked_add(offset)
                .filter(|n| *n >= 0 && *n <= TRANSFER_LIMIT as i64)
                .ok_or(28)?;
            d.cursor = at as usize;
            write(c, a(3), &(at as u64).to_le_bytes())
        }
        "fd_tell" => {
            let n = c.data().descriptors.get(&a(0)).ok_or(8)?.cursor;
            write(c, a(1), &(n as u64).to_le_bytes())
        }
        "fd_readdir" => {
            let d = c.data().descriptors.get(&a(0)).ok_or(8)?;
            if d.bytes.is_some() {
                return Err(54);
            }
            let list = c.data().files.list(&d.path).map_err(FsError::errno)?;
            let cookie = args.get(3).and_then(Val::i64).unwrap_or(0) as usize;
            let mut data = vec![];
            for (i, (name, dir)) in list.iter().enumerate().skip(cookie) {
                let name = name.rsplit('/').next().unwrap_or(name).as_bytes();
                let mut h = [0; 24];
                h[..8].copy_from_slice(&((i + 1) as u64).to_le_bytes());
                h[16..20].copy_from_slice(&(name.len() as u32).to_le_bytes());
                h[20] = if *dir { 3 } else { 4 };
                data.extend(h);
                data.extend(name);
                if data.len() >= a(2) as usize {
                    break;
                }
            }
            data.truncate((a(2) as usize).min(TRANSFER_LIMIT));
            write(c, a(1), &data)?;
            put32(c, a(4), data.len() as u32)
        }
        _ => Err(52),
    }
}
