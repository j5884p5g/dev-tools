use crate::model::{Project, ProjectCommand, Tab};
use iced::widget::text_editor;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone)]
pub enum Message {
    // Tab navigation
    TabSelected(Tab),

    // Theme
    ToggleTheme,

    // Projects tab messages
    SelectProjectsDirectory,
    ProjectsDirectorySelected(Option<PathBuf>),
    ProjectsScanned(Result<Vec<Project>, String>),
    ProjectSelected(usize),
    ProjectSearchChanged(String),
    RefreshProjects,
    OpenProjectInTerminal(usize),
    OpenProjectInEditor(usize),

    // Command execution
    RunCommand(ProjectCommand),
    CommandOutput(Vec<String>, bool, Option<i32>), // (lines, has_error, exit_code)
    CommandFinished(Option<i32>), // exit code
    ClearTerminal,
    StopCommand,
    CopyTerminalOutput,
    CopyFeedbackReset,
    TerminalEditorAction(text_editor::Action),

    // Docker tab messages
    DockerRefresh,
    DockerContainersLoaded(Result<Vec<crate::model::DockerContainer>, String>),
    DockerContainerSelected(Option<String>),
    DockerContainerSearchChanged(String),
    DockerContainerStart(String),
    DockerContainerStop(String),
    DockerContainerRestart(String),
    DockerContainerDelete(String),
    DockerPruneImages,
    DockerPruneVolumes,
    DockerPruneAll,
    DockerLogsLoaded(String, Result<String, String>), // (container_id, result)
    DockerCommandFinished(Option<i32>), // exit code
    DockerAutoRefresh, // periodic container list refresh
    DockerAutoRefreshLogs, // periodic logs refresh
    DockerCopyLogs, // copy logs to clipboard
    DockerCopyFeedbackReset, // reset copy feedback
    DockerLogsEditorAction(iced::widget::text_editor::Action), // text editor action for logs
    DockerShowContainerInfo(String), // show container info
    DockerContainerInfoLoaded(String, Result<crate::utils::docker::ContainerInfo, String>), // container info loaded
    DockerCopyEnvVar(String, String), // copy env var (key, value)
    DockerRefreshStats(String), // refresh container stats
    DockerStatsLoaded(String, Result<(String, String, String), String>), // stats loaded (cpu, mem, net)
    DockerAutoRefreshStats, // auto-refresh stats
    DockerExecIntoContainer(String), // exec into container
    DockerStopAll, // stop all running containers
    DockerConfirmPrune(String), // confirm prune action (images/volumes/all)
    DockerCancelConfirm, // cancel confirmation
    DockerExecuteConfirmed, // execute confirmed action

    // Database tab messages (placeholders)
    DatabaseRefresh,

    // Animation tick
    Tick(Instant),

    // Window events
    CloseRequested,
    ShutdownComplete,
}
