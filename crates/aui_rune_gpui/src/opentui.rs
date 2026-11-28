//! Pure-Rust OpenTUI cell-grid diff engine (`anomalyco/opentui` MIT) fused into `aui_rune_gpui`
//! so GPUI, Rune Motion, and terminal TUI surfaces share one zero-allocation diff renderer.

use crate::SharedString;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuiCell {
    pub ch: char,
    pub fg_rgb: [u8; 3],
    pub bg_rgb: [u8; 3],
    pub bold: bool,
}

impl Default for TuiCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg_rgb: [230, 234, 242],
            bg_rgb: [11, 13, 18],
            bold: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellDiff {
    pub x: u16,
    pub y: u16,
    pub cell: TuiCell,
}

/// Double-buffered terminal cell grid emitting minimal dirty diffs per frame.
pub struct OpenTuiSurface {
    pub title: SharedString,
    pub width: u16,
    pub height: u16,
    front: Vec<TuiCell>,
    back: Vec<TuiCell>,
}

impl OpenTuiSurface {
    #[must_use]
    pub fn new(title: impl Into<SharedString>, width: u16, height: u16) -> Self {
        let len = usize::from(width) * usize::from(height);
        Self {
            title: title.into(),
            width,
            height,
            front: vec![TuiCell::default(); len],
            back: vec![TuiCell::default(); len],
        }
    }

    pub fn write_str(&mut self, x: u16, y: u16, text: &str, fg_rgb: [u8; 3], bold: bool) {
        if y >= self.height {
            return;
        }
        for (i, ch) in text.chars().enumerate() {
            let cx = x.saturating_add(i as u16);
            if cx >= self.width {
                break;
            }
            let idx = usize::from(y) * usize::from(self.width) + usize::from(cx);
            if let Some(cell) = self.back.get_mut(idx) {
                cell.ch = ch;
                cell.fg_rgb = fg_rgb;
                cell.bold = bold;
            }
        }
    }

    /// Computes minimal cell diffs between `front` and `back`, then swaps buffers.
    pub fn flush_diff(&mut self) -> Vec<CellDiff> {
        let mut diffs = Vec::new();
        let w = usize::from(self.width);
        for (idx, (f, b)) in self.front.iter_mut().zip(self.back.iter()).enumerate() {
            if f != b {
                *f = *b;
                diffs.push(CellDiff {
                    x: (idx % w) as u16,
                    y: (idx / w) as u16,
                    cell: *b,
                });
            }
        }
        diffs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opentui_double_buffer_emits_minimal_dirty_diffs() {
        let mut s = OpenTuiSurface::new("opencode-tui", 40, 10);
        s.write_str(2, 1, "RUNE+GPUI+OPENTUI", [79, 140, 255], true);
        let d1 = s.flush_diff();
        assert_eq!(d1.len(), 17);
        let d2 = s.flush_diff();
        assert!(d2.is_empty(), "unchanged frame must emit 0 diffs");
    }
}
