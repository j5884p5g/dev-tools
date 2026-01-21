use crate::message::Message;
use crate::model::AppState;
use crate::settings::AppSettings;
use crate::theme::{cosmic_theme, ThemeMode};
use crate::utils::command_runner::COMMAND_RUNNER;
use crate::utils::projects::scan_projects_directory;
use crate::utils::sbt_cleanup::{register_sbt_project, shutdown_all_sbt_servers};
use crate::view::{build_shutdown_view, build_view};
use iced::time;
use iced::widget::text_editor;
use iced::event::{self, Event};
use iced::widget::scrollable;
use iced::window;
use iced::{Application, Command, Subscription, Theme};
use std::process::Command as StdCommand;
use std::time::Duration;

pub struct DevToolsApp {
    state: AppState,
    theme_mode: ThemeMode,
    terminal_content: text_editor::Content,
    docker_logs_content: text_editor::Content,
    is_shutting_down: bool,
}

impl Application for DevToolsApp {
    type Message = Message;
    type Theme = Theme;
    type Executor = iced::executor::Default;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        let settings = AppSettings::load();
        let mut state = AppState::default();

        // Load cached project types
        state.projects_state.project_types_cache = settings.project_types_cache.clone();

        // Load saved projects directory
        let initial_command = if let Some(path) = settings.get_projects_directory() {
            state.projects_state.projects_dir = Some(path.clone());
            state.projects_state.loading = true;
            state.projects_state.status = "Loading projects...".to_string();
            let cache = state.projects_state.project_types_cache.clone();
            Command::perform(
                async move { scan_projects_directory(path, cache).await },
                Message::ProjectsScanned,
            )
        } else {
            Command::none()
        };

