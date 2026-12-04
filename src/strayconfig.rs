use std::{
  env::{self,consts::FAMILY},
  fmt,
  fs
};
use url::Url;

use crate::collections::Config;

use crate::defaults::*;

///////////// StrayWebSocketConfig

#[derive(Debug,Clone)]
pub struct StrayConfig {
  pub target:      String,
  pub url:         String,
  pub port:        u16,
  pub ip_version:  u8,
  pub source:      Option<String>,
  pub unix:        Option<String>,
  pub secure:      bool,
  pub listen:      bool,
  pub keep_open:   bool,
  pub execute:     Option<String>,
  pub exec_args:   Option<String>,
  pub web_method:  String,
  pub web_head:    bool,
  pub headers:     Vec<(String, String)>,
  pub data:        Vec<u8>,
  pub binary:      bool,
  pub show_frames: bool,
  pub crlf:        bool,
  pub no_stdin:    bool,
  pub disconnect:  i64,
  pub verbose:     bool,
  pub pretty:      bool,
}

impl fmt::Display for StrayConfig {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let header_width: usize = self.headers.iter().map(|(h,_)| h.len()).max().unwrap_or(0) + 5;
    let headers: String = self.headers.iter().map(|(header,value)| { let header = format!("{}:",header); format!("{:<width$} {}",header,value, width=header_width) }).collect::<Vec<String>>().join("\n");
    write!(f,
"
  -----------------------------------
            Stray Config 
  -----------------------------------

    Target:            {}
    URL:               {}
    Port:              {}
    IP Version:        {}
    Source:            {}
    Unix:              {}
    Secure:            {}
    Listen:            {}
    Keep Open:         {}
    Execute:           {} {}
    Web Method:        {}
    Web Head:          {}
    Binary:            {}
    Show Frames:       {}
    CRLF:              {}
    No STDIN:          {}
    Disconnect on EOF: {}
    Verbose:           {}
    Pretty:            {}

    Headers:

{}

  -----------------------------------

",
  self.target,
  self.url,
  self.port,
  self.ip_version,
  match self.source    { Some(ref source)  => source.as_str(),  None => "Default" },
  match self.unix      { Some(ref unix)    => unix.as_str(),    None => "None" },
  self.secure,
  self.listen,
  self.keep_open,
  match self.execute   { Some(ref execute) => execute.as_str(), None => "None" },
  match self.exec_args { Some(ref exec_args) => exec_args.as_str(), None => "None" },
  self.web_method,
  self.web_head,
  self.binary,
  self.show_frames,
  self.crlf,
  self.no_stdin,
  self.disconnect,
  self.verbose,
  self.pretty,
  headers,
)
  }
}


