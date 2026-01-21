use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

lazy_static::lazy_static! {
    /// Track projects that have started sbt servers
    static ref SBT_SERVER_PROJECTS: Mutex<HashSet<PathBuf>> = Mutex::new(HashSet::new());
}

/// Register a project that has started an sbt server
pub fn register_sbt_project(project_path: PathBuf) {
    if let Ok(mut projects) = SBT_SERVER_PROJECTS.lock() {
        projects.insert(project_path);
    }
}

/// Shutdown all sbt servers (runs in parallel with short timeout)
pub fn shutdown_all_sbt_servers() {
    let projects: Vec<PathBuf> = {
        if let Ok(mut projects) = SBT_SERVER_PROJECTS.lock() {
            let p = projects.iter().cloned().collect();
            projects.clear(); // Clear the set
            p
        } else {
            return;
        }
    };

    if projects.is_empty() {
        return;
    }

    // Spawn threads to shutdown each server in parallel
    let handles: Vec<_> = projects
        .into_iter()
        .map(|project_path| {
            thread::spawn(move || {
                // Use a timeout approach - spawn command and don't wait forever
                let _ = Command::new("sbt")
                    .args(["--client", "shutdown"])
                    .current_dir(&project_path)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                    .map(|mut child| {
                        // Wait up to 2 seconds for graceful shutdown
                        thread::sleep(Duration::from_secs(2));
                        let _ = child.kill();
                    });
            })
        })
        .collect();

    // Wait for all shutdown threads (they have their own timeout)
    for handle in handles {
        let _ = handle.join();
    }
}

/// Get count of active sbt server projects
pub fn active_sbt_server_count() -> usize {
    if let Ok(projects) = SBT_SERVER_PROJECTS.lock() {
        projects.len()
    } else {
        0
    }
}

