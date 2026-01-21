use crate::model::DockerContainer;
use std::process::Command;
use std::str;

/// List all Docker containers
pub async fn list_containers() -> Result<Vec<DockerContainer>, String> {
    tokio::task::spawn_blocking(|| {
        let output = Command::new("docker")
            .args(&["ps", "-a", "--format", "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.Status}}\t{{.CreatedAt}}\t{{.Ports}}\t{{.Size}}"])
            .output()
            .map_err(|e| format!("Failed to execute docker ps: {}", e))?;

        if !output.status.success() {
            let error = str::from_utf8(&output.stderr)
                .unwrap_or("Unknown error")
                .to_string();
            return Err(format!("Docker command failed: {}", error));
        }

        let stdout = str::from_utf8(&output.stdout)
            .map_err(|e| format!("Invalid UTF-8 in docker output: {}", e))?;

        let mut containers = Vec::new();
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 5 {
                containers.push(DockerContainer {
                    id: parts[0].to_string(),
                    name: parts[1].to_string(),
                    image: parts[2].to_string(),
                    status: parts[3].to_string(),
                    created: parts[4].to_string(),
                    ports: parts.get(5).unwrap_or(&"").to_string(),
                    size: parts.get(6).unwrap_or(&"").to_string(),
                });
            }
        }

        // Sort by name
        containers.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(containers)
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Start a Docker container
pub async fn start_container(container_id: &str) -> Result<(), String> {
    tokio::task::spawn_blocking({
        let id = container_id.to_string();
        move || {
            let output = Command::new("docker")
                .args(&["start", &id])
                .output()
                .map_err(|e| format!("Failed to execute docker start: {}", e))?;

            if !output.status.success() {
                let error = str::from_utf8(&output.stderr)
                    .unwrap_or("Unknown error")
                    .to_string();
                return Err(format!("Docker start failed: {}", error));
            }

            Ok(())
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Stop a Docker container
pub async fn stop_container(container_id: &str) -> Result<(), String> {
    tokio::task::spawn_blocking({
        let id = container_id.to_string();
        move || {
            let output = Command::new("docker")
                .args(&["stop", &id])
                .output()
                .map_err(|e| format!("Failed to execute docker stop: {}", e))?;

            if !output.status.success() {
                let error = str::from_utf8(&output.stderr)
                    .unwrap_or("Unknown error")
                    .to_string();
                return Err(format!("Docker stop failed: {}", error));
            }

            Ok(())
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Restart a Docker container
pub async fn restart_container(container_id: &str) -> Result<(), String> {
    tokio::task::spawn_blocking({
        let id = container_id.to_string();
        move || {
            let output = Command::new("docker")
                .args(&["restart", &id])
                .output()
                .map_err(|e| format!("Failed to execute docker restart: {}", e))?;

            if !output.status.success() {
                let error = str::from_utf8(&output.stderr)
                    .unwrap_or("Unknown error")
                    .to_string();
                return Err(format!("Docker restart failed: {}", error));
            }

            Ok(())
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Delete a Docker container
pub async fn delete_container(container_id: &str) -> Result<(), String> {
    tokio::task::spawn_blocking({
        let id = container_id.to_string();
        move || {
            let output = Command::new("docker")
                .args(&["rm", "-f", &id])
                .output()
                .map_err(|e| format!("Failed to execute docker rm: {}", e))?;

            if !output.status.success() {
                let error = str::from_utf8(&output.stderr)
                    .unwrap_or("Unknown error")
                    .to_string();
                return Err(format!("Docker rm failed: {}", error));
            }

            Ok(())
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Prune Docker images
pub async fn prune_images() -> Result<String, String> {
    tokio::task::spawn_blocking(|| {
        let output = Command::new("docker")
            .args(&["image", "prune", "-f"])
            .output()
            .map_err(|e| format!("Failed to execute docker image prune: {}", e))?;

        let stdout = str::from_utf8(&output.stdout)
            .unwrap_or("")
            .to_string();
        let stderr = str::from_utf8(&output.stderr)
            .unwrap_or("")
            .to_string();

        if !output.status.success() {
            return Err(format!("Docker image prune failed: {}", stderr));
        }

        Ok(stdout + &stderr)
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Prune Docker volumes
pub async fn prune_volumes() -> Result<String, String> {
    tokio::task::spawn_blocking(|| {
        let output = Command::new("docker")
            .args(&["volume", "prune", "-f"])
            .output()
            .map_err(|e| format!("Failed to execute docker volume prune: {}", e))?;

        let stdout = str::from_utf8(&output.stdout)
            .unwrap_or("")
            .to_string();
        let stderr = str::from_utf8(&output.stderr)
            .unwrap_or("")
            .to_string();

        if !output.status.success() {
            return Err(format!("Docker volume prune failed: {}", stderr));
        }

        Ok(stdout + &stderr)
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Prune all Docker resources
pub async fn prune_all() -> Result<String, String> {
    tokio::task::spawn_blocking(|| {
        let output = Command::new("docker")
            .args(&["system", "prune", "-a", "-f", "--volumes"])
            .output()
            .map_err(|e| format!("Failed to execute docker system prune: {}", e))?;

        let stdout = str::from_utf8(&output.stdout)
            .unwrap_or("")
            .to_string();
        let stderr = str::from_utf8(&output.stderr)
            .unwrap_or("")
            .to_string();

        if !output.status.success() {
            return Err(format!("Docker system prune failed: {}", stderr));
        }

        Ok(stdout + &stderr)
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Get container logs (chronological order)
pub async fn get_container_logs(container_id: &str, tail: usize) -> Result<String, String> {
    tokio::task::spawn_blocking({
        let id = container_id.to_string();
        move || {
            let output = Command::new("docker")
                .args(&["logs", "--tail", &tail.to_string(), &id])
                .output()
                .map_err(|e| format!("Failed to execute docker logs: {}", e))?;

            // Combine stdout and stderr (docker logs outputs to both)
            let stdout = str::from_utf8(&output.stdout).unwrap_or("");
            let stderr = str::from_utf8(&output.stderr).unwrap_or("");
            
            let combined = if stderr.is_empty() {
                stdout.to_string()
            } else if stdout.is_empty() {
                stderr.to_string()
            } else {
                format!("{}\n{}", stdout, stderr)
            };

            Ok(combined)
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}


/// Stop all running containers
pub async fn stop_all_containers() -> Result<String, String> {
    tokio::task::spawn_blocking(|| {
        // First get all running container IDs
        let ps_output = Command::new("docker")
            .args(&["ps", "-q"])
            .output()
            .map_err(|e| format!("Failed to list containers: {}", e))?;

        let container_ids = str::from_utf8(&ps_output.stdout)
            .unwrap_or("")
            .trim()
            .to_string();

        if container_ids.is_empty() {
            return Ok("No running containers to stop".to_string());
        }

        let ids: Vec<&str> = container_ids.lines().collect();
        let count = ids.len();

        // Stop all containers
        let mut args = vec!["stop"];
        args.extend(ids);

        let output = Command::new("docker")
            .args(&args)
            .output()
            .map_err(|e| format!("Failed to stop containers: {}", e))?;

        if !output.status.success() {
            let error = str::from_utf8(&output.stderr)
                .unwrap_or("Unknown error")
                .to_string();
            return Err(format!("Docker stop failed: {}", error));
        }

        Ok(format!("Stopped {} container(s)", count))
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Open terminal and exec into container
pub fn exec_into_container(container_id: &str, _container_name: &str) {
    let id = container_id.to_string();
    
    #[cfg(target_os = "linux")]
    {
        // Try gnome-terminal first (most common), then others
        let result = Command::new("gnome-terminal")
            .args(&["--", "docker", "exec", "-it", &id, "sh"])
            .spawn();
        
        if result.is_err() {
            let _ = Command::new("x-terminal-emulator")
                .args(&["-e", &format!("docker exec -it {} sh", id)])
                .spawn()
                .or_else(|_| {
                    Command::new("xterm")
                        .args(&["-e", &format!("docker exec -it {} sh", id)])
                        .spawn()
                })
                .or_else(|_| {
                    Command::new("konsole")
                        .args(&["-e", "docker", "exec", "-it", &id, "sh"])
                        .spawn()
                });
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "tell application \"Terminal\" to do script \"docker exec -it {} sh\"",
            id
        );
        let _ = Command::new("osascript")
            .args(&["-e", &script])
            .spawn();
    }
}

/// Container detailed info
#[derive(Debug, Clone, Default)]
pub struct ContainerInfo {
    pub env_vars: Vec<(String, String)>,
    pub mounts: Vec<(String, String, String)>, // (type, source, destination)
    pub networks: Vec<(String, String)>, // (network_name, ip_address)
    pub labels: Vec<(String, String)>,
    pub restart_policy: String,
    pub entrypoint: String,
    pub cmd: String,
    pub working_dir: String,
    pub user: String,
}

/// Get comprehensive container info
pub async fn get_container_info(container_id: &str) -> Result<ContainerInfo, String> {
    tokio::task::spawn_blocking({
        let id = container_id.to_string();
        move || {
            // Get JSON output for parsing
            let output = Command::new("docker")
                .args(&["inspect", &id])
                .output()
                .map_err(|e| format!("Failed to execute docker inspect: {}", e))?;

            if !output.status.success() {
                let error = str::from_utf8(&output.stderr)
                    .unwrap_or("Unknown error")
                    .to_string();
                return Err(format!("Docker inspect failed: {}", error));
            }

            let json_str = str::from_utf8(&output.stdout).unwrap_or("[]");
            let json: serde_json::Value = serde_json::from_str(json_str)
                .map_err(|e| format!("Failed to parse JSON: {}", e))?;

            let container = json.get(0).ok_or("No container data")?;
            let config = container.get("Config").unwrap_or(&serde_json::Value::Null);
            let host_config = container.get("HostConfig").unwrap_or(&serde_json::Value::Null);
            let network_settings = container.get("NetworkSettings").unwrap_or(&serde_json::Value::Null);

            // Parse environment variables
            let env_vars: Vec<(String, String)> = config
                .get("Env")
                .and_then(|e| e.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str())
                        .filter_map(|s| {
                            let parts: Vec<&str> = s.splitn(2, '=').collect();
                            if parts.len() == 2 {
                                Some((parts[0].to_string(), parts[1].to_string()))
                            } else {
                                None
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();

            // Parse mounts
            let mounts: Vec<(String, String, String)> = container
                .get("Mounts")
                .and_then(|m| m.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| {
                            let mount_type = m.get("Type").and_then(|t| t.as_str()).unwrap_or("unknown");
                            let source = m.get("Source").and_then(|s| s.as_str()).unwrap_or("");
                            let dest = m.get("Destination").and_then(|d| d.as_str()).unwrap_or("");
                            if !dest.is_empty() {
                                Some((mount_type.to_string(), source.to_string(), dest.to_string()))
                            } else {
                                None
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();

            // Parse networks
            let networks: Vec<(String, String)> = network_settings
                .get("Networks")
                .and_then(|n| n.as_object())
                .map(|obj| {
                    obj.iter()
                        .map(|(name, info)| {
                            let ip = info.get("IPAddress").and_then(|i| i.as_str()).unwrap_or("");
                            (name.clone(), ip.to_string())
                        })
                        .collect()
                })
                .unwrap_or_default();

            // Parse labels
            let labels: Vec<(String, String)> = config
                .get("Labels")
                .and_then(|l| l.as_object())
                .map(|obj| {
                    obj.iter()
                        .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                        .collect()
                })
                .unwrap_or_default();

            // Other info
            let restart_policy = host_config
                .get("RestartPolicy")
                .and_then(|r| r.get("Name"))
                .and_then(|n| n.as_str())
                .unwrap_or("no")
                .to_string();

            let entrypoint = config
                .get("Entrypoint")
                .and_then(|e| e.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(" "))
                .unwrap_or_default();

            let cmd = config
                .get("Cmd")
                .and_then(|c| c.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(" "))
                .unwrap_or_default();

            let working_dir = config
                .get("WorkingDir")
                .and_then(|w| w.as_str())
                .unwrap_or("")
                .to_string();

            let user = config
                .get("User")
                .and_then(|u| u.as_str())
                .unwrap_or("")
                .to_string();

            Ok(ContainerInfo {
                env_vars,
                mounts,
                networks,
                labels,
                restart_policy,
                entrypoint,
                cmd,
                working_dir,
                user,
            })
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

/// Get container stats (CPU, memory)
pub async fn get_container_stats(container_id: &str) -> Result<(String, String, String), String> {
    tokio::task::spawn_blocking({
        let id = container_id.to_string();
        move || {
            let output = Command::new("docker")
                .args(&["stats", "--no-stream", "--format", "{{.CPUPerc}}|{{.MemUsage}}|{{.NetIO}}", &id])
                .output()
                .map_err(|e| format!("Failed to get stats: {}", e))?;

            if !output.status.success() {
                return Err("Container not running".to_string());
            }

            let stats_str = str::from_utf8(&output.stdout).unwrap_or("").trim();
            let parts: Vec<&str> = stats_str.split('|').collect();
            
            Ok((
                parts.get(0).unwrap_or(&"--").to_string(),
                parts.get(1).unwrap_or(&"--").to_string(),
                parts.get(2).unwrap_or(&"--").to_string(),
            ))
        }
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

