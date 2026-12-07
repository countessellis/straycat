use crossbeam_channel::{TryRecvError,unbounded};
use std::{
  fmt,
  io::{self,Read,Write},
  net::{SocketAddr,UdpSocket},
  thread,
  time::{Duration,Instant},
};
#[cfg(unix)]
use std::os::fd::OwnedFd;
#[cfg(unix)]
use std::os::unix::net::{SocketAddr as UnixSocketAddr, UnixDatagram};

use crate::strayconfig::StrayConfig;
use crate::straysocket::StraySocket;

use crate::defaults::*;

///////////// StrayDatagram

pub enum StrayDatagram {
  Udp(UdpSocket),
  #[cfg(unix)]
  Unix(UnixDatagram),
}

#[cfg(unix)]
impl Drop for StrayDatagram {
  fn drop(&mut self) {
    if let Self::Unix(s) = self {
      if let Ok(addr) = s.local_addr() {
        if let Some(path) = addr.as_pathname() {
          let _ = std::fs::remove_file(path);
        }
      }
    }
  }
}

impl StrayDatagram {
  pub fn connect(cfg: &StrayConfig) -> Result<Self, Box<dyn std::error::Error>> {
    if cfg.secure {
      return Err("TLS is not supported with UDP/datagram mode".into());
    }
    #[cfg(unix)]
    if let Some(ref path) = cfg.unix {
      return match StraySocket::connect_unix_datagram(path)? {
        StraySocket::Unix(s) => Ok(Self::Unix(OwnedFd::from(s).into())),
        _ => Err("Unexpected socket type".into()),
      };
    }
    match StraySocket::connect_udp(cfg)? {
      StraySocket::Udp(s) => Ok(Self::Udp(s.into())),
      _ => Err("Unexpected socket type".into()),
    }
  }

  pub fn bind(cfg: &StrayConfig) -> Result<Self, Box<dyn std::error::Error>> {
    if cfg.secure {
      return Err("TLS is not supported with UDP/datagram mode".into());
    }
    #[cfg(unix)]
    if let Some(ref path) = cfg.unix {
      return match StraySocket::bind_unix_datagram(path, cfg.verbose)? {
        StraySocket::Unix(s) => Ok(Self::Unix(OwnedFd::from(s).into())),
        _ => Err("Unexpected socket type".into()),
      };
    }
    match StraySocket::bind_udp(cfg)? {
      StraySocket::Udp(s) => Ok(Self::Udp(s.into())),
      _ => Err("Unexpected socket type".into()),
    }
  }

  pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
    match self {
      Self::Udp(socket) => socket.set_read_timeout(timeout),
      #[cfg(unix)]
      Self::Unix(socket) => socket.set_read_timeout(timeout),
    }
  }

  pub fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
    match self {
      Self::Udp(socket) => socket.set_write_timeout(timeout),
      #[cfg(unix)]
      Self::Unix(socket) => socket.set_write_timeout(timeout),
    }
  }

  fn send_connected(&self, buf: &[u8]) -> io::Result<usize> {
    match self {
      Self::Udp(socket) => socket.send(buf),
      #[cfg(unix)]
      Self::Unix(socket) => socket.send(buf),
    }
  }

  fn send_to_peer(&self, buf: &[u8], peer: &PeerAddr) -> io::Result<usize> {
    match (self, peer) {
      (Self::Udp(socket), PeerAddr::Ip(addr)) => socket.send_to(buf, addr),
      #[cfg(unix)]
      (Self::Unix(socket), PeerAddr::Unix(addr)) => socket.send_to_addr(buf, addr),
      #[allow(unreachable_patterns)]
      _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "Mismatched socket and peer address")),
    }
  }

  fn recv_packet(&self, buf: &mut [u8], connected: bool) -> io::Result<(usize,Option<PeerAddr>)> {
    if connected {
      let n = match self {
        Self::Udp(socket) => socket.recv(buf)?,
        #[cfg(unix)]
        Self::Unix(socket) => socket.recv(buf)?,
      };
      Ok((n,None))
    } else {
      match self {
        Self::Udp(socket) => {
          let (n,addr) = socket.recv_from(buf)?;
          Ok((n,Some(PeerAddr::Ip(addr))))
        }
        #[cfg(unix)]
        Self::Unix(socket) => {
          let (n,addr) = socket.recv_from(buf)?;
          Ok((n,Some(PeerAddr::Unix(addr))))
        }
      }
    }
  }

  pub fn run(cfg: &StrayConfig) -> Result<(), Box<dyn std::error::Error>> {
    let datagram = if cfg.listen {
      let socket = Self::bind(cfg)?;
      log::info!("Listening: {socket}");
      if cfg.verbose { eprintln!("Listening: {socket}"); }
      socket
    } else {
      let socket = Self::connect(cfg)?;
      log::info!("Connected UDP to {}:{}",cfg.target,cfg.port);
      if cfg.verbose { eprintln!("Connected UDP to {}:{}",cfg.target,cfg.port); }
      socket
    };
    datagram.set_read_timeout(Some(DEFAULT_STRAY_POLL_TIMEOUT))?;
    datagram.set_write_timeout(cfg.timeout)?;
    let (tx, rx) = unbounded::<Vec<u8>>();
    if !cfg.data.is_empty() || !cfg.no_stdin {
      thread::spawn({
        let cfg = cfg.clone();
        move || {
          if !cfg.data.is_empty() {
            let data = Self::apply_crlf(&cfg.data, cfg.crlf);
            if let Some(delay) = cfg.delay {
              for line in data.split_inclusive(|&b| b == b'\n') {
                if tx.send(line.to_vec()).is_err() { return; }
                thread::sleep(delay);
              }
            } else if tx.send(data).is_err() {
              return;
            }
          }
          if !cfg.no_stdin {
            let mut stdin = io::stdin().lock();
            let mut in_buf = [0u8;4096];
            loop {
              match stdin.read(&mut in_buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                  let data = Self::apply_crlf(&in_buf[..n], cfg.crlf);
                  if let Some(delay) = cfg.delay {
                    for line in data.split_inclusive(|&b| b == b'\n') {
                      if tx.send(line.to_vec()).is_err() { return; }
                      thread::sleep(delay);
                    }
                  } else if tx.send(data).is_err() {
                    break;
                  }
                }
              }
            }
          }
        }
      });
    } else {
      drop(tx);
    }
    let mut buf = vec![0u8;65_507];
    let connected = !cfg.listen;
    let mut last_peer: Option<PeerAddr> = None;
    let mut eof_at: Option<Instant> = if cfg.no_stdin { Some(Instant::now()) } else { None };
    let mut last_activity = Instant::now();
    loop {
      loop {
        match rx.try_recv() {
          Ok(bytes) => {
            if connected {
              datagram.send_connected(&bytes)?;
              last_activity = Instant::now();
            } else if let Some(ref peer) = last_peer {
              datagram.send_to_peer(&bytes, peer)?;
              last_activity = Instant::now();
            } else if cfg.verbose {
              eprintln!("No UDP peer yet; dropping outbound datagram");
            }
          }
          Err(TryRecvError::Empty) => break,
          Err(TryRecvError::Disconnected) => {
            if cfg.disconnect == 0 { return Ok(()); }
            if cfg.disconnect > 0 && eof_at.is_none() { eof_at = Some(Instant::now()); }
            break;
          }
        }
      }
      if let Some(t) = eof_at && cfg.disconnect >= 0 && t.elapsed() >= Duration::from_secs(cfg.disconnect as u64) { return Ok(()); }
      match datagram.recv_packet(&mut buf, connected) {
        Ok((n,peer)) => {
          last_activity = Instant::now();
          if let Some(p) = peer {
            let is_new_peer = match (&last_peer,&p) {
              (None, _) => true,
              (Some(PeerAddr::Ip(prev)), PeerAddr::Ip(curr)) => prev != curr,
              #[cfg(unix)]
              (Some(PeerAddr::Unix(prev)), PeerAddr::Unix(curr)) => prev.as_pathname() != curr.as_pathname(),
              #[allow(unreachable_patterns)]
              _ => true,
            };
            if cfg.keep_open || last_peer.is_none() {
              if cfg.verbose && is_new_peer {
                eprintln!("Datagram from {p}");
              }
              last_peer = Some(p);
            }
          }
          if n > 0 {
            let mut stdout = io::stdout().lock();
            stdout.write_all(&buf[..n])?;
            stdout.flush()?;
          }
        }
        Err(ref err) if err.kind() == io::ErrorKind::WouldBlock || err.kind() == io::ErrorKind::TimedOut => {},
        Err(err) => return Err(err.into()),
      }
      if let Some(timeout) = cfg.timeout && (!cfg.listen || last_peer.is_some()) && last_activity.elapsed() >= timeout { break; }
    }
    Ok(())
  }

  fn apply_crlf(input: &[u8], crlf: bool) -> Vec<u8> {
    if !crlf { return input.to_vec(); }
    let mut out = Vec::with_capacity(input.len() + 16);
    for &b in input {
      if b == b'\n' && out.last() != Some(&b'\r') { out.push(b'\r'); }
      out.push(b);
    }
    out
  }

  pub fn local_addr(&self) -> io::Result<PeerAddr> {
    match self {
      Self::Udp(socket) => socket.local_addr().map(PeerAddr::Ip),
      #[cfg(unix)]
      Self::Unix(socket) => socket.local_addr().map(PeerAddr::Unix),
    }
  }

  pub fn peer_addr(&self) -> io::Result<PeerAddr> {
    match self {
      Self::Udp(socket) => socket.peer_addr().map(PeerAddr::Ip),
      #[cfg(unix)]
      Self::Unix(socket) => socket.peer_addr().map(PeerAddr::Unix),
    }
  }
}

impl fmt::Display for StrayDatagram {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let prefix = match self {
      Self::Udp(_) => "UDP",
      #[cfg(unix)]
      Self::Unix(_) => "UNIX-DGRAM",
    };
    match (self.local_addr(), self.peer_addr()) {
      (Ok(local), Ok(peer)) => write!(f, "{prefix} {local} -> {peer}"),
      (Ok(local), Err(_)) => write!(f, "{prefix} {local}"),
      _ => write!(f, "{prefix} <unbound>"),
    }
  }
}

///////////// PeerAddr

pub enum PeerAddr {
  Ip(SocketAddr),
  #[cfg(unix)]
  Unix(UnixSocketAddr),
}

impl fmt::Display for PeerAddr {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Ip(addr) => write!(f, "{addr}"),
      #[cfg(unix)]
      Self::Unix(addr) => match addr.as_pathname() {
        Some(path) => write!(f, "{}", path.display()),
        None => write!(f, "<unnamed unix peer>"),
      },
    }
  }
}

