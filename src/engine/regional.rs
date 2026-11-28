//! Locale, language, time zone and theme application.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    pub fn locale(&self) -> String {
        self.model.get_locale()
    }

    pub fn language(&self) -> String {
        self.model.get_language()
    }

    pub fn timezone(&self) -> String {
        self.model.get_timezone()
    }

    pub fn set_locale(&mut self, locale: &str) -> Result<(), String> {
        self.model.set_locale(locale)?;
        self.dirty = true;
        Ok(())
    }

    pub fn set_language(&mut self, language: &str) -> Result<(), String> {
        self.model.set_language(language)?;
        self.dirty = true;
        Ok(())
    }

    pub fn set_timezone(&mut self, timezone: &str) -> Result<(), String> {
        self.model.set_timezone(timezone)?;
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    pub fn theme_name(&self) -> String {
        self.model.get_theme().name
    }

    pub fn theme_swatches(&self) -> Vec<(String, String)> {
        let t = self.model.get_theme();
        [
            ("dk1", t.dk1),
            ("lt1", t.lt1),
            ("dk2", t.dk2),
            ("lt2", t.lt2),
            ("accent1", t.accent1),
            ("accent2", t.accent2),
            ("accent3", t.accent3),
            ("accent4", t.accent4),
            ("accent5", t.accent5),
            ("accent6", t.accent6),
            ("hlink", t.hlink),
        ]
        .iter()
        .map(|(n, c)| (n.to_string(), c.to_string()))
        .collect()
    }

    /// Apply one of the built-in themes by name ("Office"/"Darks"/...).
    pub fn set_theme(&mut self, name: &str) -> Result<(), String> {
        let theme = builtin_themes()
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t)
            .ok_or_else(|| format!("unknown theme: {name}"))?;
        self.model.set_theme(theme);
        self.dirty = true;
        Ok(())
    }
}
