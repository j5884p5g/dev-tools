use std::path::PathBuf;
use std::collections::HashMap;

/// Available tabs in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Projects,
    Docker,
    Database,
}

impl Tab {
    pub fn title(&self) -> &'static str {
        match self {
            Tab::Projects => "Projects",
            Tab::Docker => "Docker",
            Tab::Database => "Database",
        }
    }

    pub fn all() -> Vec<Tab> {
        vec![Tab::Projects, Tab::Docker, Tab::Database]
    }
}

/// Package manager for Node.js projects
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum PackageManager {
    #[default]
    Npm,
    Yarn,
    Pnpm,
}

impl PackageManager {
    pub fn command(&self) -> &'static str {
        match self {
            PackageManager::Npm => "npm",
            PackageManager::Yarn => "yarn",
            PackageManager::Pnpm => "pnpm",
        }
    }
    
    pub fn run_prefix(&self) -> Vec<String> {
        match self {
            PackageManager::Npm => vec!["run".to_string()],
            PackageManager::Yarn => vec![],  // yarn doesn't need "run"
            PackageManager::Pnpm => vec![],  // pnpm doesn't need "run"
        }
    }
    
    pub fn display_name(&self) -> &'static str {
        match self {
            PackageManager::Npm => "npm",
            PackageManager::Yarn => "yarn",
            PackageManager::Pnpm => "pnpm",
        }
    }
}

/// Project type detection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ProjectType {
    #[default]
    Unknown,
    Scala,          // sbt or Mill project
    Java,           // Maven or Gradle
    React,          // React project
    NextJs,         // Next.js project
    Vue,            // Vue.js project
    Nuxt,           // Nuxt.js project
    Angular,        // Angular project
    Svelte,         // Svelte project
    NodeJs,         // Generic Node.js
    Rust,           // Cargo project
    Python,         // Python project
}

impl ProjectType {
    pub fn display_name(&self) -> &'static str {
        match self {
            ProjectType::Unknown => "Unknown",
            ProjectType::Scala => "Scala",
            ProjectType::Java => "Java",
            ProjectType::React => "React",
            ProjectType::NextJs => "Next.js",
            ProjectType::Vue => "Vue",
            ProjectType::Nuxt => "Nuxt",
            ProjectType::Angular => "Angular",
            ProjectType::Svelte => "Svelte",
            ProjectType::NodeJs => "Node.js",
            ProjectType::Rust => "Rust",
            ProjectType::Python => "Python",
        }
    }

    pub fn short_name(&self) -> &'static str {
        match self {
            ProjectType::Unknown => "?",
            ProjectType::Scala => "S",
            ProjectType::Java => "J",
            ProjectType::React => "R",
            ProjectType::NextJs => "N",
            ProjectType::Vue => "V",
            ProjectType::Nuxt => "Nx",
            ProjectType::Angular => "A",
            ProjectType::Svelte => "Sv",
            ProjectType::NodeJs => "Nd",
            ProjectType::Rust => "Rs",
            ProjectType::Python => "Py",
        }
    }

    pub fn color(&self) -> (f32, f32, f32) {
        match self {
            ProjectType::Scala => (0.8, 0.2, 0.2),      // Red
            ProjectType::Java => (0.9, 0.5, 0.1),       // Orange
            ProjectType::React => (0.2, 0.8, 0.9),      // Cyan
            ProjectType::NextJs => (0.1, 0.1, 0.1),     // Black
            ProjectType::Vue => (0.2, 0.7, 0.4),        // Green
            ProjectType::Nuxt => (0.0, 0.8, 0.5),       // Teal
            ProjectType::Angular => (0.9, 0.2, 0.3),    // Red
            ProjectType::Svelte => (1.0, 0.4, 0.0),     // Orange
            ProjectType::NodeJs => (0.4, 0.6, 0.2),     // Green
            ProjectType::Rust => (0.9, 0.4, 0.2),       // Rust orange
            ProjectType::Python => (0.2, 0.5, 0.9),     // Blue
            ProjectType::Unknown => (0.5, 0.5, 0.5),    // Gray
        }
    }

    pub fn is_known(&self) -> bool {
        *self != ProjectType::Unknown
    }
}

