![Stray Cat](/resources/straycat-small.png)

---
---

# Stray Cat

An network and protocol troubleshooting utility in the spirit of netcat but with wider application.

Currently, for connection, it support TCP, streams, TCP over TLS streams, websockets with and without TLS, HTTP with and without TLS, all of the above over UNIX sockets, and UDP datagrams. For listening, it support unencrypted TCP, UDP, and HTTP and Websockets over TCP or UNIX sockets.

General approach is to keep the short (single hyphen) options that are in common with netcat compatible with original or BSD netcat, curl like options compatible with long (double hyphen) options of curl, and other options in ways not to conflict with compatibility of the others.

## Reference

* [Changelog](CHANGELOG.md)
* [To Do List](TODO.md)

## Usage

```
Usage: straycat [(OPTIONS)]

  An network and protocol troubleshooting utility in the spirit of netcat but with wider application.

Options:

 Connection Flags and Options:

  -4                                   Use IPv4 addresses only.
  -6                                   Use IPv6 addresses only.
  -C | --crlf                          Send CRLF as line-ending.
  -c <command>                         Execute the provided command string by spawning the default shell and connect it to the connection.
  -d                                   Disables connecting stdin to connection.
  -e <command>                         Execute the provided command (with no arguments) and connect it to the connection.
  -i <TIME> | --delay <TIME>           Delay between sending and receiving lines. Supports suffixes (m - minutes, s - seconds, ms - milliseconds), seconds default.
  -k                                   When used with -l, keeps the connection open.
  -l                                   Listen for an incoming connection rather than initiating a connection to a remote host.
  -N                                   Disconnect at EOF instead of staying connected (default behaviour). With this, you can use CTRL-D to end the connection.
  -p <PORT>                            Specify the source port, 0-65535.
  -q <SECONDS>                         Disconnect <SECONDS> after EOF instead of staying connected (default behaviour).
  -s <ADDR>                            Specify the source IP, in IPv4 or IPv6.
  -t | --telnet                        Send RFC 854 DON'T and WON'T responses to RFC 854 DO and WILL requests.
  -U <PATH>                            Specify a UNIX socket file instead of a network connection.
  -u                                   Use UDP instead of TCP.
  -v                                   Output verbose output for connection.
  -w <TIME> | --timeout <TIME>         Timeout while waiting to connect or connection is idle. Supports suffixes (m - minutes, s - seconds, ms - milliseconds), seconds default.

 General Actions Options:

  --mode <MODE>                        Mode to run in (default: batch, choices: batch, interactive, help)
  --target <TARGET>                    Target to connect to, either a URL, a hostname, or a hostname:port pair.
  --port <PORT>                        Target port to connect to.
  --secure                             Use TLS to connect (default: false)
  --pretty                             Enable pretty print of JSON coming from target (default: false)
  --raw                                Disables all format processing for HTTP and enables unmasked frames for websockets, disables --pretty/-C/--crlf (default: false)
  --data <data> | --data @<file>       Data to send. For stray streams, sends then processes as normal. @ with a filename loads data as bytes from a file.

 Stray Web Servers Flags and Options:

  --http                               Places in HTTP mode, needed for listening for stray web requests, also works with IP or hostname for target.
  --head                               Only return the HTTP or HTTPS header, not the body.
  --request <METHOD>                   For HTTP and HTTPS requests, use <METHOD> (default: GET)

 Stray Websockets Flags and Options:

  --ws                                 Places in Websocket mode, needed for listening for stray websocket requests, also works with IP or hostname for target.
  --binary                             For websocket requests, send data as binary instead of text.
  --show-frames                        For websocket requests, prefix received frames with metadata.

 App Level Flags and Options:

  --verbose <true/false>               Enable or disable logging (default: false)
  --debug <true/false>                 Enable or disable debug level logging (default: false)
  --help | -h                          Display this help message.
  --version | -V                       Display version.
```

---
---

©2026 Bethany Davis <ellis@despoena.com>.

