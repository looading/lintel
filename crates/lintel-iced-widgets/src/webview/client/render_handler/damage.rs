//! Select bounded uploads from CEF's complete, borrowed BGRA backing store.
use cef::Rect;
use std::ops::Range;

const MAX_WRITES: usize = 8;

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub(super) struct Region {
  pub x: u32,
  pub y: u32,
  pub width: u32,
  pub height: u32,
}

impl Region {
  fn area(self) -> u64 {
    u64::from(self.width) * u64::from(self.height)
  }

  // Called only after the full frame byte length and all coordinates were checked.
  pub fn bytes(self, stride: usize) -> Range<usize> {
    let start = self.y as usize * stride + self.x as usize * 4;
    start..start + (self.height as usize - 1) * stride + self.width as usize * 4
  }
}

pub(super) struct Upload {
  regions: [Region; MAX_WRITES],
  len: usize,
  pub full: bool,
}

impl Upload {
  pub fn regions(&self) -> &[Region] {
    &self.regions[..self.len]
  }

  pub fn plan(width: u32, height: u32, rects: Option<&[Rect]>, has_base: bool) -> Self {
    let whole = Region {
      x: 0,
      y: 0,
      width,
      height,
    };
    let full = || Self {
      regions: [whole; MAX_WRITES],
      len: 1,
      full: true,
    };
    let Some(rects) = rects.filter(|r| has_base && !r.is_empty() && r.len() <= MAX_WRITES) else {
      return full();
    };
    let mut plan = Self {
      regions: [whole; MAX_WRITES],
      len: 0,
      full: false,
    };
    let mut area = 0u64;
    for r in rects {
      if r.x < 0
        || r.y < 0
        || r.width <= 0
        || r.height <= 0
        || i64::from(r.x) + i64::from(r.width) > i64::from(width)
        || i64::from(r.y) + i64::from(r.height) > i64::from(height)
      {
        return full();
      }
      let region = Region {
        x: r.x as _,
        y: r.y as _,
        width: r.width as _,
        height: r.height as _,
      };
      // Pessimistically count overlaps. A full upload is always correct.
      area = area.saturating_add(region.area());
      if area > whole.area() / 2 {
        return full();
      }
      plan.regions[plan.len] = region;
      plan.len += 1;
    }
    plan
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn r(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect { x, y, width, height }
  }

  #[test]
  fn sparse_noncontiguous_writes_reconstruct_reference_including_last_pixel() {
    let (w, h) = (13, 9);
    let damage = [r(2, 3, 3, 2), r(12, 8, 1, 1)];
    let before = vec![17u8; w * h * 4];
    let mut current = before.clone();
    for p in [(2, 3), (4, 4), (12, 8)] {
      let i = 4 * (p.1 * w + p.0);
      current[i..i + 4].copy_from_slice(&[72, 23, 128, 255]);
    }
    let upload = Upload::plan(w as _, h as _, Some(&damage), true);
    assert!(!upload.full);
    let mut reconstructed = before;
    for region in upload.regions() {
      let slice = &current[region.bytes(w * 4)];
      for row in 0..region.height as usize {
        let offset = (row + region.y as usize) * w * 4 + region.x as usize * 4;
        let n = region.width as usize * 4;
        reconstructed[offset..offset + n].copy_from_slice(&slice[row * w * 4..row * w * 4 + n]);
      }
    }
    assert_eq!(reconstructed, current);
  }

  #[test]
  fn missing_history_invalid_or_expensive_damage_uses_complete_frame() {
    assert!(Upload::plan(100, 100, Some(&[r(1, 1, 1, 1)]), false).full);
    for rects in [
      vec![],
      vec![r(-1, 0, 2, 2)],
      vec![r(1, 1, i32::MAX, 1)],
      vec![r(0, 0, 80, 80)],
      vec![r(0, 0, 1, 1); 9],
    ] {
      let u = Upload::plan(100, 100, Some(&rects), true);
      assert!(u.full);
      assert_eq!(u.regions()[0].bytes(400), 0..40000);
    }
    assert!(Upload::plan(100, 100, None, true).full);
  }
}
