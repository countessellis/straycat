use socket2::{Domain,Protocol,SockAddr,Socket,Type};
use std::{
  fmt,
  io::{self,Read,Write},
  path::Path,
};
#[cfg(unix)]
use std::os::fd::OwnedFd;

use ellis_std::net::{Ipv4Addr,Ipv6Addr,SocketAddr,TcpStream,ToSocketAddrs,UdpSocket};
#[cfg(unix)]
use ellis_std::net::UnixStream;

use crate::strayconfig::*;

///////////// StraySocket

pub enum StraySocket {
  Tcp(Socket),
  Udp(Socket),
  #[cfg(unix)]
  Unix(Socket),
}

impl StraySocket {
  fn resolve_addrs(cfg: &StrayConfig) -> Result<Vec<SocketAddr>, Box<dyn std::error::Error>> {
    let addrs: Vec<SocketAddr> = (cfg.target.as_str(),cfg.port).to_socket_addrs()?.filter(|addr| match cfg.ip_version {
        4 => addr.is_ipv4(),
        6 => addr.is_ipv6(),
        _ => true,
      }).collect();
    if addrs.is_empty() {
      return Err(format!("No matching address found for {}", cfg.target).into());
    }
    Ok(addrs)
  }

  fn resolve_endpoints(cfg: &StrayConfig) -> Result<(Option<SocketAddr>,Vec<SocketAddr>),Box<dyn std::error::Error>> {
    let addrs = Self::resolve_addrs(cfg)?;
    let Some(ref source) = cfg.source else { return Ok((None, addrs)); };
    let mut local_addr: SocketAddr = source.parse()?;
    if !local_addr.ip().is_unspecified() && ((cfg.ip_version == 4 && !local_addr.is_ipv4()) || (cfg.ip_version == 6 && !local_addr.is_ipv6())) {
      return Err(format!("Source address {local_addr} does not match IPv{}", cfg.ip_version).into());
    }
    if local_addr.ip().is_unspecified() {
      let target = addrs[0];
      if target.is_ipv6() && local_addr.is_ipv4() {
        local_addr = SocketAddr::new(Ipv6Addr::UNSPECIFIED.into(), local_addr.port());
      }
      let matching: Vec<SocketAddr> = addrs.into_iter().filter(|addr| addr.is_ipv4() == local_addr.is_ipv4()).collect();
      Ok((Some(local_addr), matching))
    } else {
      let matching: Vec<SocketAddr> = addrs.into_iter().filter(|addr| addr.is_ipv4() == local_addr.is_ipv4()).collect();
      if matching.is_empty() {
        return Err("No matching IPv4/IPv6 remote address found for source address".into());
      }
      Ok((Some(local_addr), matching))
    }
  }

  pub fn connect_tcp(cfg: &StrayConfig) -> Result<Self,Box<dyn std::error::Error>> {
    let (local_addr, remote_addrs) = Self::resolve_endpoints(cfg)?;
    let mut last_err = None;
    for remote_addr in remote_addrs {
      let domain = Domain::for_address(remote_addr);
      let socket = Socket::new(domain, Type::STREAM, Some(Protocol::TCP))?;
      if let Some(local) = local_addr {
        socket.set_reuse_address(true)?;
        socket.bind(&local.into())?;
      }
      let res = match cfg.timeout {
        Some(timeout) => socket.connect_timeout(&remote_addr.into(), timeout),
        None => socket.connect(&remote_addr.into()),
      };
      match res {
        Ok(()) => return Ok(Self::Tcp(socket)),
        Err(err) => last_err = Some(err),
      }
    }
    Err(
      last_err.map(|err| -> Box<dyn std::error::Error> { err.into() }).unwrap_or_else(|| format!("No matching address found for {}", cfg.target).into()),
    )
  }

