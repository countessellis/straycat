use std::{
  env::{self,consts::FAMILY},
  fmt,
  fs,
  time::Duration,
};
use url::Url;

use ellis_std::{
  collections::Config,
  net::{IpAddr,SocketAddr},
};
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
  pub udp:         bool,
  pub http:        bool,
  pub ws:          bool,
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
  pub telnet:      bool,
  pub no_stdin:    bool,
  pub disconnect:  i64,
  pub delay:       Option<Duration>,
  pub timeout:     Option<Duration>,
  pub verbose:     bool,
  pub pretty:      bool,
  pub raw:         bool,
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

    Target:                      {}
    URL:                         {}
    Port:                        {}
    IP Version:                  {}
    Source:                      {}
    Unix:                        {}
    Secure:                      {}
    Listen:                      {}
    UDP (instead of TCP):        {}
    HTTP/HTTPS:                  {}
    Websocket:                   {}
    Keep Open:                   {}
    Execute:                     {} {}
    Web Method:                  {}
    Web Head:                    {}
    Binary:                      {}
    Show Frames:                 {}
    CRLF:                        {}
    No STDIN:                    {}
    Disconnect on EOF:           {}
    Send/Receive Delay Interval: {}
    Connect/idle timeout:        {}
    Verbose:                     {}
    Pretty:                      {}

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
  self.udp,
  self.http,
  self.ws,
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
  match self.delay     { Some(ref delay) => format!("{:?}", delay), None => "None".to_string() },
  match self.timeout   { Some(ref timeout) => format!("{:?}", timeout), None => "None".to_string() },
  self.verbose,
  self.pretty,
  headers,
)
  }
}


