use super::StrayCat;

use crate::help::Help;
use crate::strayconfig::StrayConfig;
use crate::straydatagram::StrayDatagram;
use crate::straystream::StrayStream;
use crate::straywebserver::StrayWebServer;
use crate::straywebsocket::StrayWebSocket;

///////////// StrayCat

impl StrayCat {
  pub fn act(&self) {
    let config: StrayConfig = match StrayConfig::from_config(&self.config) {
      Ok(config) => config,
      Err(err) => {
        log::error!("Failed to parse a stray config: {}",err);
        eprintln!("Failed to parse a stray config: {}",err);
        return;
      },
    };
    log::debug!("{}",config);
    if !config.listen && config.url.is_empty() && config.unix.is_none() {
      let help = Help::new(&self.config);
      println!("{}", help);
      return;
    }
    let result = if config.http {
      StrayWebServer::run(&config)
    } else if config.ws {
      StrayWebSocket::run(&config)
    } else if config.udp {
      StrayDatagram::run(&config)
    } else {
      StrayStream::run(&config)
    };
    if let Err(err) = result {
      let mode = if config.http {
        "webserver"
      } else if config.ws {
        "websocket"
      } else if config.udp {
        "datagram"
      } else {
        "stream"
      };
      let action = if config.listen { "listen for" } else { "capture" };
      let dest = config.unix.as_deref().unwrap_or(&config.url);
      log::error!("Failed to {action} a stray {mode} at {dest}: {err}");
      eprintln!("Failed to {action} a stray {mode} at {dest}: {err}");
    }
  }
}
