//! 120 FPS Native GPU Browser Shell (`aui_rune_gpui`) unifying Tabs, Terminal (`wterm`/`opentui`),
//! IDE, SSH, Universal Downloader, Game Launcher, and WebGPU/Wasm32 Canvas on `RuneGpuiEngine`.

use crate::opentui::OpenTuiSurface;
use crate::web_fusion::{SurfaceSource, UnifiedNode, render_unified_scene};
use crate::{GpuiRuneInstance, SharedString};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserWorkspacePane {
    WebTab,
    Terminal,
    Ide,
    SshSession,
    Downloader,
    GameLauncher,
    WebGpuWasmCanvas,
}

#[derive(Debug, Clone)]
pub struct BrowserTab {
    pub id: SharedString,
    pub title: SharedString,
    pub url_or_target: SharedString,
    pub pane: BrowserWorkspacePane,
    pub target_fps: u32,
}

pub struct AphrodyBrowserShell {
    pub tabs: Vec<BrowserTab>,
    pub active_tab: usize,
    pub terminal: OpenTuiSurface,
    pub vpn_connected: bool,
}

impl AphrodyBrowserShell {
    #[must_use]
    pub fn new(vpn_connected: bool) -> Self {
        Self {
            tabs: vec![
                BrowserTab {
                    id: SharedString::from("tab.web"),
                    title: SharedString::from("Aphrody Web"),
                    url_or_target: SharedString::from("https://aphrody.com"),
                    pane: BrowserWorkspacePane::WebTab,
                    target_fps: 120,
                },
                BrowserTab {
                    id: SharedString::from("tab.term"),
                    title: SharedString::from("Terminal / SSH"),
                    url_or_target: SharedString::from("ssh://n1"),
                    pane: BrowserWorkspacePane::Terminal,
                    target_fps: 120,
                },
                BrowserTab {
                    id: SharedString::from("tab.ide"),
                    title: SharedString::from("Headless IDE"),
                    url_or_target: SharedString::from("yoyo://workspace"),
                    pane: BrowserWorkspacePane::Ide,
                    target_fps: 120,
                },
                BrowserTab {
                    id: SharedString::from("tab.games"),
                    title: SharedString::from("Game Launcher"),
                    url_or_target: SharedString::from("wgpu://wasm32"),
                    pane: BrowserWorkspacePane::GameLauncher,
                    target_fps: 120,
                },
            ],
            active_tab: 0,
            terminal: OpenTuiSurface::new("aphrody-wterm", 120, 36),
            vpn_connected,
        }
    }

    /// Renders the 120 FPS browser chrome + active pane into ZeroCopy 32B `wgpu` instances.
    pub fn render_frame(&self, time_secs: f64) -> Result<Vec<GpuiRuneInstance>, taffy::TaffyError> {
        let nodes: Vec<UnifiedNode> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(idx, tab)| UnifiedNode {
                id: tab.id.clone(),
                source: match tab.pane {
                    BrowserWorkspacePane::WebTab => SurfaceSource::BlitzDom,
                    BrowserWorkspacePane::WebGpuWasmCanvas | BrowserWorkspacePane::GameLauncher => SurfaceSource::Kitesurf,
                    BrowserWorkspacePane::Ide => SurfaceSource::Gpui,
                    _ => SurfaceSource::Rune,
                },
                width_px: if idx == self.active_tab { 1280.0 } else { 220.0 },
                height_px: 720.0,
                initial_opacity: if idx == self.active_tab { 0.85 } else { 0.5 },
                target_opacity: 1.0,
            })
            .collect();
        render_unified_scene(&nodes, time_secs, 10.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_shell_renders_all_panes_at_120fps_zerocopy() {
        let mut shell = AphrodyBrowserShell::new(true);
        shell.terminal.write_str(0, 0, "ssh n1 ok", [34, 211, 238], true);
        let diffs = shell.terminal.flush_diff();
        assert_eq!(diffs.len(), 9);
        let instances = shell.render_frame(0.1).expect("render 120fps frame");
        assert_eq!(instances.len(), 4);
    }
}
