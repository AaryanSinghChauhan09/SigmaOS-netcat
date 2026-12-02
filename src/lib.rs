// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-netcat — Network diagnostics tool inspired by netcat.
//!
//! Provides TCP/UDP socket connections, port listening, and data transfer
//! capabilities for network troubleshooting and testing.

use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener as TokioTcpListener, TcpStream as TokioTcpStream};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Client,
    Server,
}

#[derive(Debug, Clone)]
pub struct NetcatConfig {
    pub mode: Mode,
    pub host: String,
    pub port: u16,
    pub verbose: bool,
}

impl Default for NetcatConfig {
    fn default() -> Self {
        Self {
            mode: Mode::Client,
            host: "127.0.0.1".into(),
            port: 8080,
            verbose: false,
        }
    }
}

pub struct SigmaOSNetcat {
    config: NetcatConfig,
}

impl SigmaOSNetcat {
    pub fn new(config: NetcatConfig) -> Self {
        Self { config }
    }

    pub fn with_default_config() -> Self {
        Self::new(NetcatConfig::default())
    }

    pub async fn listen(&self) -> Result<String, String> {
        let addr = format!("{}:{}", self.config.host, self.config.port);
        let _listener = TokioTcpListener::bind(&addr)
            .await
            .map_err(|e| format!("Failed to bind: {}", e))?;

        if self.config.verbose {
            println!("[netcat] Listening on {}", addr);
        }

        Ok(addr)
    }

    pub async fn connect(&self) -> Result<String, String> {
        let addr: SocketAddr = format!("{}:{}", self.config.host, self.config.port)
            .parse()
            .map_err(|e| format!("Invalid address: {}", e))?;

        let _stream = TokioTcpStream::connect(addr)
            .await
            .map_err(|e| format!("Failed to connect: {}", e))?;

        if self.config.verbose {
            println!("[netcat] Connected to {}", addr);
        }

        Ok(addr.to_string())
    }

    pub async fn transfer_data<R, W>(&self, mut reader: R, mut writer: W) -> std::io::Result<u64>
    where
        R: tokio::io::AsyncRead + Unpin,
        W: tokio::io::AsyncWrite + Unpin,
    {
        let mut buf = [0u8; 8192];
        let mut total = 0;

        loop {
            let n = reader.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n]).await?;
            total += n as u64;
        }

        Ok(total)
    }

    pub fn status_line(&self) -> String {
        format!(
            "netcat: mode={:?}, host={}, port={}",
            self.config.mode, self.config.host, self.config.port
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = NetcatConfig::default();
        assert_eq!(config.mode, Mode::Client);
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 8080);
    }

    #[test]
    fn test_status_line() {
        let nc = SigmaOSNetcat::with_default_config();
        let line = nc.status_line();
        assert!(line.contains("netcat"));
    }
}