/// Commands available for a project type
#[derive(Debug, Clone)]
pub struct ProjectCommand {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub description: String,
}

impl ProjectType {
    pub fn get_commands(&self) -> Vec<ProjectCommand> {
        match self {
            ProjectType::Scala => vec![
                ProjectCommand {
                    name: "Compile".to_string(),
                    command: "sbt".to_string(),
                    args: vec!["--client".to_string(), "compile".to_string()],
                    description: "Compile the project".to_string(),
                },
                ProjectCommand {
                    name: "Clean Compile".to_string(),
                    command: "sbt".to_string(),
                    args: vec!["--client".to_string(), "clean; compile".to_string()],
                    description: "Clean and compile".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: "sbt".to_string(),
                    args: vec!["--client".to_string(), "test".to_string()],
                    description: "Run tests".to_string(),
                },
                ProjectCommand {
                    name: "Publish Local".to_string(),
                    command: "sbt".to_string(),
                    args: vec!["--client".to_string(), "compile; publishLocal".to_string()],
                    description: "Compile and publish locally".to_string(),
                },
                ProjectCommand {
                    name: "Docker Publish".to_string(),
                    command: "sbt".to_string(),
                    args: vec!["--client".to_string(), "docker:publishLocal".to_string()],
                    description: "Build and publish Docker image locally".to_string(),
                },
                ProjectCommand {
                    name: "IT Test".to_string(),
                    command: "sbt".to_string(),
                    args: vec!["--client".to_string(), "deployAndRunItTest".to_string()],
                    description: "Deploy and run integration tests".to_string(),
                },
                ProjectCommand {
                    name: "Run".to_string(),
                    command: "sbt".to_string(),
                    args: vec!["--client".to_string(), "run".to_string()],
                    description: "Run the application".to_string(),
                },
            ],
            ProjectType::Java => vec![
                ProjectCommand {
                    name: "Compile".to_string(),
                    command: "mvn".to_string(),
                    args: vec!["compile".to_string()],
                    description: "Compile the project".to_string(),
                },
                ProjectCommand {
                    name: "Clean Compile".to_string(),
                    command: "mvn".to_string(),
                    args: vec!["clean".to_string(), "compile".to_string()],
                    description: "Clean and compile".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: "mvn".to_string(),
                    args: vec!["test".to_string()],
                    description: "Run tests".to_string(),
                },
                ProjectCommand {
                    name: "Package".to_string(),
                    command: "mvn".to_string(),
                    args: vec!["package".to_string()],
                    description: "Package the project".to_string(),
                },
            ],
            ProjectType::React | ProjectType::Vue | ProjectType::Svelte | ProjectType::NodeJs => vec![
                ProjectCommand {
                    name: "Install".to_string(),
                    command: "npm".to_string(),
                    args: vec!["install".to_string()],
                    description: "Install dependencies".to_string(),
                },
                ProjectCommand {
                    name: "Dev".to_string(),
                    command: "npm".to_string(),
                    args: vec!["run".to_string(), "dev".to_string()],
                    description: "Start dev server".to_string(),
                },
                ProjectCommand {
                    name: "Build".to_string(),
                    command: "npm".to_string(),
                    args: vec!["run".to_string(), "build".to_string()],
                    description: "Build for production".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: "npm".to_string(),
                    args: vec!["test".to_string()],
                    description: "Run tests".to_string(),
                },
            ],
            ProjectType::NextJs | ProjectType::Nuxt => vec![
                ProjectCommand {
                    name: "Install".to_string(),
                    command: "npm".to_string(),
                    args: vec!["install".to_string()],
                    description: "Install dependencies".to_string(),
                },
                ProjectCommand {
                    name: "Dev".to_string(),
                    command: "npm".to_string(),
                    args: vec!["run".to_string(), "dev".to_string()],
                    description: "Start dev server".to_string(),
                },
                ProjectCommand {
                    name: "Build".to_string(),
                    command: "npm".to_string(),
                    args: vec!["run".to_string(), "build".to_string()],
                    description: "Build for production".to_string(),
                },
                ProjectCommand {
                    name: "Start".to_string(),
                    command: "npm".to_string(),
                    args: vec!["run".to_string(), "start".to_string()],
                    description: "Start production server".to_string(),
                },
            ],
            ProjectType::Angular => vec![
                ProjectCommand {
                    name: "Install".to_string(),
                    command: "npm".to_string(),
                    args: vec!["install".to_string()],
                    description: "Install dependencies".to_string(),
                },
                ProjectCommand {
                    name: "Serve".to_string(),
                    command: "ng".to_string(),
                    args: vec!["serve".to_string()],
                    description: "Start dev server".to_string(),
                },
                ProjectCommand {
                    name: "Build".to_string(),
                    command: "ng".to_string(),
                    args: vec!["build".to_string()],
                    description: "Build for production".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: "ng".to_string(),
                    args: vec!["test".to_string()],
                    description: "Run tests".to_string(),
                },
            ],
            ProjectType::Rust => vec![
                ProjectCommand {
                    name: "Build".to_string(),
                    command: "cargo".to_string(),
                    args: vec!["build".to_string()],
                    description: "Build the project".to_string(),
                },
                ProjectCommand {
                    name: "Run".to_string(),
                    command: "cargo".to_string(),
                    args: vec!["run".to_string()],
                    description: "Run the project".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: "cargo".to_string(),
                    args: vec!["test".to_string()],
                    description: "Run tests".to_string(),
                },
                ProjectCommand {
                    name: "Release".to_string(),
                    command: "cargo".to_string(),
                    args: vec!["build".to_string(), "--release".to_string()],
                    description: "Build release".to_string(),
                },
            ],
            ProjectType::Python => vec![
                ProjectCommand {
                    name: "Install".to_string(),
                    command: "pip".to_string(),
                    args: vec!["install".to_string(), "-r".to_string(), "requirements.txt".to_string()],
                    description: "Install dependencies".to_string(),
                },
                ProjectCommand {
                    name: "Run".to_string(),
                    command: "python".to_string(),
                    args: vec!["main.py".to_string()],
                    description: "Run main.py".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: "pytest".to_string(),
                    args: vec![],
                    description: "Run tests".to_string(),
                },
            ],
            ProjectType::Unknown => vec![],
        }
    }
}

