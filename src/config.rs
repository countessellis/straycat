use ellis_std::{
  collections::{Config,ConfigFlag,Configurator,HashMap},
  util,
};

use crate::defaults::*;

///////////// Config

pub(crate) fn init() -> Config {
  let configurator = Configurator {
    defaults: HashMap::from([
      ("ranas".to_string(),util::bin_name(BUILD_NAME)),
      ("stray_pretty".to_string(),DEFAULT_STRAY_PRETTY.to_string()),
      ("stray_secure".to_string(),DEFAULT_STRAY_SECURE.to_string()),
      ("stray_ip_version".to_string(),DEFAULT_STRAY_IP_VERSION.to_string()),
    ]),
    file: None,
    ignore: vec![
      "--interactive".to_string(),
      "--help".to_string(),
      "-h".to_string(),
      "--version".to_string(),
      "-V".to_string(),
    ],
    arguments: vec![
      "target".to_string(),
      "port".to_string(),
    ],
    switches: HashMap::from([
      ("--binary".to_string(),ConfigFlag::new("stray_ws_binary",false,Some("true"))),
      ("--crlf".to_string(),ConfigFlag::new("stray_crlf",false,Some("true"))),
      ("--head".to_string(),ConfigFlag::new("stray_web_head",false,Some("true"))),
      ("--http".to_string(),ConfigFlag::new("stray_http",false,Some("true"))),
      ("--pretty".to_string(),ConfigFlag::new("stray_pretty",false,Some("true"))),
      ("--raw".to_string(),ConfigFlag::new("stray_raw",false,Some("true"))),
      ("--secure".to_string(),ConfigFlag::new("stray_secure",false,Some("true"))),
      ("--show-frames".to_string(),ConfigFlag::new("stray_ws_show_frames",false,Some("true"))),
      ("--telnet".to_string(),ConfigFlag::new("stray_telnet",false,Some("true"))),
      ("--ws".to_string(),ConfigFlag::new("stray_ws",false,Some("true"))),
    ]),
    flags: HashMap::from([
      ("-4".to_string(),ConfigFlag::new("stray_ip_version",false,Some("4"))),
      ("-6".to_string(),ConfigFlag::new("stray_ip_version",false,Some("6"))),
      ("-c".to_string(),ConfigFlag::new("stray_cmd",true,None)),
      ("-C".to_string(),ConfigFlag::new("stray_crlf",false,Some("true"))),
      ("-d".to_string(),ConfigFlag::new("stray_no_stdin",false,Some("true"))),
      ("-e".to_string(),ConfigFlag::new("stray_exec",true,None)),
      ("-i".to_string(),ConfigFlag::new("delay",true,None)),
      ("-k".to_string(),ConfigFlag::new("stray_keep_open",false,Some("true"))),
      ("-l".to_string(),ConfigFlag::new("stray_listen",false,Some("true"))),
      ("-N".to_string(),ConfigFlag::new("stray_disconnect",false,Some("0"))),
      ("-p".to_string(),ConfigFlag::new("source_port",true,None)),
      ("-q".to_string(),ConfigFlag::new("stray_disconnect",true,None)),
      ("-s".to_string(),ConfigFlag::new("source_addr",true,None)),
      ("-t".to_string(),ConfigFlag::new("stray_telnet",false,Some("true"))),
      ("-U".to_string(),ConfigFlag::new("stray_unix_socket",true,None)),
      ("-u".to_string(),ConfigFlag::new("udp",false,Some("true"))),
      ("-v".to_string(),ConfigFlag::new("stray_verbose",false,Some("true"))),
      ("-w".to_string(),ConfigFlag::new("timeout",true,None)),
    ]),
  };
  configurator.to_config()
}
