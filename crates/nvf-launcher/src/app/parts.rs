//! A player-made theme's button pictures and window icon (phase 3 of #6949;
//! docs/design/launcher-custom-themes.md, "Pictures (phases 2 and 3)") [design]: which file each
//! picture wants (the theme in use's, the editor's draft), the looks the buttons draw this
//! frame, the window icon, and what the editor's rows do.

use super::pictures::{part_in_folder, typed_path, Load, Want};
use super::*;
use crate::button_look::{self, Look};
use crate::custom_theme::{self as custom, ICON_PART, PARTS};
use crate::theme_picture as pic;
use eframe::egui::IconData;

/// A picked picture ready to copy on Save: its part, its bytes and its file extension.
type PickedPart = (usize, Arc<Vec<u8>>, &'static str);

/// What the editor's picture rows ask of the App.
pub(super) enum PartAct {
    /// Use the path typed in picture `.0`'s box.
    Typed(usize),
    /// Windows' file picker, for picture `.0`.
    #[cfg(windows)]
    Choose(usize),
    Remove(usize),
}

/// The window icon NVForever's own icon.
pub fn default_icon() -> Option<IconData> {
    eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon-64.png")).ok()
}

/// At start, before the window is built (main.rs): the icon of the theme `NVForever.ini`
/// names, if it has one that loads; `None` for the NVForever icon. The same rules and caps as
/// every other picture (the file is read in place, no link followed).
pub fn start_icon() -> Option<IconData> {
    let home = EngineHome::user()?;
    let text = std::fs::read_to_string(home.config_file()).ok()?;
    let id = ini_get(&text, LAUNCHER, "Theme")?;
    let dir = custom::dir(&home.root);
    let (all, _) = custom::scan(&dir, false);
    let custom::Lookup::Custom(theme) = custom::lookup(&all, &id) else { return None };
    let Some(Ok(Want::InFolder(path))) = part_in_folder(&dir, &theme.folder, theme, ICON_PART) else { return None };
    let (bytes, _) = pic::read_file_with(&path, true, &mut || {}).ok()?;
    let d = pic::decode(&bytes, custom::ICON_SIDE).ok()?;
    Some(IconData { rgba: super::pictures::straight(&d.rgba), width: d.width, height: d.height })
}

impl App {
    /// Once per frame, before anything is drawn: what each picture wants, the looks the buttons
    /// draw this frame (the draft's while Show is on, else the theme in use's), and the window
    /// icon. A picture nobody wants any more is dropped, so its texture is freed.
    pub(super) fn part_pictures(&mut self, ctx: &egui::Context) {
        let home = self.home.as_ref().map(|h| h.root.clone());
        let themes = self.themes_dir();
        for i in 0..PARTS {
            let in_use = match (&themes, self.custom_in_use()) {
                (Some(dir), Some(c)) => part_in_folder(dir, &c.folder, c, i),
                _ => None,
            };
            self.pictures.want_part(false, i, in_use, home.as_deref(), ctx);
            let draft = self.draft_part_want(i);
            self.pictures.want_part(true, i, draft, home.as_deref(), ctx);
        }
        let show = self.themes.editor.as_ref().is_some_and(|e| e.show);
        let mut looks = [None; 3];
        for (k, look) in looks.iter_mut().enumerate() {
            *look = self.pictures.part_pic(show, k * 3).map(|normal| Look {
                normal,
                hover: self.pictures.part_pic(show, k * 3 + 1),
                pressed: self.pictures.part_pic(show, k * 3 + 2),
            });
        }
        button_look::set(looks);
        let icon = self.pictures.icon_in_use();
        let key = icon.as_ref().map(|(g, _)| *g);
        if key != self.pictures.icon_sent {
            let data = icon.map(|(_, i)| i).or_else(|| default_icon().map(std::sync::Arc::new));
            ctx.send_viewport_cmd(egui::ViewportCommand::Icon(data));
            self.pictures.icon_sent = key;
        }
    }

    /// The file the editor's draft wants for picture `i`.
    fn draft_part_want(&self, i: usize) -> Option<Result<Want, pic::Reason>> {
        let ed = self.themes.editor.as_ref()?;
        if let Some(p) = &ed.picks[i] {
            return Some(Ok(p.clone()));
        }
        let (dir, folder) = (self.themes_dir()?, ed.saved.as_ref()?);
        part_in_folder(&dir, folder, &ed.draft, i)
    }

    /// Uses a picture file the player gave in the editor's draft for picture `i`: in place when
    /// it is in the theme's own folder, else read from where it is and copied on Save.
    pub(super) fn use_part(&mut self, i: usize, path: PathBuf) {
        let folder = match (self.themes_dir(), self.themes.editor.as_ref().and_then(|e| e.saved.clone())) {
            (Some(d), Some(f)) => Some(d.join(f)),
            _ => None,
        };
        let parent = |p: &Path| p.parent().and_then(|d| std::fs::canonicalize(d).ok());
        let Some(ed) = self.themes.editor.as_mut() else { return };
        let in_folder = match (&folder, path.file_name().and_then(|n| n.to_str())) {
            (Some(folder), Some(name)) if parent(&path).is_some() && parent(&path) == std::fs::canonicalize(folder).ok() && pic::check_file(name).is_ok() => Some(name.to_string()),
            _ => None,
        };
        match in_folder {
            Some(name) => {
                let copied = ed.draft.part_file(i) == Some(name.as_str()) && ed.draft.part_copied(i);
                ed.draft.set_part(i, &name, copied);
                ed.picks[i] = Some(Want::InFolder(path));
            }
            None => {
                ed.draft.set_part(i, "", false);
                ed.picks[i] = Some(Want::Picked(path));
            }
        }
        self.pictures.retry_part(i);
    }

    pub(super) fn part_act(&mut self, act: PartAct) {
        match act {
            PartAct::Typed(i) => {
                let text = self.themes.editor.as_ref().map(|e| e.part_text[i].clone()).unwrap_or_default();
                let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
                match typed_path(&text, home.as_deref()) {
                    Ok(p) => self.use_part(i, p),
                    Err(r) => self.editor_said(r.text(), true),
                }
            }
            #[cfg(windows)]
            PartAct::Choose(i) => {
                if let Some(p) = rfd::FileDialog::new().set_title(custom::part_label(i)).add_filter("Pictures", &pic::EXTENSIONS).pick_file() {
                    self.use_part(i, p);
                }
            }
            PartAct::Remove(i) => {
                if let Some(ed) = self.themes.editor.as_mut() {
                    ed.draft.clear_part(i);
                    // A kind's normal picture takes its hover and pressed ones with it.
                    let end = if i == ICON_PART { i + 1 } else if i % 3 == 0 { i + 3 } else { i + 1 };
                    for p in &mut ed.picks[i..end] {
                        *p = None;
                    }
                }
            }
        }
    }

    /// The pictures of the draft that were picked in this edit and are ready to copy on Save,
    /// or the line why Save waits.
    pub(super) fn picked_parts(&self) -> Result<Vec<PickedPart>, String> {
        let Some(ed) = self.themes.editor.as_ref() else { return Ok(Vec::new()) };
        let mut out = Vec::new();
        for (i, pick) in ed.picks.iter().enumerate() {
            let Some(pick) = pick else { continue };
            let label = custom::part_label(i);
            match (self.pictures.draft_part(i), pick) {
                ((Load::Failed(r), _), _) => return Err(format!("{label} picture not usable. {} Remove it or pick another.", r.text())),
                ((Load::Ready, Some(b)), Want::Picked(_)) => match super::pictures::ext_of(&b) {
                    Some(ext) => out.push((i, b, ext)),
                    None => return Err(format!("{label} picture not usable. {} Remove it or pick another.", pic::Reason::NotPicture.text())),
                },
                ((Load::Ready, _), Want::InFolder(_)) => {}
                _ => return Err("Loading the picture…".into()),
            }
        }
        Ok(out)
    }
}