/// Represents a project found in the projects directory
#[derive(Debug, Clone)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    pub project_type: ProjectType,
    pub package_manager: Option<PackageManager>,
    pub scala_version: Option<String>,
    pub sbt_version: Option<String>,
    pub last_modified: Option<chrono::DateTime<chrono::Local>>,
}

impl Project {
    pub fn type_badge(&self) -> &'static str {
        self.project_type.display_name()
    }
    
    /// Get commands for this project, using the correct package manager for frontend projects
    pub fn get_commands(&self) -> Vec<ProjectCommand> {
        let pm = self.package_manager.unwrap_or(PackageManager::Npm);
        let pm_cmd = pm.command().to_string();
        
        match self.project_type {
            ProjectType::React | ProjectType::Vue | ProjectType::Svelte | ProjectType::NodeJs => vec![
                ProjectCommand {
                    name: "Install".to_string(),
                    command: pm_cmd.clone(),
                    args: vec!["install".to_string()],
                    description: format!("{} install", pm.display_name()),
                },
                ProjectCommand {
                    name: "Dev".to_string(),
                    command: pm_cmd.clone(),
                    args: if pm == PackageManager::Npm { 
                        vec!["run".to_string(), "dev".to_string()] 
                    } else { 
                        vec!["dev".to_string()] 
                    },
                    description: "Start dev server".to_string(),
                },
                ProjectCommand {
                    name: "Build".to_string(),
                    command: pm_cmd.clone(),
                    args: if pm == PackageManager::Npm { 
                        vec!["run".to_string(), "build".to_string()] 
                    } else { 
                        vec!["build".to_string()] 
                    },
                    description: "Build for production".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: pm_cmd.clone(),
                    args: vec!["test".to_string()],
                    description: "Run tests".to_string(),
                },
            ],
            ProjectType::NextJs | ProjectType::Nuxt => vec![
                ProjectCommand {
                    name: "Install".to_string(),
                    command: pm_cmd.clone(),
                    args: vec!["install".to_string()],
                    description: format!("{} install", pm.display_name()),
                },
                ProjectCommand {
                    name: "Dev".to_string(),
                    command: pm_cmd.clone(),
                    args: if pm == PackageManager::Npm { 
                        vec!["run".to_string(), "dev".to_string()] 
                    } else { 
                        vec!["dev".to_string()] 
                    },
                    description: "Start dev server".to_string(),
                },
                ProjectCommand {
                    name: "Build".to_string(),
                    command: pm_cmd.clone(),
                    args: if pm == PackageManager::Npm { 
                        vec!["run".to_string(), "build".to_string()] 
                    } else { 
                        vec!["build".to_string()] 
                    },
                    description: "Build for production".to_string(),
                },
                ProjectCommand {
                    name: "Start".to_string(),
                    command: pm_cmd.clone(),
                    args: if pm == PackageManager::Npm { 
                        vec!["run".to_string(), "start".to_string()] 
                    } else { 
                        vec!["start".to_string()] 
                    },
                    description: "Start production server".to_string(),
                },
            ],
            ProjectType::Angular => vec![
                ProjectCommand {
                    name: "Install".to_string(),
                    command: pm_cmd.clone(),
                    args: vec!["install".to_string()],
                    description: format!("{} install", pm.display_name()),
                },
                ProjectCommand {
                    name: "Serve".to_string(),
                    command: "ng".to_string(),
                    args: vec!["serve".to_string()],
                    description: "Start dev server".to_string(),
                },
                ProjectCommand {
                    name: "Build".to_string(),
                    command: "ng".to_string(),
                    args: vec!["build".to_string()],
                    description: "Build for production".to_string(),
                },
                ProjectCommand {
                    name: "Test".to_string(),
                    command: "ng".to_string(),
                    args: vec!["test".to_string()],
                    description: "Run tests".to_string(),
                },
            ],
            // For non-frontend projects, use the default commands
            _ => self.project_type.get_commands(),
        }
    }
}

