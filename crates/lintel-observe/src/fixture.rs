use anyhow::Result;
use flate2::{Compression, write::GzEncoder};
use std::io::Write;
use uuid::Uuid;
pub const SYMBOL: &str = "MODULE windows x86 1B36AA85877C406FBC8EB15E4BA9553D1 orbit.pdb\nFILE 1 compositor.rs\nFUNC 1000 80 0 orbit::compositor::present\n1000 80 84 1\nFUNC 1200 80 0 orbit::event_loop\n1200 80 41 1\n";
fn words(n: &[u32]) -> Vec<u8> {
  n.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn push(b: &mut Vec<u8>, data: &[u8]) -> [u32; 2] {
  while b.len() % 4 != 0 {
    b.push(0);
  }
  let offset = b.len();
  b.extend_from_slice(data);
  [data.len() as u32, offset as u32]
}
// 转储来自自有的虚构地址、模块和帧链，不读取任何进程内存。
pub fn fixture(ts: u32, base: u32, snapshot: bool) -> Vec<u8> {
  fixture_at(
    ts,
    base,
    snapshot,
    0x1010,
    uuid::uuid!("1b36aa85-877c-406f-bc8e-b15e4ba9553d"),
    1,
  )
}
pub fn fixture_at(ts: u32, base: u32, snapshot: bool, offset: u32, guid: Uuid, age: u32) -> Vec<u8> {
  let n = if snapshot { 3 } else { 4 };
  let mut b = vec![0; 32 + 12 * n];
  let name = "orbit.exe"
    .encode_utf16()
    .flat_map(u16::to_le_bytes)
    .collect::<Vec<_>>();
  let nm = push(&mut b, &[words(&[name.len() as u32]), name, vec![0; 2]].concat());
  let cv = push(
    &mut b,
    &[
      b"RSDS".to_vec(),
      guid.to_bytes_le().to_vec(),
      words(&[age]),
      b"orbit.pdb\0".to_vec(),
    ]
    .concat(),
  );
  let addr = base + offset;
  let mut ctx = vec![0; 716];
  for (i, v) in [(0, 0x10007), (180, 0x9010), (184, addr), (196, 0x9000)] {
    ctx[i..i + 4].copy_from_slice(&v.to_le_bytes());
  }
  let ctx = push(&mut b, &ctx);
  let mut mem = vec![0; 96];
  mem[16..24].copy_from_slice(&words(&[0x9020, base + 0x1210]));
  let mem = push(&mut b, &mem);
  let mut sys = vec![0; 56];
  sys[2..4].copy_from_slice(&6u16.to_le_bytes());
  sys[6] = 4;
  sys[7] = 1;
  sys[8..24].copy_from_slice(&words(&[10, 0, 19045, 2]));
  let sys = push(&mut b, &sys);
  let module = push(
    &mut b,
    &[
      words(&[1, base, 0, 0x4000.max(offset + 0x1000), 0, 0, nm[1]]),
      vec![0; 52],
      words(&cv),
      vec![0; 24],
    ]
    .concat(),
  );
  let thread = push(
    &mut b,
    &[words(&[1, 7, 0, 0, 0, 0, 0, 0x9000, 0]), words(&mem), words(&ctx)].concat(),
  );
  let mut st = vec![(7, sys), (4, module), (3, thread)];
  if !snapshot {
    let exc = push(
      &mut b,
      &[
        words(&[7, 0, 0xC0000005, 0, 0, 0, addr, 0, 2, 0]),
        vec![0; 120],
        words(&ctx),
      ]
      .concat(),
    );
    st.push((6, exc));
  }
  b[..4].copy_from_slice(b"MDMP");
  b[4..24].copy_from_slice(&words(&[0xa793, n as u32, 32, 0, ts]));
  for (i, (k, d)) in st.iter().enumerate() {
    b[32 + 12 * i..44 + 12 * i].copy_from_slice(&words(&[*k, d[0], d[1]]));
  }
  b
}
pub fn crash_wire(fields: &[(&str, &str)], dump: &[u8], gzip: bool) -> Result<(String, Vec<u8>)> {
  let boundary = Uuid::new_v4().simple().to_string();
  let mut b = Vec::new();
  for (k, v) in fields {
    write!(
      b,
      "--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n"
    )?;
  }
  write!(
    b,
    "--{boundary}\r\nContent-Disposition: form-data; name=\"upload_file_minidump\"; filename=\"report.dmp\"\r\nContent-Type: application/octet-stream\r\n\r\n"
  )?;
  b.extend_from_slice(dump);
  write!(b, "\r\n--{boundary}--\r\n")?;
  if gzip {
    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
    gz.write_all(&b)?;
    b = gz.finish()?;
  }
  Ok((format!("multipart/form-data; boundary={boundary}"), b))
}
