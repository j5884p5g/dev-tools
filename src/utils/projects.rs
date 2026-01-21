use crate::model::{PackageManager, Project, ProjectType};
use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

/// Scan a directory for projects
pub async fn scan_projects_directory(
    dir: PathBuf,
    cache: HashMap<String, ProjectType>,
) -> Result<Vec<Project>, String> {
    scan_projects_sync(&dir, &cache)
}

fn scan_projects_sync(
    dir: &PathBuf,
    cache: &HashMap<String, ProjectType>,
) -> Result<Vec<Project>, String> {
    let mut projects = Vec::new();

    // Only look at immediate subdirectories (depth 1)
    for entry in WalkDir::new(dir)
        .min_depth(1)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_dir() {
            let project_path = entry.path().to_path_buf();
            let name = project_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown")
                .to_string();

            // Skip hidden directories
            if name.starts_with('.') {
                continue;
            }

            // Check cache first
            let project_type = if let Some(cached_type) = cache.get(&name) {
                *cached_type
            } else {
                detect_project_type(&project_path)
            };

            // Only include known project types
            if !project_type.is_known() {
                continue;
            }

            let scala_version = extract_scala_version(&project_path);
            let sbt_version = extract_sbt_version(&project_path);
            let package_manager = detect_package_manager(&project_path);

            let last_modified = fs::metadata(&project_path)
                .ok()
                .and_then(|m| m.modified().ok())
                .map(|t| chrono::DateTime::<chrono::Local>::from(t));

            projects.push(Project {
                name,
                path: project_path,
                project_type,
                package_manager,
                scala_version,
                sbt_version,
                last_modified,
            });
        }
    }

    // Sort by name
    projects.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    Ok(projects)
}

/// Detect project type based on files present
pub fn detect_project_type(path: &PathBuf) -> ProjectType {
    // Check for Scala/sbt project
    if path.join("build.sbt").exists() || path.join("build.sc").exists() {
        return ProjectType::Scala;
    }

    // Check for Java Maven project
    if path.join("pom.xml").exists() {
        return ProjectType::Java;
    }

    // Check for Java Gradle project
    if path.join("build.gradle").exists() || path.join("build.gradle.kts").exists() {
        return ProjectType::Java;
    }

    // Check for Rust project
    if path.join("Cargo.toml").exists() {
        return ProjectType::Rust;
    }

    // Check for Node.js/Frontend project
    let package_json = path.join("package.json");
    if package_json.exists() {
        return detect_frontend_type(&package_json);
    }

    // Check for Python project
    if path.join("requirements.txt").exists()
        || path.join("setup.py").exists()
        || path.join("pyproject.toml").exists()
    {
        return ProjectType::Python;
    }

    ProjectType::Unknown
}

/// Detect specific frontend framework from package.json
fn detect_frontend_type(package_json_path: &PathBuf) -> ProjectType {
    let content = match fs::read_to_string(package_json_path) {
        Ok(c) => c,
        Err(_) => return ProjectType::NodeJs,
    };

    // Parse dependencies and devDependencies
    let json: serde_json::Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => return ProjectType::NodeJs,
    };

    let deps = json.get("dependencies").and_then(|d| d.as_object());
    let dev_deps = json.get("devDependencies").and_then(|d| d.as_object());

    // Helper to check if a dependency exists
    let has_dep = |name: &str| -> bool {
        deps.map(|d| d.contains_key(name)).unwrap_or(false)
            || dev_deps.map(|d| d.contains_key(name)).unwrap_or(false)
    };

    // Check for Next.js (must be before React since Next.js projects also have React)
    if has_dep("next") {
        return ProjectType::NextJs;
    }

    // Check for Nuxt.js (must be before Vue since Nuxt projects also have Vue)
    if has_dep("nuxt") || has_dep("nuxt3") {
        return ProjectType::Nuxt;
    }

    // Check for Angular
    if has_dep("@angular/core") {
        return ProjectType::Angular;
    }

    // Check for Svelte/SvelteKit
    if has_dep("svelte") || has_dep("@sveltejs/kit") {
        return ProjectType::Svelte;
    }

    // Check for Vue.js
    if has_dep("vue") {
        return ProjectType::Vue;
    }

    // Check for React
    if has_dep("react") {
        return ProjectType::React;
    }

    // Generic Node.js project
    ProjectType::NodeJs
}

/// Extract Scala version from build.sbt
fn extract_scala_version(project_path: &PathBuf) -> Option<String> {
    let build_sbt = project_path.join("build.sbt");
    if !build_sbt.exists() {
        return None;
    }

    let content = fs::read_to_string(build_sbt).ok()?;

    // Look for patterns like:
    // scalaVersion := "2.13.12"
    // scalaVersion := "3.3.1"
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with("scalaVersion") && line.contains(":=") {
            // Extract the version string
            if let Some(start) = line.find('"') {
                if let Some(end) = line[start + 1..].find('"') {
                    return Some(line[start + 1..start + 1 + end].to_string());
                }
            }
        }
    }

    None
}

/// Extract sbt version from project/build.properties
fn extract_sbt_version(project_path: &PathBuf) -> Option<String> {
    let build_props = project_path.join("project").join("build.properties");
    let content = fs::read_to_string(build_props).ok()?;

    for line in content.lines() {
        let line = line.trim();
        if line.starts_with("sbt.version") {
            if let Some(eq_pos) = line.find('=') {
                return Some(line[eq_pos + 1..].trim().to_string());
            }
        }
    }

    None
}

/// Detect package manager based on lock files
fn detect_package_manager(project_path: &PathBuf) -> Option<PackageManager> {
    // Check for pnpm (pnpm-lock.yaml)
    if project_path.join("pnpm-lock.yaml").exists() {
        return Some(PackageManager::Pnpm);
    }
    
    // Check for yarn (yarn.lock)
    if project_path.join("yarn.lock").exists() {
        return Some(PackageManager::Yarn);
    }
    
    // Check for npm (package-lock.json)
    if project_path.join("package-lock.json").exists() {
        return Some(PackageManager::Npm);
    }
    
    // Check if package.json exists (default to npm if no lock file)
    if project_path.join("package.json").exists() {
        return Some(PackageManager::Npm);
    }
    
    None
}