/// Terminal output for command execution
#[derive(Debug, Clone, Default)]
pub struct TerminalOutput {
    pub lines: Vec<TerminalLine>,
    pub is_running: bool,
    pub current_command: Option<String>,
    pub exit_code: Option<i32>,
    pub copy_feedback: bool,
}

#[derive(Debug, Clone)]
pub struct TerminalLine {
    pub text: String,
    pub is_error: bool,
}

impl TerminalOutput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.is_running = false;
        self.current_command = None;
        self.exit_code = None;
        self.copy_feedback = false;
    }

    pub fn add_line(&mut self, text: String, is_error: bool) {
        // Limit max lines to prevent unbounded memory growth
        if self.lines.len() > 5000 {
            self.lines.drain(0..500);
        }
        self.lines.push(TerminalLine { text, is_error });
    }

    /// Get all output as a single string for the text editor
    pub fn as_text(&self) -> String {
        self.lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// State for the Projects tab
#[derive(Debug, Clone, Default)]
pub struct ProjectsState {
    pub projects_dir: Option<PathBuf>,
    pub projects: Vec<Project>,
    pub selected_project_index: Option<usize>,
    pub loading: bool,
    pub search_query: String,
    pub status: String,
    pub terminal_output: TerminalOutput,
    pub project_types_cache: HashMap<String, ProjectType>,
}

impl ProjectsState {
    pub fn new() -> Self {
        Self {
            projects_dir: None,
            projects: Vec::new(),
            selected_project_index: None,
            loading: false,
            search_query: String::new(),
            status: "Select a projects directory to get started".to_string(),
            terminal_output: TerminalOutput::new(),
            project_types_cache: HashMap::new(),
        }
    }

    pub fn filtered_projects(&self) -> Vec<(usize, &Project)> {
        let base_iter = self.projects.iter().enumerate()
            // Filter out unknown projects
            .filter(|(_, p)| p.project_type.is_known());
        
        if self.search_query.trim().is_empty() {
            base_iter.collect()
        } else {
            let query = self.search_query.to_lowercase();
            base_iter
                .filter(|(_, p)| p.name.to_lowercase().contains(&query))
                .collect()
        }
    }

    pub fn selected_project(&self) -> Option<&Project> {
        self.selected_project_index
            .and_then(|idx| self.projects.get(idx))
    }
    
    pub fn known_projects_count(&self) -> usize {
        self.projects.iter().filter(|p| p.project_type.is_known()).count()
    }
}

/// Docker container information
#[derive(Debug, Clone)]
pub struct DockerContainer {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub created: String,
    pub ports: String,
    pub size: String,
}

/// State for the Docker tab
#[derive(Debug, Clone, Default)]
pub struct DockerState {
    pub containers: Vec<DockerContainer>,
    pub selected_container_id: Option<String>,
    pub search_query: String,
    pub loading: bool,
    pub status: String,
    pub logs: String,
    pub logs_loading: bool,
    pub copy_feedback: bool,
    pub info_loading: bool,
    pub show_info: bool,
    pub confirm_action: Option<String>,
    pub container_info: Option<crate::utils::docker::ContainerInfo>,
    pub container_stats: Option<(String, String, String)>, // CPU, Memory, Network
    pub stats_loading: bool,
}

impl DockerState {
    pub fn new() -> Self {
        Self {
            containers: Vec::new(),
            selected_container_id: None,
            search_query: String::new(),
            loading: false,
            status: "Click refresh to load containers".to_string(),
            logs: String::new(),
            logs_loading: false,
            copy_feedback: false,
            info_loading: false,
            show_info: false,
            confirm_action: None,
            container_info: None,
            container_stats: None,
            stats_loading: false,
        }
    }

    pub fn filtered_containers(&self) -> Vec<&DockerContainer> {
        if self.search_query.trim().is_empty() {
            self.containers.iter().collect()
        } else {
            let query = self.search_query.to_lowercase();
            self.containers
                .iter()
                .filter(|c| c.name.to_lowercase().contains(&query))
                .collect()
        }
    }

    pub fn selected_container(&self) -> Option<&DockerContainer> {
        self.selected_container_id
            .as_ref()
            .and_then(|id| self.containers.iter().find(|c| c.id == *id))
    }
}

/// State for the Database tab (placeholder for now)
#[derive(Debug, Clone, Default)]
pub struct DatabaseState {
    pub status: String,
}

impl DatabaseState {
    pub fn new() -> Self {
        Self {
            status: "Database management coming soon...".to_string(),
        }
    }
}

/// Main application state
pub struct AppState {
    pub current_tab: Tab,
    pub projects_state: ProjectsState,
    pub docker_state: DockerState,
    pub database_state: DatabaseState,
    pub loading_rotation: f32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_tab: Tab::Projects,
            projects_state: ProjectsState::new(),
            docker_state: DockerState::new(),
            database_state: DatabaseState::new(),
            loading_rotation: 0.0,
        }
    }
}
