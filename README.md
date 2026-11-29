![Stray Cat](/resources/straycat-small.png)

---
---

# Stray Cat

An network and protocol troubleshooting utility in the spirit of netcat but with wider application.

Currently, only text based interaction with a websocket is implemented. 

## Reference

* [Changelog](CHANGELOG.md)
* [To Do List](TODO.md)

## Usage

```
Usage: straycat [(OPTIONS)]

  An network and protocol troubleshooting utility in the spirit of netcat but with wider application.

Options:

  Flags and Options:

  -4                                   Use IPv4 addresses only.
  -6                                   Use IPv6 addresses only.
  -C                                   Send CRLF as line-ending.
  -e <command>                         Execute a command (with no arguments) and connect it to the connection.
  -k                                   When used with -l, keeps the connection open.
  -l                                   Listen for an incoming connection rather than initiating a connection to a remote host.
  -p <PORT>                            Specify the source port, 0-65536.
  -s <ADDR>                            Specify the source IP, in IPv4 or IPv6.
  -U <PATH>                            Specify a UNIX socket file instead of a network connection.
  -v                                   Output verbose output for connection.

 General Actions:

  --mode <MODE>                        Mode to run in (default: batch, choices: batch, interactive, help)
  --target <MODE>                      Target to connect to, either a URL, a hostname, or a hostname:port pair.
  --port <MODE>                        Target port to connect to.
  --secure <true/false>                Use TLS to connect (default: false)
  --pretty <MODE>                      Enable pretty print of JSON coming from target (default: false)

 Stray Web Servers:

  --head                               Only return the HTTP or HTTPS header, not the body.
  --request <METHOD>                   For HTTP and HTTPS requests, use <METHOD> (default: GET)

 Stray Websockets:

  --binary                             For websocket requests, end data as binary instead of text.
  --show-frames                        For websocket requests, prefix received frames with metadate.

 App Level:

  --verbose <true/false>               Enable or disable logging (default: false)
  --debug <true/false>                 Enable or disable debug level logging (default: false)
  --help | -h                          Display this help message.
  --version | -V                       Display version.
```

---
---

©2026 Bethany Davis <ellis@despoena.com>.