impl StrayConfig {
  pub fn from_config(config: &Config) -> Result<Self,String> {
    log::info!("Building a config to catch a stray cat.");
    let raw_target: String = config.get("target");
    let http = {
      let http = config.get("stray_http").to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_HTTP);
      match raw_target.as_str() {
        t if t.starts_with("http://") || t.starts_with("https://") => true,
        _ => http,
      }
    };
    let ws = {
      let ws = config.get("stray_ws").to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_WS);
      match raw_target.as_str() {
        t if t.starts_with("ws://") || t.starts_with("wss://") => true,
        _ => ws,
      }
    };
    let secure = {
      let secure = Some(config.get("tls")).filter(|tls| !tls.is_empty()).or_else(|| Some(config.get("stray_secure")).filter(|s| !s.is_empty())).map(|s| s.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_SECURE)).unwrap_or(false);
      match raw_target.as_str() {
        t if t.starts_with("http://") || t.starts_with("ws://") => false,
        t if t.starts_with("https://") || t.starts_with("wss://") => true,
        _ => secure,
      }
    };
    let udp = {
      let udp = config.get("udp").to_lowercase().parse::<bool>().unwrap_or(false);
      udp || raw_target.starts_with("udp://")
    };
    if udp && (http || ws) {
      return Err("UDP mode (-u) cannot be combined with HTTP or WebSocket mode".to_string());
    }
    if udp && secure {
      return Err("TLS (--secure) is not supported with UDP mode (-u)".to_string());
    }
    let raw_target = raw_target.strip_prefix("udp://").unwrap_or(&raw_target).to_string();
    let unix = {
      let strip_unix = |s: &str| { s.strip_prefix("unix://") .or_else(|| s.strip_prefix("unix:")) .unwrap_or(s) .to_string() };
      let unix = config.get("stray_unix_socket");
      if !unix.is_empty() {
        Some(strip_unix(&unix))
      } else if raw_target.starts_with("unix:") {
        Some(strip_unix(&raw_target))
      } else {
        None
      }
    };
    let scheme = match (ws, secure) {
      (true, true) => "wss",
      (true, false) => "ws",
      (false, true) => "https",
      (false, false) => "http",
    };
    let normalized_url = if unix.is_some() && (raw_target.is_empty() || raw_target.starts_with("unix:")) {
      format!("{scheme}://localhost/")
    } else if !raw_target.is_empty() && !raw_target.contains("://") && (http||ws) {
      format!("{scheme}://{raw_target}")
    } else {
      raw_target.clone()
    };
    let raw: bool = {
      let pretty: String = config.get("stray_raw");
      pretty.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_RAW)
    };
    Ok(Self {
      target: {
        if unix.is_some() && (raw_target.is_empty() || raw_target.starts_with("unix:")) {
          "localhost".to_string()
        } else if normalized_url.contains("://") {
          match Url::parse(&normalized_url) {
            Ok(url) => url.host_str().map(|h| h.trim_matches(['[',']']).to_string()).unwrap_or_else(|| normalized_url.clone()),
            Err(_) => normalized_url.clone(),
          }
        } else {
          let host = match normalized_url.rsplit_once(':') {
            Some((host, port)) if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => host,
            _ => normalized_url.as_str(),
          };
          host.trim_matches(['[',']']).to_string()
        }
      },
      url: normalized_url.clone(),
      port: {
        if unix.is_some() && (raw_target.is_empty() || raw_target.starts_with("unix:")) {
          0
        } else if normalized_url.contains("://") {
          match Url::parse(&normalized_url) {
            Ok(url) => url.port_or_known_default().unwrap_or_else(|| {
              config.get("port").parse::<u16>().unwrap_or(0)
            }),
            Err(_) => config.get("port").parse::<u16>().unwrap_or(0),
          }
        } else if let Some((_, port)) = normalized_url.rsplit_once(':') && !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) {
          port.parse::<u16>().unwrap_or(0)
        } else {
          config.get("port").parse::<u16>().unwrap_or(0)
        }
      },
      ip_version: {
        let ip_version: String = config.get("stray_ip_version");
        ip_version.to_lowercase().parse::<u8>().unwrap_or(DEFAULT_STRAY_IP_VERSION)
      },
      source: {
        let addr: String = config.get("source_addr");
        let port: String = config.get("source_port");
        if let Ok(sock) = addr.parse::<SocketAddr>() {
          if port.is_empty() {
            Some(sock.to_string())
          } else {
            Some(match sock {
              SocketAddr::V6(v6) => format!("[{}]:{}",v6.ip(),port),
              SocketAddr::V4(v4) => format!("{}:{}",v4.ip(),port),
            })
          }
        } else {
          let addr = match addr.trim_matches(['[',']']).parse::<IpAddr>() {
            Ok(IpAddr::V6(v6)) => format!("[{v6}]"),
            Ok(IpAddr::V4(v4)) => v4.to_string(),
            Err(_) if addr.contains(':') && !addr.starts_with('[') => format!("[{addr}]"),
            Err(_) => addr,
          };
          match (addr.is_empty(), port.is_empty()) {
            (false, false) => Some(format!("{addr}:{port}")),
            (true, false)  => Some(format!("0.0.0.0:{port}")),
            (false, true)  => Some(format!("{addr}:0")),
            _              => None,
          }
        }
      },
      unix: unix,
      secure: secure,
      listen: {
        let listen: String = config.get("stray_listen");
        listen.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_LISTEN)
      },
      udp: udp,
      http: http,
      ws: ws,
      keep_open: {
        let keep_open: String = config.get("stray_keep_open");
        keep_open.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_KEEP_OPEN)
      },
      execute: {
        let mut execute: String = config.get("stray_exec");
        let command: String = config.get("stray_cmd");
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
        if raw { false } else {
          let show_frames: String = config.get("stray_ws_show_frames");
          show_frames.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_WS_SHOW_FRAMES)
        }
      },
      crlf: {
        if raw { false } else {
          let crlf: String = config.get("stray_crlf");
          crlf.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_CRLF)
        }
      },
      telnet: {
        if raw { false } else {
          let pretty: String = config.get("stray_telnet");
          pretty.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_TELNET)
        }
      },
      no_stdin: {
        let no_stdin: String = config.get("stray_no_stdin");
        no_stdin.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_NO_STDIN)
      },
      disconnect: {
        let disconnect: String = config.get("stray_disconnect");
        disconnect.to_lowercase().parse::<i64>().unwrap_or(DEFAULT_STRAY_DISCONNECT)
      },
      delay: {
        let delay: String = config.get("delay");
        Self::parse_duration(&delay)
      },
      timeout: {
        let timeout: String = config.get("timeout");
        Self::parse_duration(&timeout)
      },
      verbose: {
        let verbose: String = config.get("stray_verbose");
        verbose.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_VERBOSE)
      },
      pretty: {
        if raw { false } else {
          let pretty: String = config.get("stray_pretty");
          pretty.to_lowercase().parse::<bool>().unwrap_or(DEFAULT_STRAY_PRETTY)
        }
      },
      raw: raw,
    })
  }

  fn parse_duration(duration: &String) -> Option<Duration> {
    if duration.is_empty() { 
      None
    } else {
      let (duration, factor) = if let Some(n) = duration.strip_suffix("ms") {
        (n,0.001)
      } else if let Some(n) = duration.strip_suffix('s') {
        (n,1.0)
      } else if let Some(n) = duration.strip_suffix('m') {
        (n,60.0)
      } else {
        (duration.as_str(), 1.0)
      };
      duration.trim().parse::<f64>().ok().filter(|value| value.is_finite() && *value > 0.0).and_then(|value| Duration::try_from_secs_f64(value*factor).ok())
    } 
  }
}

