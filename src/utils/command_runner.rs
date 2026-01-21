use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// Output line with error flag
#[derive(Clone)]
pub struct OutputLine {
    pub text: String,
    pub is_error: bool,
}

/// Shared state for command execution
pub struct CommandRunner {
    output_lines: Arc<Mutex<Vec<OutputLine>>>,
    is_running: Arc<AtomicBool>,
    should_stop: Arc<AtomicBool>,
    exit_code: Arc<Mutex<Option<i32>>>,
    child_process: Arc<Mutex<Option<Child>>>,
    process_id: Arc<Mutex<Option<u32>>>,
    // Track how many lines have been read by the UI
    lines_read: AtomicUsize,
}

impl CommandRunner {
    pub fn new() -> Self {
        Self {
            output_lines: Arc::new(Mutex::new(Vec::with_capacity(1000))),
            is_running: Arc::new(AtomicBool::new(false)),
            should_stop: Arc::new(AtomicBool::new(false)),
            exit_code: Arc::new(Mutex::new(None)),
            child_process: Arc::new(Mutex::new(None)),
            process_id: Arc::new(Mutex::new(None)),
            lines_read: AtomicUsize::new(0),
        }
    }

    /// Start a command and stream output
    pub fn run(&self, working_dir: std::path::PathBuf, command: String, args: Vec<String>) -> Result<(), String> {
        // Stop any existing command first
        self.stop();
        
        // Clear previous state
        {
            let mut lines = self.output_lines.lock().unwrap();
            lines.clear();
        }
        {
            let mut code = self.exit_code.lock().unwrap();
            *code = None;
        }
        
        self.is_running.store(true, Ordering::SeqCst);
        self.should_stop.store(false, Ordering::SeqCst);
        self.lines_read.store(0, Ordering::SeqCst);

        // Spawn the process
        let mut child = Command::new(&command)
            .args(&args)
            .current_dir(&working_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start '{}': {}", command, e))?;

        let pid = child.id();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        // Store the child process and PID
        {
            let mut proc = self.child_process.lock().unwrap();
            *proc = Some(child);
        }
        {
            let mut pid_lock = self.process_id.lock().unwrap();
            *pid_lock = Some(pid);
        }

        let output_lines = self.output_lines.clone();
        let is_running = self.is_running.clone();
        let should_stop = self.should_stop.clone();
        let exit_code_arc = self.exit_code.clone();
        let child_process = self.child_process.clone();

        // Spawn a thread to read stdout
        let output_lines_stdout = output_lines.clone();
        let should_stop_stdout = should_stop.clone();
        let stdout_handle: Option<JoinHandle<()>> = stdout.map(|stdout| {
            thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    if should_stop_stdout.load(Ordering::SeqCst) {
                        break;
                    }
                    if let Ok(text) = line {
                        let mut lines = output_lines_stdout.lock().unwrap();
                        // Limit max lines to prevent unbounded growth
                        if lines.len() > 10000 {
                            lines.drain(0..1000);
                        }
                        lines.push(OutputLine { text, is_error: false });
                    }
                }
            })
        });

        // Spawn a thread to read stderr
        let output_lines_stderr = output_lines.clone();
        let should_stop_stderr = should_stop.clone();
        let stderr_handle: Option<JoinHandle<()>> = stderr.map(|stderr| {
            thread::spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    if should_stop_stderr.load(Ordering::SeqCst) {
                        break;
                    }
                    if let Ok(text) = line {
                        let mut lines = output_lines_stderr.lock().unwrap();
                        if lines.len() > 10000 {
                            lines.drain(0..1000);
                        }
                        lines.push(OutputLine { text, is_error: true });
                    }
                }
            })
        });

        // Spawn a thread to wait for the process to complete
        thread::spawn(move || {
            // Wait for the process and get exit code
            let code = {
                let mut proc = child_process.lock().unwrap();
                if let Some(ref mut child) = *proc {
                    child.wait().ok().and_then(|s| s.code())
                } else {
                    None
                }
            };

            // Wait for output threads to finish (with timeout)
            if let Some(h) = stdout_handle {
                let _ = h.join();
            }
            if let Some(h) = stderr_handle {
                let _ = h.join();
            }

            // Update exit code
            {
                let mut exit = exit_code_arc.lock().unwrap();
                *exit = code;
            }

            // Mark as not running
            is_running.store(false, Ordering::SeqCst);

            // Clear child process
            {
                let mut proc = child_process.lock().unwrap();
                *proc = None;
            }
        });

        Ok(())
    }

    /// Stop the running command
    pub fn stop(&self) {
        // Signal threads to stop
        self.should_stop.store(true, Ordering::SeqCst);

        // Kill only the direct child process (sbt client), not the server
        #[cfg(unix)]
        {
            if let Some(pid) = *self.process_id.lock().unwrap() {
                unsafe {
                    // Send SIGINT (Ctrl+C) to just this process
                    libc::kill(pid as i32, libc::SIGINT);
                }
                // Give it a moment to gracefully stop
                thread::sleep(std::time::Duration::from_millis(300));
            }
        }

        // Then try to kill the direct child process if still running
        {
            let mut proc = self.child_process.lock().unwrap();
            if let Some(ref mut child) = *proc {
                match child.try_wait() {
                    Ok(Some(_)) => {}
                    Ok(None) | Err(_) => {
                        let _ = child.kill();
                        let _ = child.wait(); // Reap the zombie
                    }
                }
            }
            *proc = None;
        }

        // Clear PID
        {
            let mut pid_lock = self.process_id.lock().unwrap();
            *pid_lock = None;
        }

        self.is_running.store(false, Ordering::SeqCst);
    }

    /// Get only NEW output lines since last call (efficient)
    pub fn get_new_lines(&self) -> Vec<OutputLine> {
        let lines = self.output_lines.lock().unwrap();
        let last_read = self.lines_read.load(Ordering::SeqCst);
        
        if lines.len() > last_read {
            let new_lines: Vec<OutputLine> = lines[last_read..].to_vec();
            self.lines_read.store(lines.len(), Ordering::SeqCst);
            new_lines
        } else {
            Vec::new()
        }
    }

    /// Check if command is still running
    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }

    /// Get exit code (None if still running or was killed)
    pub fn get_exit_code(&self) -> Option<i32> {
        *self.exit_code.lock().unwrap()
    }

    /// Clear all state
    pub fn clear(&self) {
        self.stop();
        {
            let mut lines = self.output_lines.lock().unwrap();
            lines.clear();
            lines.shrink_to(1000); // Free excess memory
        }
        {
            let mut code = self.exit_code.lock().unwrap();
            *code = None;
        }
        self.lines_read.store(0, Ordering::SeqCst);
    }

    /// Get total line count
    pub fn line_count(&self) -> usize {
        self.output_lines.lock().unwrap().len()
    }
}

impl Default for CommandRunner {
    fn default() -> Self {
        Self::new()
    }
}

// Global command runner instance
lazy_static::lazy_static! {
    pub static ref COMMAND_RUNNER: CommandRunner = CommandRunner::new();
}
