use crossbeam_channel::{unbounded,TryRecvError};
use std::{
  io::{self,BufRead,ErrorKind,Read,Write},
  thread,
  time::{Duration,Instant},
};
use tungstenite::{
  accept_hdr_with_config,
  client::{client_with_config,IntoClientRequest},
  handshake::server::{Request,Response},
  http::header::{HeaderName, HeaderValue},
  error::ProtocolError,
  Error as WsError,
  Message,
  WebSocket,
  protocol::WebSocketConfig,
};

use crate::straysocket::StraySocket;
use crate::straystream::StrayStream;
use crate::strayconfig::StrayConfig;

use crate::defaults::*;

///////////// StrayWebSocket

pub struct StrayWebSocket;

impl StrayWebSocket {
  pub(crate) fn connect(cfg: &StrayConfig) -> Result<WebSocket<StrayStream>, Box<dyn std::error::Error>> {
    log::info!("Capturing a stray websocket at {}.",cfg.target);
    let mut request = cfg.url.as_str().into_client_request()?;
    for (key,value) in &cfg.headers {
      let name = HeaderName::from_bytes(key.as_bytes())?;
      let value = HeaderValue::from_str(value)?;
      request.headers_mut().append(name,value);
    }
    let ws_config: WebSocketConfig = WebSocketConfig::default().accept_unmasked_frames(cfg.raw);
    let stream: StrayStream = StrayStream::connect(&cfg)?;
    log::info!("Connected: {}",stream);
    if cfg.verbose {
      eprintln!("Connected: {}",stream);
      stream.print_cert();
    }
    let (ws,response) = client_with_config(request,stream,Some(ws_config))?;
    if cfg.verbose {
      eprintln!("HTTP/1.1 {}",response.status());
      for (key,value) in response.headers() {
        eprintln!("{}: {}",key,value.to_str().unwrap_or("<binary>"));
      }
    }
    Ok(ws)
  }
  