impl StrayConfig {
  pub fn from_config(config: &Config) -> Result<Self,String> {
    log::info!("Building a config to catch a stray cat.");
    Ok(Self {
      target: {
        let target = config.get("target");
        if target.contains("://") {
          match Url::parse(&target) {
            Ok(url) => url.host_str().ok_or(target.clone()).map_or_else(|_| target.clone(), |target| target.trim_matches(['[', ']']).to_string()),
            Err(_)  => target,
          }
        } else {
          let host = match target.rsplit_once(':') {
            Some((host,port)) if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => host,
            _ => target.as_str(),
          };
          host.trim_matches(['[', ']']).to_string()
        }
      },
      url: config.get("target"),
      port: {
        match config.get("target").as_str() {
          target if let Some((_,port)) = target.rsplit_once(':') && !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => {
            port.parse::<u16>().unwrap_or(0)
          },
          target if target.starts_with("http://")|target.starts_with("ws://") => 80,
          target if target.starts_with("https://")|target.starts_with("wss://") => 443,
          _ => {
            let port: String = config.get("port");
            port.parse::<u16>().unwrap_or(0)
          },
        }
      },
      ip_version: {
        let ip_version: String = config.get("stray_ip_version");
        ip_version.to_lowercase().parse::<u8>().unwrap_or(DEFAULT_STRAY_IP_VERSION)
      },
      source: {
        let mut addr: String = config.get("source_addr");
        let port: String = config.get("source_port");
        if addr.contains("::") { addr = format!("[{}]",addr); }
        match (addr.is_empty(),port.is_empty()) {
          (false,false) => Some(format!("{}:{}",addr,port)),
          (true,false) => Some(format!("0.0.0.0:{}",port)),
          (false,true) => Some(format!("{}:0",addr)),
          _            => None,
        }
      },
      unix: {
        let unix: String = config.get("stray_unix_socket");
        if !unix.is_empty() {
          Some(unix)
        } else {
          let target: String = config.get("target");
          if target.starts_with("unix://") { Some(target) } else { None }
        }
      },
      secure: {
        let secure = Some(config.get("tls")).filter(|tls| !tls.is_empty())
          .or_else(|| Some(config.get("secure")).filter(|secure| !secure.is_empty()))
          .map(|secure| secure.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_SECURE)).unwrap_or(false);
        match config.get("target").as_str() {
          target if target.starts_with("http://")|target.starts_with("ws://") => false,
          target if target.starts_with("https://")|target.starts_with("wss://") => true,
          _ => {
            secure
          },
        }
      },
      listen: {
        let listen: String = config.get("stray_listen");
        listen.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_LISTEN)
      },
      keep_open: {
        let keep_open: String = config.get("stray_keep_open");
        keep_open.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_KEEP_OPEN)
      },
      execute: {
        let mut execute: String = config.get("stray_exec");
        let command: String = config.get("stray_cmd");
        log::debug!("stray_exec: '{}', stray_cmd: '{}'",execute,command);
        if !execute.is_empty() {
          if let Some(idx) = execute.find(' ') {
            execute.truncate(idx);
          }
          Some(execute)
        } else if !command.is_empty() {
          {
            #[cfg(unix)]
            {
              log::debug!("Finding shell based on {} family.",FAMILY);
              let shell: String = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
              if !shell.is_empty() {
                Some(shell)
              } else { None }
            }
            #[cfg(windows)]
            {
              log::debug!("Finding shell based on {} family.",FAMILY);
              let shell: String = env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".to_string());
              let exe_name = Path::new(&shell).file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
              match exe_name.as_str() {
                "cmd.exe"|"cmd"|"pwsh.exe" | "pwsh" | "powershell.exe" | "powershell"|"bash.exe" | "sh.exe" | "zsh.exe" => Some(shell),
                _ => Some("cmd.exe".to_string()),
              }
            }
            #[cfg(not(any(unix,windows)))]
            {
              log::warn!("Command execution not supported on {}, ignoring.",FAMILY);
              None
            }
          }
        } else { None }
      },
      exec_args: {  
        let execute: String = config.get("stray_exec");
        let command: String = config.get("stray_cmd");
        log::debug!("stray_exec: '{}', stray_cmd: '{}'",execute,command);
        if !execute.is_empty() {
          None
        } else if !command.is_empty() { 
          {
            #[cfg(unix)]
            {
              let shell: String = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
              if !shell.is_empty() {
                Some(format!("-c {}",command))
              } else { None }
            }
            #[cfg(windows)]
            {
              let shell: String = env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".to_string());
              let exe_name = Path::new(&shell).file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
              match exe_name.as_str() {
                "cmd.exe"|"cmd" => Some(format!("/c {}",command)),
                "pwsh.exe" | "pwsh" | "powershell.exe" | "powershell" => Some(format!("-NoProfile -Command {}",command)),
                "bash.exe" | "sh.exe" | "zsh.exe" => Some(format!("-c {}",command)),
                _ => Some(format!("/c {}",command)),
              }
            }
            #[cfg(not(any(unix, windows)))]
            {
              None
            }
          }
        } else { None }
      },
      web_method: {
        let web_method: String = config.get("request");
        if web_method.is_empty() { DEFAULT_STRAY_WEB_METHOD.to_string() } else { web_method }
      },
      web_head: {
        let web_head: String = config.get("stray_web_head");
        web_head.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_WEB_HEAD)
      },
      headers: Vec::new(),
      data: {
        let data: String = config.get("data");
        if data.starts_with("@") {
          if let Some(data) = data.strip_prefix("@") {
            match fs::exists(&data) {
              Ok(true) => match fs::read(&data) {
                Ok(data) => data,
                Err(err) => return Err(format!("--data: Error when reading file: {}",err)),
              },
              Ok(false) => return Err(format!("--data: File {} not found",data)),
              Err(err) => return Err(format!("--data: Error when reading file: {}",err)),
            }
          } else { return Err(format!("--data: Error when parsing data")) }
        } else {
          data.into_bytes()
        }
      },
      binary: {
        let binary: String = config.get("stray_ws_binary");
        binary.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_WS_BINARY)
      },
      show_frames: {
        let show_frames: String = config.get("stray_ws_show_frames");
        show_frames.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_WS_SHOW_FRAMES)
      },
      crlf: {
        let crlf: String = config.get("stray_crlf");
        crlf.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_CRLF)
      },
      no_stdin: {
        let no_stdin: String = config.get("stray_no_stdin");
        no_stdin.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_NO_STDIN)
      },
      disconnect: {
        let disconnect: String = config.get("stray_disconnect");
        disconnect.to_lowercase().parse::<i64>().unwrap_or(DEFAULT_STRAY_DISCONNECT)
      },
      verbose: {
        let verbose: String = config.get("stray_verbose");
        verbose.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_VERBOSE)
      },
      pretty: {
        let pretty: String = config.get("pretty");
        pretty.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_PRETTY)
      },
    })
  }
}

