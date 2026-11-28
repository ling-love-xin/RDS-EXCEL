//! Workbook construction, open and save.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    pub fn new_empty() -> Result<Self, String> {
        let name = Box::leak("Book1".to_string().into_boxed_str());
        let model = UserModel::new_empty(name, "en", "UTC", "en")?;
        Ok(Self {
            model,
            file_path: None,
            editing: None,
            clipboard: None,
            dirty: false,
            status: Some("Ready".to_string()),
        })
    }

    pub fn open(path: impl Into<PathBuf>) -> Result<Self, String> {
        let path = path.into();
        // Last argument is the *language* (not the workbook name): passing the
        // file stem there made every Open fail with "Invalid language".
        let model = ironcalc::import::load_from_xlsx(
            path.to_string_lossy().as_ref(),
            "en",
            "UTC",
            "en",
        )
        .map_err(|e| format!("Failed to open {path:?}: {e}"))?;
        let model = UserModel::from_model(model);
        Ok(Self {
            model,
            file_path: Some(path),
            editing: None,
            clipboard: None,
            dirty: false,
            status: Some("Ready".to_string()),
        })
    }

    /// Save to `path` (or the remembered file). IronCalc's `save_to_xlsx`
    /// refuses to overwrite, so the export goes to a sibling `.rds-tmp.xlsx`
    /// first and is then renamed over the target — a failed write leaves the
    /// previous file untouched instead of deleting it.
    pub fn save(&mut self, path: Option<PathBuf>) -> Result<PathBuf, String> {
        let path = match path {
            Some(p) => p.into(),
            None => self
                .file_path
                .clone()
                .ok_or_else(|| "No file path: use Save As".to_string())?,
        };
        let path_str = path.to_string_lossy().into_owned();
        // IronCalc refuses to overwrite, and deleting the target first would
        // lose the existing file if the write fails. Write to a sibling temp
        // file and move it over the target instead (atomic on NTFS).
        let tmp_str = {
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "workbook".to_string());
            let tmp_name = format!("{stem}.rds-tmp.xlsx");
            match path.parent() {
                Some(dir) => dir.join(tmp_name).to_string_lossy().into_owned(),
                None => tmp_name,
            }
        };
        if std::path::Path::new(&tmp_str).exists() {
            let _ = std::fs::remove_file(&tmp_str);
        }
        ironcalc::export::save_to_xlsx(self.model.get_model(), &tmp_str)
            .map_err(|e| format!("Failed to save {path_str}: {e}"))?;
        std::fs::rename(&tmp_str, &path_str).map_err(|e| {
            let _ = std::fs::remove_file(&tmp_str);
            format!("Cannot replace {path_str}: {e}")
        })?;
        self.file_path = Some(path.clone());
        self.dirty = false;
        self.status = Some(format!("Saved {}", path.display()));
        Ok(path)
    }
}
