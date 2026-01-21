use crate::model::ProjectType;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub last_projects_directory: Option<String>,
    #[serde(default)]
    pub project_types_cache: HashMap<String, ProjectType>,
}

impl AppSettings {
    pub fn config_path() -> Result<PathBuf> {
        let project_dirs = directories::ProjectDirs::from("com", "dev-tools", "dev-tools")
            .context("Failed to get project directories")?;
        let config_dir = project_dirs.config_dir();
        std::fs::create_dir_all(config_dir)?;
        Ok(config_dir.join("settings.json"))
    }

    pub fn load() -> Self {
        match Self::config_path() {
            Ok(path) => {
                if path.exists() {
                    match std::fs::read_to_string(&path) {
                        Ok(content) => match serde_json::from_str::<AppSettings>(&content) {
                            Ok(settings) => settings,
                            Err(_) => Self::default(),
                        },
                        Err(_) => Self::default(),
                    }
                } else {
                    Self::default()
                }
            }
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        let content = serde_json::to_string_pretty(self).context("Failed to serialize settings")?;
        std::fs::write(&path, content).context("Failed to write settings file")?;
        Ok(())
    }

    pub fn get_projects_directory(&self) -> Option<PathBuf> {
        self.last_projects_directory
            .as_ref()
            .map(|s| PathBuf::from(s))
            .filter(|p| p.exists())
    }

    pub fn set_projects_directory(&mut self, path: Option<&Path>) {
        self.last_projects_directory = path.map(|p| p.to_string_lossy().to_string());
    }

    pub fn cache_project_type(&mut self, project_name: &str, project_type: ProjectType) {
        self.project_types_cache
            .insert(project_name.to_string(), project_type);
    }

    pub fn get_cached_project_type(&self, project_name: &str) -> Option<ProjectType> {
        self.project_types_cache.get(project_name).copied()
    }
}
