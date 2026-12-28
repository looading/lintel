#[cfg(target_os = "macos")]
#[inline(never)]
fn capture_own_snapshot(file: &mut std::fs::File) {
    minidump_writer::minidump_writer::MinidumpWriter::new(None, Some(0))
        .dump(file)
        .expect("写入演示进程自己的快照");
}

#[cfg(target_os = "macos")]
fn main() {
    use std::os::unix::fs::OpenOptionsExt;
    let path = std::env::args_os().nth(1).expect("需要新文件路径");
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .expect("创建快照文件");
    capture_own_snapshot(&mut file);
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("此验收样本需要 macOS。");
    std::process::exit(2);
}