        (
            Self {
                state,
                theme_mode: ThemeMode::Dark,
                terminal_content: text_editor::Content::new(),
                docker_logs_content: text_editor::Content::new(),
                is_shutting_down: false,
            },
            initial_command,
        )
    }

    fn title(&self) -> String {
        format!("Dev Tools - {}", self.state.current_tab.title())
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            // Tab navigation
            Message::TabSelected(tab) => {
                self.state.current_tab = tab;
                // Auto-refresh Docker containers when switching to Docker tab
                if tab == crate::model::Tab::Docker && self.state.docker_state.containers.is_empty() && !self.state.docker_state.loading {
                    self.state.docker_state.loading = true;
                    self.state.docker_state.status = "Loading containers...".to_string();
                    return Command::perform(
                        crate::utils::docker::list_containers(),
                        Message::DockerContainersLoaded,
                    );
                }
                Command::none()
            }

            // Theme toggle
            Message::ToggleTheme => {
                self.theme_mode = match self.theme_mode {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                Command::none()
            }

            // Projects tab
            Message::SelectProjectsDirectory => {
                let saved_path = self.state.projects_state.projects_dir.clone();
                Command::perform(
                    async move {
                        let mut dialog = rfd::AsyncFileDialog::new();
                        if let Some(path) = saved_path {
                            dialog = dialog.set_directory(&path);
                        }
                        dialog
                            .pick_folder()
                            .await
                            .map(|handle| handle.path().to_path_buf())
                    },
                    Message::ProjectsDirectorySelected,
                )
            }

            Message::ProjectsDirectorySelected(path) => {
                if let Some(dir) = path {
                    // Save to settings
                    let mut settings = AppSettings::load();
                    settings.set_projects_directory(Some(&dir));
                    let _ = settings.save();

                    self.state.projects_state.projects_dir = Some(dir.clone());
                    self.state.projects_state.loading = true;
                    self.state.projects_state.status = "Scanning for projects...".to_string();
                    self.state.projects_state.projects.clear();
                    self.state.projects_state.selected_project_index = None;

                    let cache = self.state.projects_state.project_types_cache.clone();
                    return Command::perform(
                        async move { scan_projects_directory(dir, cache).await },
                        Message::ProjectsScanned,
                    );
                }
                Command::none()
            }

            Message::ProjectsScanned(result) => {
                self.state.projects_state.loading = false;
                match result {
                    Ok(projects) => {
                        // Update cache with detected types
                        let mut settings = AppSettings::load();
                        for project in &projects {
                            settings.cache_project_type(&project.name, project.project_type);
                            self.state
                                .projects_state
                                .project_types_cache
                                .insert(project.name.clone(), project.project_type);
                        }
                        let _ = settings.save();

                        let count = projects.iter().filter(|p| p.project_type.is_known()).count();
                        self.state.projects_state.projects = projects;
                        self.state.projects_state.status = if count == 0 {
                            "No recognized projects found".to_string()
                        } else {
                            format!("Found {} project(s)", count)
                        };
                    }
                    Err(e) => {
                        self.state.projects_state.status = format!("Error scanning: {}", e);
                    }
                }
                Command::none()
            }

            Message::ProjectSelected(index) => {
                let filtered = self.state.projects_state.filtered_projects();
                if index < filtered.len() {
                    let (actual_index, _) = filtered[index];
                    self.state.projects_state.selected_project_index = Some(actual_index);
                    // Clear terminal when selecting a new project
                    self.state.projects_state.terminal_output.clear();
                    self.terminal_content = text_editor::Content::new();
                    COMMAND_RUNNER.clear();
                }
                Command::none()
            }

            Message::ProjectSearchChanged(query) => {
                self.state.projects_state.search_query = query;
                // Clear selection when searching
                self.state.projects_state.selected_project_index = None;
                Command::none()
            }

            Message::RefreshProjects => {
                if let Some(dir) = self.state.projects_state.projects_dir.clone() {
                    self.state.projects_state.loading = true;
                    self.state.projects_state.status = "Refreshing projects...".to_string();
                    let cache = self.state.projects_state.project_types_cache.clone();
                    return Command::perform(
                        async move { scan_projects_directory(dir, cache).await },
                        Message::ProjectsScanned,
                    );
                }
                Command::none()
            }

            Message::OpenProjectInTerminal(index) => {
                let filtered = self.state.projects_state.filtered_projects();
                if index < filtered.len() {
                    let (actual_index, _) = filtered[index];
                    if let Some(project) = self.state.projects_state.projects.get(actual_index) {
                        let path = project.path.clone();
                        #[cfg(target_os = "linux")]
                        {
                            let _ = StdCommand::new("x-terminal-emulator")
                                .current_dir(&path)
                                .spawn()
                                .or_else(|_| {
                                    StdCommand::new("gnome-terminal")
                                        .arg("--working-directory")
                                        .arg(&path)
                                        .spawn()
                                });
                        }
                        #[cfg(target_os = "macos")]
                        {
                            let _ = StdCommand::new("open")
                                .args(["-a", "Terminal"])
                                .arg(&path)
                                .spawn();
                        }
                    }
                }
                Command::none()
            }

            Message::OpenProjectInEditor(index) => {
                let filtered = self.state.projects_state.filtered_projects();
                if index < filtered.len() {
                    let (actual_index, _) = filtered[index];
                    if let Some(project) = self.state.projects_state.projects.get(actual_index) {
                        let path = project.path.clone();
                        let _ = StdCommand::new("code")
                            .arg(&path)
                            .spawn()
                            .or_else(|_| StdCommand::new("cursor").arg(&path).spawn());
                    }
                }
                Command::none()
            }

            // Command execution
            Message::RunCommand(cmd) => {
                if let Some(project) = self.state.projects_state.selected_project() {
                    let project_path = project.path.clone();
                    let command = cmd.command.clone();
                    let args = cmd.args.clone();
                    let cmd_display = format!("{} {}", command, args.join(" "));

                    // Register sbt project for cleanup on exit
                    if command == "sbt" {
                        register_sbt_project(project_path.clone());
                    }

                    // Clear previous output and set running state
                    self.state.projects_state.terminal_output.clear();
                    self.state.projects_state.terminal_output.is_running = true;
                    self.state.projects_state.terminal_output.current_command =
                        Some(cmd_display.clone());
                    self.state
                        .projects_state
                        .terminal_output
                        .add_line(format!("$ {}", cmd_display), false);
                    
                    // Update text editor with initial command
                    let full_text = self.state.projects_state.terminal_output.as_text();
                    self.terminal_content = text_editor::Content::with_text(&full_text);

                    // Start the command using the global runner
                    match COMMAND_RUNNER.run(project_path, command, args) {
                        Ok(_) => {}
                        Err(e) => {
                            self.state.projects_state.terminal_output.add_line(
                                format!("Error: {}", e),
                                true,
                            );
                            self.state.projects_state.terminal_output.is_running = false;
                        }
                    }
                }
                Command::none()
            }

            Message::CommandOutput(_lines, _has_error, _exit_code) => {
                // This message is no longer used with the new approach
                Command::none()
            }

            Message::CommandFinished(exit_code) => {
                self.state.projects_state.terminal_output.is_running = false;
                self.state.projects_state.terminal_output.exit_code = exit_code;

                let status = if let Some(code) = exit_code {
                    if code == 0 {
                        "✓ Command completed successfully".to_string()
                    } else {
                        format!("✗ Command failed with exit code {}", code)
                    }
                } else {
                    "✓ Command completed".to_string()
                };
                self.state
                    .projects_state
                    .terminal_output
                    .add_line(status, exit_code.map(|c| c != 0).unwrap_or(false));

                Command::none()
            }

            Message::ClearTerminal => {
                self.state.projects_state.terminal_output.clear();
                self.terminal_content = text_editor::Content::new();
                COMMAND_RUNNER.clear();
                Command::none()
            }

            Message::StopCommand => {
                // Stop the running command (kills sbt client only, server stays running)
                COMMAND_RUNNER.stop();
                
                self.state.projects_state.terminal_output.is_running = false;
                self.state
                    .projects_state
                    .terminal_output
                    .add_line("⚠ Command stopped".to_string(), true);
                
                // Update terminal content
                let full_text = self.state.projects_state.terminal_output.as_text();
                self.terminal_content = text_editor::Content::with_text(&full_text);
                
                Command::none()
            }

            Message::CopyTerminalOutput => {
                // Copy terminal output to clipboard
                let output_text = self.state.projects_state.terminal_output.as_text();
                self.state.projects_state.terminal_output.copy_feedback = true;
                
                // Reset feedback after 1.5 seconds
                return Command::batch(vec![
                    iced::clipboard::write(output_text),
                    Command::perform(
                        async {
                            tokio::time::sleep(Duration::from_millis(1500)).await;
                        },
                        |_| Message::CopyFeedbackReset,
                    ),
                ]);
            }

            Message::CopyFeedbackReset => {
                self.state.projects_state.terminal_output.copy_feedback = false;
                Command::none()
            }

            Message::TerminalEditorAction(action) => {
                // Only allow selection and copy actions, not editing
                match &action {
                    text_editor::Action::Select(_) | 
                    text_editor::Action::SelectWord |
                    text_editor::Action::SelectLine |
                    text_editor::Action::Click(_) |
                    text_editor::Action::Drag(_) |
                    text_editor::Action::Scroll { .. } => {
                        self.terminal_content.perform(action);
                    }
                    _ => {} // Ignore edit actions
                }
                Command::none()
            }

            // Docker tab
            Message::DockerRefresh => {
                self.state.docker_state.loading = true;
                self.state.docker_state.status = "Loading containers...".to_string();
                return Command::perform(
                    crate::utils::docker::list_containers(),
                    Message::DockerContainersLoaded,
                );
            }

            Message::DockerContainersLoaded(result) => {
                self.state.docker_state.loading = false;
                match result {
                    Ok(containers) => {
                        self.state.docker_state.containers = containers;
                        let count = self.state.docker_state.containers.len();
                        self.state.docker_state.status = if count == 0 {
                            "No containers found".to_string()
                        } else {
                            format!("Found {} container(s)", count)
                        };
                    }
                    Err(e) => {
                        self.state.docker_state.status = format!("Error: {}", e);
                    }
                }
                Command::none()
            }

            Message::DockerContainerSelected(container_id) => {
                // Check if we're selecting a different container
                let is_different_container = self.state.docker_state.selected_container_id != container_id;
                
                self.state.docker_state.selected_container_id = container_id.clone();
                self.state.docker_state.show_info = false; // Reset to logs view
                
                // Clear info if selecting a different container
                if is_different_container {
                    self.state.docker_state.container_info = None;
                    self.state.docker_state.container_stats = None;
                }
                
                // Load logs when container is selected
                if let Some(id) = container_id {
                    let id_for_async = id.clone();
                    let id_for_result = id.clone();
                    self.state.docker_state.logs_loading = true;
                    self.state.docker_state.logs = String::new();
                    return Command::perform(
                        async move {
                            crate::utils::docker::get_container_logs(&id_for_async, 500).await
                        },
                        move |result| Message::DockerLogsLoaded(id_for_result, result),
                    );
                } else {
                    self.state.docker_state.logs = String::new();
                }
                Command::none()
            }

            Message::DockerContainerSearchChanged(query) => {
                self.state.docker_state.search_query = query;
                // Clear selection when searching
                self.state.docker_state.selected_container_id = None;
                self.state.docker_state.logs = String::new();
                Command::none()
            }

            Message::DockerContainerStart(container_id) => {
                return Command::perform(
                    async move {
                        crate::utils::docker::start_container(&container_id).await
                    },
                    |_result| {
                        Message::DockerRefresh
                    },
                );
            }

            Message::DockerContainerStop(container_id) => {
                return Command::perform(
                    async move {
                        crate::utils::docker::stop_container(&container_id).await
                    },
                    |_result| {
                        Message::DockerRefresh
                    },
                );
            }

            Message::DockerContainerRestart(container_id) => {
                return Command::perform(
                    async move {
                        crate::utils::docker::restart_container(&container_id).await
                    },
                    |_result| {
                        Message::DockerRefresh
                    },
                );
            }

            Message::DockerContainerDelete(container_id) => {
                let id_clone = container_id.clone();
                // Clear selection if deleting selected container
                if self.state.docker_state.selected_container_id.as_ref() == Some(&id_clone) {
                    self.state.docker_state.selected_container_id = None;
                    self.state.docker_state.logs = String::new();
                }
                return Command::perform(
                    async move {
                        crate::utils::docker::delete_container(&container_id).await
                    },
                    |_result| {
                        Message::DockerRefresh
                    },
                );
            }

            Message::DockerPruneImages => {
                return Command::perform(
                    crate::utils::docker::prune_images(),
                    |_result| {
                        Message::DockerRefresh
                    },
                );
            }

            Message::DockerPruneVolumes => {
                return Command::perform(
                    crate::utils::docker::prune_volumes(),
                    |_result| {
                        Message::DockerRefresh
                    },
                );
            }

            Message::DockerPruneAll => {
                return Command::perform(
                    crate::utils::docker::prune_all(),
                    |_result| {
                        Message::DockerRefresh
                    },
                );
            }

            Message::DockerLogsLoaded(_container_id, result) => {
                self.state.docker_state.logs_loading = false;
                let should_scroll = match result {
                    Ok(logs) => {
                        // Only update and scroll if logs actually changed
                        if self.state.docker_state.logs != logs {
                            self.state.docker_state.logs = logs.clone();
                            self.docker_logs_content = text_editor::Content::with_text(&logs);
                            true
                        } else {
                            false
                        }
                    }
                    Err(e) => {
                        let error_msg = format!("Error loading logs: {}", e);
                        if self.state.docker_state.logs != error_msg {
                            self.state.docker_state.logs = error_msg.clone();
                            self.docker_logs_content = text_editor::Content::with_text(&error_msg);
                            true
                        } else {
                            false
                        }
                    }
                };
                
                // Only scroll to bottom if logs changed
                if should_scroll {
                    scrollable::snap_to(
                        scrollable::Id::new("docker_logs_scroll"),
                        scrollable::RelativeOffset { x: 0.0, y: 1.0 },
                    )
                } else {
                    Command::none()
                }
            }

            Message::DockerCommandFinished(_exit_code) => {
                // Could handle command completion here if needed
                Command::none()
            }

            Message::DockerCopyLogs => {
                let logs = self.state.docker_state.logs.clone();
                self.state.docker_state.copy_feedback = true;
                return Command::batch(vec![
                    iced::clipboard::write(logs),
                    Command::perform(
                        async {
                            tokio::time::sleep(Duration::from_millis(1500)).await;
                        },
                        |_| Message::DockerCopyFeedbackReset,
                    ),
                ]);
            }

            Message::DockerCopyFeedbackReset => {
                self.state.docker_state.copy_feedback = false;
                Command::none()
            }

            Message::DockerLogsEditorAction(action) => {
                // Only allow selection and copy actions, not editing
                match &action {
                    text_editor::Action::Select(_) | 
                    text_editor::Action::SelectWord |
                    text_editor::Action::SelectLine |
                    text_editor::Action::Click(_) |
                    text_editor::Action::Drag(_) |
                    text_editor::Action::Scroll { .. } => {
                        self.docker_logs_content.perform(action);
                    }
                    _ => {} // Ignore edit actions
                }
                Command::none()
            }

            Message::DockerShowContainerInfo(container_id) => {
                self.state.docker_state.show_info = true;
                self.state.docker_state.info_loading = true;
                self.state.docker_state.stats_loading = true;
                
                let id = container_id.clone();
                let id2 = container_id.clone();
                let id3 = container_id.clone();
                
                return Command::batch(vec![
                    Command::perform(
                        async move {
                            crate::utils::docker::get_container_info(&id).await
                        },
                        move |result| Message::DockerContainerInfoLoaded(container_id, result),
                    ),
                    Command::perform(
                        async move {
                            crate::utils::docker::get_container_stats(&id2).await
                        },
                        move |result| Message::DockerStatsLoaded(id3, result),
                    ),
                ]);
            }

            Message::DockerContainerInfoLoaded(_container_id, result) => {
                self.state.docker_state.info_loading = false;
                match result {
                    Ok(info) => {
                        self.state.docker_state.container_info = Some(info);
                    }
                    Err(_e) => {
                        self.state.docker_state.container_info = None;
                    }
                }
                Command::none()
            }

            Message::DockerCopyEnvVar(key, value) => {
                let text = format!("{}={}", key, value);
                self.state.docker_state.copy_feedback = true;
                return Command::batch(vec![
                    iced::clipboard::write(text),
                    Command::perform(
                        async {
                            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                        },
                        |_| Message::DockerCopyFeedbackReset,
                    ),
                ]);
            }

            Message::DockerRefreshStats(container_id) => {
                self.state.docker_state.stats_loading = true;
                let id = container_id.clone();
                return Command::perform(
                    async move {
                        crate::utils::docker::get_container_stats(&id).await
                    },
                    move |result| Message::DockerStatsLoaded(container_id, result),
                );
            }

            Message::DockerStatsLoaded(_container_id, result) => {
                self.state.docker_state.stats_loading = false;
                match result {
                    Ok(stats) => {
                        self.state.docker_state.container_stats = Some(stats);
                    }
                    Err(_) => {
                        self.state.docker_state.container_stats = None;
                    }
                }
                Command::none()
            }

            Message::DockerAutoRefreshStats => {
                // Auto-refresh stats if showing info panel and not already loading
                if self.state.docker_state.show_info && !self.state.docker_state.stats_loading {
                    if let Some(ref id) = self.state.docker_state.selected_container_id {
                        // Check if container is running
                        let is_running = self.state.docker_state.containers
                            .iter()
                            .find(|c| c.id == *id)
                            .map(|c| c.status.contains("Up"))
                            .unwrap_or(false);
                        
                        if is_running {
                            let id_for_async = id.clone();
                            let id_for_result = id.clone();
                            self.state.docker_state.stats_loading = true;
                            return Command::perform(
                                async move {
                                    crate::utils::docker::get_container_stats(&id_for_async).await
                                },
                                move |result| Message::DockerStatsLoaded(id_for_result, result),
                            );
                        }
                    }
                }
                Command::none()
            }

            Message::DockerExecIntoContainer(container_id) => {
                if let Some(container) = self.state.docker_state.containers.iter().find(|c| c.id == container_id) {
                    crate::utils::docker::exec_into_container(&container_id, &container.name);
                }
                Command::none()
            }

            Message::DockerStopAll => {
                return Command::perform(
                    crate::utils::docker::stop_all_containers(),
                    |_result| Message::DockerRefresh,
                );
            }

            Message::DockerConfirmPrune(action) => {
                self.state.docker_state.confirm_action = Some(action);
                Command::none()
            }

            Message::DockerCancelConfirm => {
                self.state.docker_state.confirm_action = None;
                Command::none()
            }

            Message::DockerExecuteConfirmed => {
                if let Some(action) = self.state.docker_state.confirm_action.take() {
                    match action.as_str() {
                        "images" => {
                            return Command::perform(
                                crate::utils::docker::prune_images(),
                                |_result| Message::DockerRefresh,
                            );
                        }
                        "volumes" => {
                            return Command::perform(
                                crate::utils::docker::prune_volumes(),
                                |_result| Message::DockerRefresh,
                            );
                        }
                        "all" => {
                            return Command::perform(
                                crate::utils::docker::prune_all(),
                                |_result| Message::DockerRefresh,
                            );
                        }
                        "stop_all" => {
                            return Command::perform(
                                crate::utils::docker::stop_all_containers(),
                                |_result| Message::DockerRefresh,
                            );
                        }
                        _ => {}
                    }
                }
                Command::none()
            }

            Message::DockerAutoRefresh => {
                // Only refresh if on Docker tab and not already loading
                if self.state.current_tab == crate::model::Tab::Docker && !self.state.docker_state.loading {
                    return Command::perform(
                        crate::utils::docker::list_containers(),
                        Message::DockerContainersLoaded,
                    );
                }
                Command::none()
            }

            Message::DockerAutoRefreshLogs => {
                // Auto-refresh logs if a container is selected and not already loading
                if let Some(ref id) = self.state.docker_state.selected_container_id {
                    if !self.state.docker_state.logs_loading {
                        let id_for_async = id.clone();
                        let id_for_result = id.clone();
                        self.state.docker_state.logs_loading = true;
                        return Command::perform(
                            async move {
                                crate::utils::docker::get_container_logs(&id_for_async, 500).await
                            },
                            move |result| Message::DockerLogsLoaded(id_for_result, result),
                        );
                    }
                }
                Command::none()
            }

            // Database tab (placeholder)
            Message::DatabaseRefresh => {
                self.state.database_state.status =
                    "Database refresh not implemented yet".to_string();
                Command::none()
            }

            // Animation tick - also poll for command output
            Message::Tick(_) => {
                if self.state.projects_state.loading {
                    self.state.loading_rotation += 0.15;
                    if self.state.loading_rotation >= std::f32::consts::TAU {
                        self.state.loading_rotation = 0.0;
                    }
                }

                // Poll for command output
                if self.state.projects_state.terminal_output.is_running || COMMAND_RUNNER.is_running() {
                    self.state.loading_rotation += 0.15;
                    if self.state.loading_rotation >= std::f32::consts::TAU {
                        self.state.loading_rotation = 0.0;
                    }

                    // Get only NEW output lines (efficient - no full clone)
                    let new_lines = COMMAND_RUNNER.get_new_lines();
                    if !new_lines.is_empty() {
                        // Add new lines to terminal
                        for line in &new_lines {
                            self.state
                                .projects_state
                                .terminal_output
                                .add_line(line.text.clone(), line.is_error);
                        }
                        
                        // Update text editor content only when there's new content
                        let full_text = self.state.projects_state.terminal_output.as_text();
                        self.terminal_content = text_editor::Content::with_text(&full_text);
                        
                        // Auto-scroll to bottom
                        return scrollable::snap_to(
                            scrollable::Id::new("terminal_scroll"),
                            scrollable::RelativeOffset { x: 0.0, y: 1.0 },
                        );
                    }

                    // Check if command finished
                    if !COMMAND_RUNNER.is_running() && self.state.projects_state.terminal_output.is_running {
                        self.state.projects_state.terminal_output.is_running = false;
                        let exit_code = COMMAND_RUNNER.get_exit_code();
                        self.state.projects_state.terminal_output.exit_code = exit_code;

                        let status = if let Some(code) = exit_code {
                            if code == 0 {
                                "✓ Command completed successfully".to_string()
                            } else {
                                format!("✗ Command failed with exit code {}", code)
                            }
                        } else {
                            "✓ Command completed".to_string()
                        };
                        self.state
                            .projects_state
                            .terminal_output
                            .add_line(status, exit_code.map(|c| c != 0).unwrap_or(false));
                        
                        // Final update of text editor
                        let full_text = self.state.projects_state.terminal_output.as_text();
                        self.terminal_content = text_editor::Content::with_text(&full_text);
                    }
                }

                Command::none()
            }

            // Window close handling
            Message::CloseRequested => {
                if self.is_shutting_down {
                    return Command::none();
                }
                self.is_shutting_down = true;
                
                // Stop any running command
                COMMAND_RUNNER.stop();
                
                // Shutdown sbt servers in background and then close
                Command::perform(
                    async {
                        shutdown_all_sbt_servers();
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    },
                    |_| Message::ShutdownComplete,
                )
            }

            Message::ShutdownComplete => {
                window::close(window::Id::MAIN)
            }
        }
    }

    fn view(&self) -> iced::Element<'_, Message> {
        if self.is_shutting_down {
            return build_shutdown_view(self.theme_mode);
        }
        build_view(&self.state, self.theme_mode, &self.terminal_content, &self.docker_logs_content)
    }

    fn theme(&self) -> Theme {
        cosmic_theme(self.theme_mode)
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![
            // Listen for window close events
            event::listen_with(|event, _| {
                match event {
                    Event::Window(_, window::Event::CloseRequested) => {
                        Some(Message::CloseRequested)
                    }
                    _ => None,
                }
            }),
        ];

        // Poll when loading or command running
        if self.state.projects_state.loading
            || self.state.projects_state.terminal_output.is_running
            || COMMAND_RUNNER.is_running()
            || self.is_shutting_down
            || self.state.docker_state.loading
        {
            subscriptions.push(time::every(Duration::from_millis(50)).map(Message::Tick));
        }

        // Auto-refresh Docker containers every 3 seconds when on Docker tab
        if self.state.current_tab == crate::model::Tab::Docker && !self.is_shutting_down {
            subscriptions.push(time::every(Duration::from_secs(3)).map(|_| Message::DockerAutoRefresh));
            
            // Auto-refresh logs every 2 seconds if a container is selected
            if self.state.docker_state.selected_container_id.is_some() {
                subscriptions.push(time::every(Duration::from_secs(2)).map(|_| Message::DockerAutoRefreshLogs));
            }
            
            // Auto-refresh stats every 2 seconds if showing info panel
            if self.state.docker_state.show_info && self.state.docker_state.selected_container_id.is_some() {
                subscriptions.push(time::every(Duration::from_secs(2)).map(|_| Message::DockerAutoRefreshStats));
            }
        }

        Subscription::batch(subscriptions)
    }
}

