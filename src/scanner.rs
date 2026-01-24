use anyhow::Result;
use std::collections::HashSet;
use std::net::{TcpListener, SocketAddr};
use std::process::Command;
use regex::Regex;

pub struct PortScanner;

impl PortScanner {
    pub fn new() -> Self {
        Self
    }

    pub async fn scan_used_ports(&self) -> Result<Vec<u16>> {
        let mut used_ports = HashSet::new();

        // Scan system ports
        if let Ok(system_ports) = self.scan_system_ports().await {
            used_ports.extend(system_ports);
        }

        // Scan Docker ports
        if let Ok(docker_ports) = self.scan_docker_ports().await {
            used_ports.extend(docker_ports);
        }

        Ok(used_ports.into_iter().collect())
    }

    async fn scan_system_ports(&self) -> Result<Vec<u16>> {
        let mut ports = Vec::new();

        #[cfg(target_os = "windows")]
        {
            let output = Command::new("netstat")
                .args(["-an", "-p", "tcp"])
                .output()?;

            let stdout = String::from_utf8_lossy(&output.stdout);
            let re = Regex::new(r"TCP\s+(?:\d+\.\d+\.\d+\.\d+|::|\[::\]):(\d+)\s+.*LISTENING")?;

            for cap in re.captures_iter(&stdout) {
                if let Ok(port) = cap[1].parse::<u16>() {
                    ports.push(port);
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            let output = Command::new("ss")
                .args(["-tuln"])
                .output()?;

            let stdout = String::from_utf8_lossy(&output.stdout);
            let re = Regex::new(r"LISTEN\s+\d+\s+\d+\s+(?:\*|0\.0\.0\.0|::|\[::\]):(\d+)")?;

            for cap in re.captures_iter(&stdout) {
                if let Ok(port) = cap[1].parse::<u16>() {
                    ports.push(port);
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            let output = Command::new("lsof")
                .args(["-i", "-P", "-n"])
                .output()?;

            let stdout = String::from_utf8_lossy(&output.stdout);
            let re = Regex::new(r"\*:(\d+)\s+\(LISTEN\)")?;

            for cap in re.captures_iter(&stdout) {
                if let Ok(port) = cap[1].parse::<u16>() {
                    ports.push(port);
                }
            }
        }

        Ok(ports)
    }

    async fn scan_docker_ports(&self) -> Result<Vec<u16>> {
        let mut ports = Vec::new();

        let output = Command::new("docker")
            .args(["ps", "--format", "{{.Ports}}"])
            .output();

        if let Ok(output) = output {
            let stdout = String::from_utf8_lossy(&output.stdout);
            
            // Match patterns like "0.0.0.0:3000->3000/tcp" or ":::3000->3000/tcp"
            let re = Regex::new(r"(?:0\.0\.0\.0|:::)(\d+)->")?;

            for line in stdout.lines() {
                for cap in re.captures_iter(line) {
                    if let Ok(port) = cap[1].parse::<u16>() {
                        ports.push(port);
                    }
                }
            }
        }

        Ok(ports)
    }

    pub fn is_port_available(&self, port: u16) -> bool {
        TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], port))).is_ok()
    }

    pub async fn get_port_info(&self, port: u16) -> Result<Option<PortInfo>> {
        // Try to get process information for the port
        #[cfg(target_os = "windows")]
        {
            let output = Command::new("netstat")
                .args(["-ano", "-p", "tcp"])
                .output()?;

            let stdout = String::from_utf8_lossy(&output.stdout);
            let re = Regex::new(&format!(r"TCP\s+(?:\d+\.\d+\.\d+\.\d+|::|\[::\]):{}\s+.*LISTENING\s+(\d+)", port))?;

            if let Some(cap) = re.captures(&stdout) {
                if let Ok(pid) = cap[1].parse::<u32>() {
                    let process_name = self.get_process_name(pid).unwrap_or_else(|| "unknown".to_string());
                    return Ok(Some(PortInfo {
                        port,
                        pid: Some(pid),
                        process_name: Some(process_name),
                        protocol: "tcp".to_string(),
                    }));
                }
            }
        }

        Ok(None)
    }

    #[cfg(target_os = "windows")]
    fn get_process_name(&self, pid: u32) -> Option<String> {
        let output = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/FO", "CSV", "/NH"])
            .output()
            .ok()?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let parts: Vec<&str> = stdout.trim().split(',').collect();
        if parts.len() > 0 {
            Some(parts[0].trim_matches('"').to_string())
        } else {
            None
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn get_process_name(&self, _pid: u32) -> Option<String> {
        None // Implement for other platforms as needed
    }
}

#[derive(Debug, Clone)]
pub struct PortInfo {
    pub port: u16,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
    pub protocol: String,
}

impl std::fmt::Display for PortInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (&self.pid, &self.process_name) {
            (Some(pid), Some(name)) => write!(f, "Port {} ({}) - PID {} ({})", self.port, self.protocol, pid, name),
            (Some(pid), None) => write!(f, "Port {} ({}) - PID {}", self.port, self.protocol, pid),
            _ => write!(f, "Port {} ({})", self.port, self.protocol),
        }
    }
}