  pub fn connect_udp(cfg: &StrayConfig) -> Result<Self, Box<dyn std::error::Error>> {
    let (local_addr, remote_addrs) = Self::resolve_endpoints(cfg)?;
    let remote_addr = remote_addrs[0];
    let local = local_addr.unwrap_or_else(|| {
      if remote_addr.is_ipv6() {
        SocketAddr::new(Ipv6Addr::UNSPECIFIED.into(), 0)
      } else {
        SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 0)
      }
    });
    let domain = Domain::for_address(remote_addr);
    let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_reuse_address(true)?;
    socket.bind(&local.into())?;
    socket.connect(&remote_addr.into())?;
    Ok(Self::Udp(socket))
  }

  #[cfg(unix)]
  pub fn connect_unix<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
    let addr = SockAddr::unix(path)?;
    let socket = Socket::new(Domain::UNIX, Type::STREAM, None)?;
    socket.connect(&addr)?;
    Ok(Self::Unix(socket))
  }

  #[cfg(unix)]
  pub fn connect_unix_datagram<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
    let addr = SockAddr::unix(path)?;
    let socket = Socket::new(Domain::UNIX, Type::DGRAM, None)?;
    let _ = socket.bind(&SockAddr::unix("")?);
    socket.connect(&addr)?;
    Ok(Self::Unix(socket))
  }

  fn resolve_bind_addr(cfg: &StrayConfig) -> Result<(SocketAddr, bool), Box<dyn std::error::Error>> {
    let mut dual_stack = false;
    let bind_addr: SocketAddr = if let Some(ref source) = cfg.source {
      let mut addr: SocketAddr = source.parse()?;
      if !addr.ip().is_unspecified() && ((cfg.ip_version == 4 && !addr.is_ipv4()) || (cfg.ip_version == 6 && !addr.is_ipv6())) {
        return Err(format!("Source address {addr} does not match IPv{}", cfg.ip_version).into());
      }
      if addr.ip().is_unspecified() && addr.is_ipv4() && cfg.ip_version != 4 {
        addr = SocketAddr::new(Ipv6Addr::UNSPECIFIED.into(), addr.port());
        dual_stack = cfg.ip_version == 0;
      }
      if addr.port() == 0 && cfg.port != 0 { addr.set_port(cfg.port); }
      addr
    } else if !cfg.target.is_empty() {
      (cfg.target.as_str(), cfg.port)
        .to_socket_addrs()?
        .find(|addr| match cfg.ip_version {
          4 => addr.is_ipv4(),
          6 => addr.is_ipv6(),
          _ => true,
        })
        .ok_or("No matching IPv4/IPv6 bind address found")?
    } else if cfg.ip_version == 4 {
      SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), cfg.port)
    } else {
      dual_stack = cfg.ip_version == 0;
      SocketAddr::new(Ipv6Addr::UNSPECIFIED.into(), cfg.port)
    };
    Ok((bind_addr, dual_stack))
  }

  pub fn bind_tcp(cfg: &StrayConfig) -> Result<Self, Box<dyn std::error::Error>> {
    let (bind_addr, dual_stack) = Self::resolve_bind_addr(cfg)?;
    let domain = Domain::for_address(bind_addr);
    let listener = Socket::new(domain, Type::STREAM, Some(Protocol::TCP))?;
    if dual_stack { let _ = listener.set_only_v6(false); }
    listener.set_reuse_address(true)?;
    listener.bind(&bind_addr.into())?;
    listener.listen(1)?;
    log::info!("Listening on TCP {bind_addr}...");
    if cfg.verbose { eprintln!("Listening on TCP {bind_addr}..."); }
    Ok(Self::Tcp(listener))
  }

  pub fn bind_udp(cfg: &StrayConfig) -> Result<Self, Box<dyn std::error::Error>> {
    let (bind_addr, dual_stack) = Self::resolve_bind_addr(cfg)?;
    let domain = Domain::for_address(bind_addr);
    let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
    if dual_stack { let _ = socket.set_only_v6(false); }
    socket.set_reuse_address(true)?;
    socket.bind(&bind_addr.into())?;
    log::info!("Listening on UDP {bind_addr}...");
    if cfg.verbose { eprintln!("Listening on UDP {bind_addr}..."); }
    Ok(Self::Udp(socket))
  }

  #[cfg(unix)]
  pub fn bind_unix<P: AsRef<Path>>(path: P, verbose: bool) -> Result<Self, Box<dyn std::error::Error>> {
    let path_ref = path.as_ref();
    if path_ref.exists() { let _ = std::fs::remove_file(path_ref); }
    let addr = SockAddr::unix(path_ref)?;
    let listener = Socket::new(Domain::UNIX, Type::STREAM, None)?;
    listener.bind(&addr)?;
    listener.listen(1)?;
    log::info!("Listening on UNIX {}...", path_ref.display());
    if verbose { eprintln!("Listening on UNIX {}...", path_ref.display()); }
    Ok(Self::Unix(listener))
  }

  #[cfg(unix)]
  pub fn bind_unix_datagram<P: AsRef<Path>>(path: P, verbose: bool) -> Result<Self, Box<dyn std::error::Error>> {
    let path_ref = path.as_ref();
    if path_ref.exists() { let _ = std::fs::remove_file(path_ref); }
    let addr = SockAddr::unix(path_ref)?;
    let socket = Socket::new(Domain::UNIX, Type::DGRAM, None)?;
    socket.bind(&addr)?;
    log::info!("Listening on UNIX datagram {}...", path_ref.display());
    if verbose { eprintln!("Listening on UNIX datagram {}...", path_ref.display()); }
    Ok(Self::Unix(socket))
  }

  pub fn accept(&self) -> Result<Self, Box<dyn std::error::Error>> {
    match self {
      StraySocket::Tcp(listener) => {
        let (client,_) = listener.accept()?;
        Ok(Self::Tcp(client))
      }
      #[cfg(unix)]
      StraySocket::Unix(listener) => {
        let (client,_) = listener.accept()?;
        Ok(Self::Unix(client))
      }
      StraySocket::Udp(_) => Err("Cannot accept on a UDP socket".into()),
    }
  }

  pub fn inner(&self) -> &Socket {
    match self {
      StraySocket::Tcp(s) | StraySocket::Udp(s) => s,
      #[cfg(unix)]
      StraySocket::Unix(s) => s,
    }
  }

  pub fn into_inner(self) -> Socket {
    match self {
      StraySocket::Tcp(s) | StraySocket::Udp(s) => s,
      #[cfg(unix)]
      StraySocket::Unix(s) => s,
    }
  }
}

