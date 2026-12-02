// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-netcat CLI

use sigmaos_netcat::{Mode, NetcatConfig, SigmaOSNetcat};
use std::env;
use std::process::exit;

fn usage() -> ! {
    eprintln!("sigmaos-netcat — SigmaOS network diagnostics tool");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  sigmaos-netcat listen <port>          Listen on port");
    eprintln!("  sigmaos-netcat connect <host> <port>  Connect to host:port");
    eprintln!("  sigmaos-netcat status");
    exit(2);
}

fn main() {
    env_logger::init();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let cmd = args[0].as_str();
    let rest = &args[1..];

    let rt = tokio::runtime::Runtime::new().unwrap();

    let result: Result<(), String> = rt.block_on(async {
        match cmd {
            "listen" => {
                if rest.is_empty() {
                    return Err("Usage: listen <port>".into());
                }
                let port: u16 = rest[0]
                    .parse()
                    .map_err(|e| format!("Invalid port: {}", e))?;

                let config = NetcatConfig {
                    mode: Mode::Server,
                    host: "0.0.0.0".into(),
                    port,
                    verbose: true,
                };
                let nc = SigmaOSNetcat::new(config);
                let addr = nc.listen().await?;
                println!("Listening on {}", addr);
                Ok(())
            }
            "connect" => {
                if rest.len() < 2 {
                    return Err("Usage: connect <host> <port>".into());
                }
                let host = rest[0].clone();
                let port: u16 = rest[1]
                    .parse()
                    .map_err(|e| format!("Invalid port: {}", e))?;

                let config = NetcatConfig {
                    mode: Mode::Client,
                    host,
                    port,
                    verbose: true,
                };
                let nc = SigmaOSNetcat::new(config);
                let addr = nc.connect().await?;
                println!("Connected to {}", addr);
                Ok(())
            }
            "status" => {
                let nc = SigmaOSNetcat::with_default_config();
                println!("{}", nc.status_line());
                Ok(())
            }
            _ => usage(),
        }
    });

    if let Err(e) = result {
        eprintln!("sigmaos-netcat: {}", e);
        exit(1);
    }
}
