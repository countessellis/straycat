use std::fmt;

use ellis_std::collections::{Config,Fields,HashMap};

use crate::util;

use crate::defaults::*;

///////////// Help

#[derive(Debug,Clone)]
pub(crate) struct Help {
  config: Config,
}

impl fmt::Display for Help {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let details: Vec<String> = vec![
      format!(""),
      format!(" Connection Flags and Options:"),
      format!(""),
      format!("  -4                                   Use IPv4 addresses only."),
      format!("  -6                                   Use IPv6 addresses only."),
      format!("  -C | --crlf                          Send CRLF as line-ending."),
      format!("  -c <command>                         Execute the provided command string by spawning the default shell and connect it to the connection."),
      format!("  -d                                   Disables connecting stdin to connection."),
      format!("  -e <command>                         Execute the provided command (with no arguments) and connect it to the connection."),
      format!("  -i <TIME> | --delay <TIME>           Delay between sending and receiving lines. Supports suffixes (m - minutes, s - seconds, ms - milliseconds), seconds default."),
      format!("  -k                                   When used with -l, keeps the connection open."),
      format!("  -l                                   Listen for an incoming connection rather than initiating a connection to a remote host."),
      format!("  -N                                   Disconnect at EOF instead of staying connected (default behaviour). With this, you can use CTRL-D to end the connection."),
      format!("  -p <PORT>                            Specify the source port, 0-65535."),
      format!("  -q <SECONDS>                         Disconnect <SECONDS> after EOF instead of staying connected (default behaviour)."),
      format!("  -s <ADDR>                            Specify the source IP, in IPv4 or IPv6."),
      format!("  -t | --telnet                        Send RFC 854 DON'T and WON'T responses to RFC 854 DO and WILL requests."),
      format!("  -U <PATH>                            Specify a UNIX socket file instead of a network connection."),
      format!("  -u                                   Use UDP instead of TCP."),
      format!("  -v                                   Output verbose output for connection."),
      format!("  -w <TIME> | --timeout <TIME>         Timeout while waiting to connect or connection is idle. Supports suffixes (m - minutes, s - seconds, ms - milliseconds), seconds default."),
      format!(""),
      format!(" General Actions Options:"),
      format!(""),
      format!("  --mode <MODE>                        Mode to run in (default: {}, choices: {})",DEFAULT_MODE,MODE_LIST.join(", ")),
      format!("  --target <TARGET>                    Target to connect to, either a URL, a hostname, or a hostname:port pair."),
      format!("  --port <PORT>                        Target port to connect to."),
      format!("  --secure                             Use TLS to connect (default: {})",DEFAULT_STRAY_SECURE),
      format!("  --pretty                             Enable pretty print of JSON coming from target (default: {})",DEFAULT_STRAY_PRETTY),
      format!("  --raw                                Disables all format processing for HTTP and enables unmasked frames for websockets, disables --pretty/-C/--crlf (default: {})",DEFAULT_STRAY_RAW),
      format!("  --data <data> | --data @<file>       Data to send. For stray streams, sends then processes as normal. @ with a filename loads data as bytes from a file."),
      format!(""),
      format!(" Stray Web Servers Flags and Options:"),
      format!(""),
      format!("  --http                               Places in HTTP mode, needed for listening for stray web requests, also works with IP or hostname for target."),
      format!("  --head                               Only return the HTTP or HTTPS header, not the body."),
      format!("  --request <METHOD>                   For HTTP and HTTPS requests, use <METHOD> (default: {})",DEFAULT_STRAY_WEB_METHOD),
      format!(""),
      format!(" Stray Websockets Flags and Options:"),
      format!(""),
      format!("  --ws                                 Places in Websocket mode, needed for listening for stray websocket requests, also works with IP or hostname for target."),
      format!("  --binary                             For websocket requests, send data as binary instead of text."),
      format!("  --show-frames                        For websocket requests, prefix received frames with metadata."),
      format!(""),
      format!(" App Level Flags and Options:"),
      format!(""),
      format!("  --verbose <true/false>               Enable or disable logging (default: {})",DEFAULT_LOG_VERBOSE),
      format!("  --debug <true/false>                 Enable or disable debug level logging (default: {})",DEFAULT_LOG_DEBUG),
      format!("  --help | -h                          Display this help message."),
      format!("  --version | -V                       Display version."),
    ];
    let fields: Fields = Fields::new(&HashMap::from([
      ("RUNAS",self.config.get("ranas")),
      ("DESCRIPTION",DESCRIPTION.to_string()),
      ("DETAILS",details.join("\n")),
      ("COPYRIGHT",COPYRIGHT.to_string()),
      ("AUTHORS",AUTHORS.to_string()),
    ]));
    let help: String = util::render(&HELP_TEMPLATE.to_string(),&fields);
    write!(f, "{}",help)
  }
}

impl Help {
  pub(crate) fn new(config: &Config) -> Help {
    Help { config: config.clone() }
  }
}