  pub(crate) fn run(cfg: &StrayConfig) -> Result<(), Box<dyn std::error::Error>> {
    let listener = if cfg.listen { Some(StrayStream::bind_listener(cfg)?) } else { None };
    let (tx, rx) = unbounded::<Vec<u8>>();
    let mut stdin_closed = cfg.no_stdin;
    if !cfg.no_stdin {
      let tx_stdin = tx.clone();
      let delay = cfg.delay;
      let binary = cfg.binary;
      let crlf = cfg.crlf;
      thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        if binary {
          let mut buf = [0u8; 4096];
          loop {
            match stdin.read(&mut buf) {
              Ok(0) | Err(_) => break,
              Ok(n) => {
                if tx_stdin.send(buf[..n].to_vec()).is_err() { break; }
                if let Some(delay) = delay { thread::sleep(delay); }
              }
            }
          }
        } else {
          for line in stdin.lines() {
            match line {
              Ok(mut text) => {
                if crlf { text.push_str("\r\n"); }
                if tx_stdin.send(text.into_bytes()).is_err() { break; }
                if let Some(delay) = delay { thread::sleep(delay); }
              }
              Err(_) => break,
            }
          }
        }
      });
    }
    drop(tx);
    loop {
      let mut socket = match listener {
        Some(ref l) => Self::accept(l,cfg)?,
        None => Self::connect(cfg)?,
      };
      log::info!("Playing with a stray websocket.");
      socket.get_ref().set_read_timeout(Some(DEFAULT_STRAY_POLL_TIMEOUT))?;
      socket.get_ref().set_write_timeout(Some(Duration::from_millis(20)))?;
      if !cfg.data.is_empty() {
        if let Some(delay) = cfg.delay && !cfg.binary {
          let text = String::from_utf8_lossy(&cfg.data);
          let lines: Vec<&str> = text.lines().collect();
          for (i, line) in lines.iter().enumerate() {
            socket.send(Message::Text((*line).to_owned().into()))?;
            if i + 1 < lines.len() || !stdin_closed {
              thread::sleep(delay);
            }
          }
        } else {
          let msg = if cfg.binary {
            Message::Binary(cfg.data.clone().into())
          } else {
            Message::Text(String::from_utf8_lossy(&cfg.data).into_owned().into())
          };
          socket.send(msg)?;
          if let Some(delay) = cfg.delay && !stdin_closed {
            thread::sleep(delay);
          }
        }
      }
      let mut eof_at: Option<Instant> = if stdin_closed { Some(Instant::now()) } else { None };
      let mut last_activity = Instant::now();
      'ws: loop {
        loop {
          match rx.try_recv() {
            Ok(bytes) => {
              let msg = if cfg.binary {
                Message::Binary(bytes.into())
              } else {
                Message::Text(String::from_utf8_lossy(&bytes).into_owned().into())
              };
              socket.send(msg)?;
              last_activity = Instant::now();
            },
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
              stdin_closed = true;
              if cfg.disconnect == 0 {
                let _ = socket.close(None);
                let _ = socket.flush();
                break 'ws;
              }
              if cfg.disconnect > 0 && eof_at.is_none() {
                eof_at = Some(Instant::now());
              }
              break;
            },
          }
        }
        if let Some(t) = eof_at {
          if cfg.disconnect >= 0 && t.elapsed() >= Duration::from_secs(cfg.disconnect as u64) {
            let _ = socket.close(None);
            let _ = socket.flush();
            break 'ws;
          }
        }
        match socket.read() {
          Ok(Message::Text(text)) => {
            last_activity = Instant::now();
            if cfg.show_frames { eprintln!("[TEXT {}B]", text.len()); }
            if cfg.pretty {
              println!("{}",Self::format_json_stream(&text));
            } else if cfg.raw {
              let mut stdout = io::stdout().lock();
              stdout.write_all(text.as_bytes())?;
              stdout.flush()?;
            } else {
              println!("{text}");
            }
          },
          Ok(Message::Binary(data)) => {
            last_activity = Instant::now();
            if cfg.show_frames { eprintln!("[BINARY {}B]", data.len()); }
            let mut stdout = io::stdout().lock();
            stdout.write_all(&data)?;
            stdout.flush()?;
          },
          Ok(Message::Ping(data)) => {
            last_activity = Instant::now();
            if cfg.show_frames { eprintln!("[PING {}B]", data.len()); }
          },
          Ok(Message::Pong(data)) => {
            last_activity = Instant::now();
            if cfg.show_frames { eprintln!("[PONG {}B]", data.len()); }
          },
          Ok(Message::Close(frame)) => {
            if cfg.show_frames {
              match frame {
                Some(ref cf) => eprintln!("[CLOSE {} {}]", u16::from(cf.code), cf.reason),
                None => eprintln!("[CLOSE]"),
              }
            }
            break;
          },
          Ok(Message::Frame(_)) => if cfg.show_frames { eprintln!("[FRAME]"); },
          Err(WsError::Io(ref e)) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::TimedOut => {},
          Err(WsError::ConnectionClosed)|Err(WsError::Protocol(ProtocolError::ResetWithoutClosingHandshake)) => {
            if cfg.show_frames { eprintln!("[CLOSED]"); }
            break;
          },
          Err(WsError::Io(ref e)) if cfg.listen && matches!(e.kind(),ErrorKind::ConnectionReset|ErrorKind::ConnectionAborted|ErrorKind::BrokenPipe) => {
            if cfg.show_frames { eprintln!("[CLOSED]"); }
            break;
          },
          Err(e) => {
            if cfg.listen && cfg.keep_open {
              if cfg.verbose { eprintln!("Client error: {e}"); }
              break;
            }
            return Err(e.into());
          },
        }
        if let Some(timeout) = cfg.timeout && last_activity.elapsed() >= timeout {
          if cfg.show_frames { eprintln!("[TIMEOUT]"); }
          let _ = socket.close(None);
          let _ = socket.flush();
          break 'ws;
        }
      }
      if !cfg.listen || !cfg.keep_open { break; }
    }
    Ok(())
  }

  fn format_json_stream(raw: &str) -> String {
    let stream = serde_json::Deserializer::from_str(raw).into_iter::<serde_json::Value>();
    let mut out = Vec::new();
    for item in stream {
      match item {
        Ok(val) => out.push(serde_json::to_string_pretty(&val).unwrap_or_default()),
        Err(_) => return raw.to_string(),
      }
    }
    if out.is_empty() { raw.to_string() } else { out.join("\n") }
  }

  pub(crate) fn accept(listener: &StraySocket, cfg: &StrayConfig) -> Result<WebSocket<StrayStream>, Box<dyn std::error::Error>> {
    let ws_config: WebSocketConfig = WebSocketConfig::default().accept_unmasked_frames(cfg.raw);
    let stream = StrayStream::accept_stream(listener)?;
    let io_timeout = cfg.timeout.unwrap_or(DEFAULT_STRAY_LISTEN_TIMEOUT);
    stream.set_read_timeout(Some(io_timeout))?;
    stream.set_write_timeout(Some(io_timeout))?;
    log::info!("Connected: {}", stream);
    if cfg.verbose {
      eprintln!("Connected: {}", stream);
      stream.print_cert();
    }
    let ws = accept_hdr_with_config(stream, |req: &Request, mut resp: Response| {
      if cfg.verbose {
        eprintln!("{:?} {} HTTP/1.1", req.method(), req.uri());
        for (key, value) in req.headers() {
          eprintln!("< {}: {}", key, value.to_str().unwrap_or("<binary>"));
        }
      }
      for (key, value) in &cfg.headers {
        if let (Ok(name), Ok(val)) = (
          HeaderName::from_bytes(key.as_bytes()),
          HeaderValue::from_str(value),
        ) {
          resp.headers_mut().append(name, val);
        }
      }
      if cfg.verbose {
        eprintln!("HTTP/1.1 {}", resp.status());
        for (key, value) in resp.headers() {
          eprintln!("> {}: {}", key, value.to_str().unwrap_or("<binary>"));
        }
      }
      Ok(resp)
    },Some(ws_config)).map_err(|e| e.to_string())?;
    Ok(ws)
  }
}
