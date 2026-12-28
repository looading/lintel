use anyhow::{Context, Result, bail, ensure};
use async_trait::async_trait;
use minidump::{Minidump, Module};
use minidump_unwind::{FileError, FileKind, LocateSymbolsResult, SymbolError, SymbolFile, SymbolSupplier, Symbolizer};
use serde_json::{Value, json};
use std::{
  collections::HashMap,
  env, fs,
  io::{self, BufWriter, Write},
  path::{Path, PathBuf},
};
use symbolic::{
  cfi::AsciiCfiWriter,
  debuginfo::Archive,
  demangle::{Demangle, DemangleOptions},
};

fn short(s: &str) -> String {
  s.chars().filter(|c| !c.is_control()).take(384).collect()
}
fn leaf(s: &str) -> String {
  short(s.rsplit(['/', '\\']).next().unwrap_or(s))
}

// 路径仅来自服务端已登记的清单。dump 中的模块名不参与文件查找。
struct Store(HashMap<String, PathBuf>);
#[async_trait]
impl SymbolSupplier for Store {
  async fn locate_symbols(&self, m: &(dyn Module + Sync)) -> Result<LocateSymbolsResult, SymbolError> {
    let id = m
      .debug_identifier()
      .ok_or(SymbolError::NotFound)?
      .breakpad()
      .to_string();
    let path = self.0.get(&id).ok_or(SymbolError::NotFound)?;
    Ok(LocateSymbolsResult {
      symbols: SymbolFile::from_file(path)?,
      extra_debug_info: None,
    })
  }
  async fn locate_file(&self, _: &(dyn Module + Sync), _: FileKind) -> Result<PathBuf, FileError> {
    Err(FileError::NotFound)
  }
}

fn index(path: &Path, out: &Path) -> Result<Value> {
  let bytes = fs::read(path)?;
  let archive = Archive::parse(&bytes)?;
  ensure!((1..=16).contains(&archive.object_count()), "不支持的架构切片数量");
  let mut rows = Vec::new();
  for object in archive.objects() {
    let obj = object?;
    let format = obj.file_format().to_string();
    ensure!(
      matches!(format.as_str(), "macho" | "elf" | "pdb" | "breakpad"),
      "不支持的符号格式: {format}"
    );
    ensure!(!obj.debug_id().is_nil(), "缺少 Debug ID");
    let id = obj.debug_id().breakpad().to_string();
    let dest = out.join(format!("{id}.sym"));
    if format == "breakpad" {
      SymbolFile::from_file(path)?;
      fs::copy(path, &dest)?;
    } else {
      ensure!(obj.has_debug_info() || obj.has_symbols(), "文件没有调试信息或符号表");
      let mut w = BufWriter::new(fs::File::create(&dest)?);
      let os = match format.as_str() {
        "macho" => "mac",
        "elf" => "Linux",
        _ => "windows",
      };
      writeln!(w, "MODULE {os} {} {id} object", obj.arch())?;
      let session = obj.debug_session()?;
      let mut files = HashMap::new();
      for func in session.functions() {
        let func = func?;
        if func.size == 0 {
          continue;
        }
        for line in &func.lines {
          let name = leaf(&line.file.path_str());
          if !files.contains_key(&name) {
            let n = files.len();
            writeln!(w, "FILE {n} {name}")?;
            files.insert(name, n);
          }
        }
        let name = func.name.try_demangle(DemangleOptions::name_only());
        writeln!(w, "FUNC {:x} {:x} 0 {}", func.address, func.size, short(&name))?;
        for (i, line) in func.lines.iter().enumerate() {
          let next = func.lines.get(i + 1).map(|x| x.address).unwrap_or(func.end_address());
          let size = line.size.unwrap_or_else(|| next.saturating_sub(line.address));
          if size > 0 {
            writeln!(
              w,
              "{:x} {:x} {} {}",
              line.address,
              size,
              line.line,
              files[&leaf(&line.file.path_str())]
            )?;
          }
        }
      }
      for sym in obj.symbols() {
        if let Some(name) = sym.name() {
          writeln!(w, "PUBLIC {:x} 0 {}", sym.address, short(name))?;
        }
      }
      AsciiCfiWriter::new(&mut w).process(&obj)?;
      w.flush()?;
    }
    rows.push(json!({"debug_id":id,"format":format,"arch":obj.arch().to_string()}));
  }
  Ok(json!(rows))
}

async fn walk(path: &Path) -> Result<Value> {
  let store = Store(serde_json::from_reader(io::stdin().lock())?);
  let dump = Minidump::read_path(path)?;
  let state = minidump_processor::process_minidump(&dump, &Symbolizer::new(store)).await?;
  let crashed = state.requesting_thread;
  let mut indexes = (0..state.threads.len()).collect::<Vec<_>>();
  indexes.sort_by_key(|&i| Some(i) != crashed);
  let threads: Vec<_> = indexes.into_iter().take(32).map(|i| {
        let t = &state.threads[i];
        let frames: Vec<_> = t.frames.iter().take(100).map(|f| {
            let m = f.module.as_ref();
            json!({"module":m.map(|m|leaf(&m.code_file())), "debug_id":m.and_then(|m|m.debug_identifier()).map(|x|x.breakpad().to_string()),
                "offset":m.and_then(|m|f.instruction.checked_sub(m.base_address())).map(|x|format!("0x{x:x}")),
                "function":f.function_name.as_deref().map(short), "file":f.source_file_name.as_deref().map(leaf), "line":f.source_line,
                "trust":format!("{:?}",f.trust)})
        }).collect();
        json!({"index":i,"id":t.thread_id,"frames":frames,"total_frames":t.frames.len()})
    }).collect();
  let modules: Vec<_> = state
    .modules
    .iter()
    .take(2048)
    .map(|m| json!({"module":leaf(&m.code_file()),"debug_id":m.debug_identifier().map(|x|x.breakpad().to_string())}))
    .collect();
  Ok(
    json!({"reason":state.exception_info.as_ref().map(|e|short(&e.reason.to_string())),
       "crash_thread":crashed,"threads":threads,"thread_count":state.threads.len(),"modules":modules,
       "os":state.system_info.os.to_string(),"arch":state.system_info.cpu.to_string()}),
  )
}
#[tokio::main(flavor = "current_thread")]
pub async fn run() -> Result<()> {
  #[cfg(unix)]
  {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    let limits = [
      (Resource::Cpu, 90),
      (Resource::Fsize, 512 * 1024 * 1024),
      (Resource::Core, 0),
    ];
    for (r, n) in limits.into_iter().chain({
      #[cfg(target_os = "linux")]
      {
        Some((Resource::As, 2 * 1024 * 1024 * 1024_u64))
      }
      #[cfg(not(target_os = "linux"))]
      {
        None
      }
    }) {
      let n = getrlimit(r).maximum.map_or(n, |m| m.min(n));
      setrlimit(
        r,
        Rlimit {
          current: Some(n),
          maximum: Some(n),
        },
      )?;
    }
  }
  let args: Vec<_> = env::args_os().collect();
  let mode = args.get(1).and_then(|s| s.to_str()).context("需要 index 或 walk")?;
  let path = Path::new(args.get(2).context("需要输入文件")?);
  let result = match mode {
    "index" => index(path, Path::new(args.get(3).context("需要输出目录")?))?,
    "walk" => walk(path).await?,
    _ => bail!("未知操作"),
  };
  serde_json::to_writer(io::stdout().lock(), &result)?;
  Ok(())
}
