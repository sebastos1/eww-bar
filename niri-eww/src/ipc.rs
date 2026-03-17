use niri_ipc::{Event, Window, Workspace};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Mutex;

const FALLBACK_ICON_SVG: &str = include_str!("fallback.svg");
static FALLBACK_ICON_PATH: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

fn fallback_icon_path() -> &'static PathBuf {
    FALLBACK_ICON_PATH.get_or_init(|| {
        let path = std::path::Path::new("/tmp/niri-eww-fallback.svg");
        std::fs::write(path, FALLBACK_ICON_SVG).expect("could not write fallback icon");
        path.to_path_buf()
    })
}

#[derive(Default)]
pub struct IconCache {
    cache: Mutex<HashMap<String, Option<PathBuf>>>,
    fallback: Option<PathBuf>,
}

impl IconCache {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(HashMap::new()),
            fallback: Some(fallback_icon_path().clone()),
        }
    }

    pub fn lookup(&self, app_id: &str) -> Option<PathBuf> {
        let mut cache = self.cache.lock().unwrap();
        if !cache.contains_key(app_id) {
            let path = freedesktop_icons::lookup(app_id)
                .with_size(512)
                .find()
                .or_else(|| {
                    linicon::lookup_icon(app_id)
                        .with_size(512)
                        .filter_map(|r| r.ok())
                        .next()
                        .map(|i| i.path)
                });
            cache.insert(app_id.to_string(), path);
        }
        cache
            .get(app_id)
            .and_then(|p| p.clone())
            .or_else(|| self.fallback.clone())
    }
}

#[derive(Serialize)]
pub struct WindowEntry {
    pub id: u64,
    pub app_id: String,
    pub title: String,
    pub focused: bool,
    pub icon: String,
}

#[derive(Serialize)]
pub struct WorkspaceEntry {
    pub id: u64,
    pub idx: u32,
    pub name: Option<String>,
    pub active: bool,
    pub windows: Vec<WindowEntry>,
}

pub type OutputMap = BTreeMap<String, Vec<WorkspaceEntry>>;

#[derive(Default)]
pub struct State {
    pub windows: BTreeMap<u64, Window>,
    pub workspaces: BTreeMap<u64, Workspace>,
    pub ready: bool,
    pending_windows: Option<Vec<Window>>,
    pending_workspaces: Option<Vec<Workspace>>,
}

impl State {
    pub fn apply(&mut self, event: Event) -> bool {
        match event {
            Event::WindowsChanged { windows } => {
                if self.ready {
                    self.windows = windows.into_iter().map(|w| (w.id, w)).collect();
                } else {
                    self.pending_windows = Some(windows);
                    self.try_become_ready();
                }
            }
            Event::WorkspacesChanged { workspaces } => {
                if self.ready {
                    self.workspaces = workspaces.into_iter().map(|ws| (ws.id, ws)).collect();
                } else {
                    self.pending_workspaces = Some(workspaces);
                    self.try_become_ready();
                }
            }
            Event::WindowOpenedOrChanged { window } => {
                if window.is_focused {
                    self.windows.values_mut().for_each(|w| w.is_focused = false);
                }
                self.windows.insert(window.id, window);
            }
            Event::WindowClosed { id } => {
                self.windows.remove(&id);
            }
            Event::WindowFocusChanged { id } => {
                for w in self.windows.values_mut() {
                    w.is_focused = Some(w.id) == id;
                }
            }
            Event::WorkspaceActivated { id, .. } => {
                for ws in self.workspaces.values_mut() {
                    ws.is_active = ws.id == id;
                }
            }
            Event::WorkspaceActiveWindowChanged {
                workspace_id,
                active_window_id,
            } => {
                for w in self.windows.values_mut() {
                    if w.workspace_id == Some(workspace_id) {
                        w.is_focused = Some(w.id) == active_window_id;
                    }
                }
            }
            _ => {}
        }
        self.ready
    }

    fn try_become_ready(&mut self) {
        if self.pending_windows.is_some() && self.pending_workspaces.is_some() {
            self.windows = self
                .pending_windows
                .take()
                .unwrap()
                .into_iter()
                .map(|w| (w.id, w))
                .collect();
            self.workspaces = self
                .pending_workspaces
                .take()
                .unwrap()
                .into_iter()
                .map(|ws| (ws.id, ws))
                .collect();
            self.ready = true;
        }
    }

    pub fn to_output_map(&self, icons: &IconCache) -> OutputMap {
        // group and sort workspaces per output
        let mut workspaces_by_output: BTreeMap<String, Vec<&Workspace>> = BTreeMap::new();
        for ws in self.workspaces.values() {
            if let Some(output) = &ws.output {
                workspaces_by_output
                    .entry(output.clone())
                    .or_default()
                    .push(ws);
            }
        }
        for workspaces in workspaces_by_output.values_mut() {
            workspaces.sort_by_key(|ws| ws.idx);
        }

        // group and sort windows per workspace by scrolling layout position
        let mut windows_by_workspace: BTreeMap<u64, Vec<&Window>> = BTreeMap::new();
        for w in self.windows.values() {
            if let Some(ws_id) = w.workspace_id {
                windows_by_workspace.entry(ws_id).or_default().push(w);
            }
        }
        for wins in windows_by_workspace.values_mut() {
            wins.sort_by_key(|w| w.layout.pos_in_scrolling_layout.unwrap_or_default());
        }

        workspaces_by_output
            .into_iter()
            .map(|(output, workspaces)| {
                let entries = workspaces
                    .into_iter()
                    .filter_map(|ws| {
                        let windows: Vec<WindowEntry> = windows_by_workspace
                            .get(&ws.id)
                            .map(|wins| {
                                wins.iter()
                                    .map(|w| {
                                        let app_id = w.app_id.clone().unwrap_or_default();
                                        let icon = icons
                                            .lookup(&app_id)
                                            .map(|p| p.display().to_string())
                                            .unwrap_or_default();
                                        WindowEntry {
                                            id: w.id,
                                            app_id,
                                            title: w.title.clone().unwrap_or_default(),
                                            focused: w.is_focused,
                                            icon,
                                        }
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();

                        if windows.is_empty() {
                            return None;
                        }

                        Some(WorkspaceEntry {
                            id: ws.id,
                            idx: ws.idx as u32,
                            name: ws.name.clone(),
                            active: ws.is_active,
                            windows,
                        })
                    })
                    .collect();
                (output, entries)
            })
            .collect()
    }
}