impl Read for StraySocket {
  fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
    match self {
      StraySocket::Tcp(s) | StraySocket::Udp(s) => s.read(buf),
      #[cfg(unix)]
      StraySocket::Unix(s) => s.read(buf),
    }
  }
}

impl Write for StraySocket {
  fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
    match self {
      StraySocket::Tcp(s) | StraySocket::Udp(s) => s.write(buf),
      #[cfg(unix)]
      StraySocket::Unix(s) => s.write(buf),
    }
  }

  fn flush(&mut self) -> io::Result<()> {
    match self {
      StraySocket::Tcp(s) | StraySocket::Udp(s) => s.flush(),
      #[cfg(unix)]
      StraySocket::Unix(s) => s.flush(),
    }
  }
}

impl fmt::Display for StraySocket {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let kind = match self {
      StraySocket::Tcp(_) => "TCP",
      StraySocket::Udp(_) => "UDP",
      #[cfg(unix)]
      StraySocket::Unix(_) => "UNIX",
    };
    let local = self.inner().local_addr().ok().and_then(|a| a.as_socket().map(|s| s.to_string())).unwrap_or_else(|| "unknown".into());
    let peer = self.inner().peer_addr().ok().and_then(|a| a.as_socket().map(|s| s.to_string())).unwrap_or_else(|| "unknown".into());
    write!(f, "{kind} ({local} -> {peer})")
  }
}

impl TryFrom<StraySocket> for TcpStream {
  type Error = &'static str;
  fn try_from(socket: StraySocket) -> Result<Self, Self::Error> {
    match socket {
      StraySocket::Tcp(s) => Ok(s.into()),
      _ => Err("Expected a TCP StraySocket"),
    }
  }
}

impl TryFrom<StraySocket> for UdpSocket {
  type Error = &'static str;
  fn try_from(socket: StraySocket) -> Result<Self, Self::Error> {
    match socket {
      StraySocket::Udp(s) => Ok(s.into()),
      _ => Err("Expected a UDP StraySocket"),
    }
  }
}

#[cfg(unix)]
impl TryFrom<StraySocket> for UnixStream {
  type Error = &'static str;
  fn try_from(socket: StraySocket) -> Result<Self,Self::Error> {
    match socket {
      StraySocket::Unix(s) => Ok(OwnedFd::from(s).into()),
      _ => Err("Expected a Unix StraySocket"),
    }
  }
}
