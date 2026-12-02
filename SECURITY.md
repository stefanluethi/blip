# Security policy

## Supported versions

Security fixes go into the newest release of each part: the crates `blip-proto` and
`blip-kit`, the app `blip`, `blip-mcp`, the Python package `blip-outpost` and sonde.

## Reporting a vulnerability

Report it privately through GitHub: **Security › Report a vulnerability** on
<https://github.com/stefanluethi/blip/security>. Please do not open a public issue.

Say which part and version are affected, how to reproduce it and what an attacker
gains. You get an answer within a week. Once a fix is released, the advisory is
published with credit to you, unless you ask otherwise.

## Scope

blip is a development tool for a lab or a desk. By default, the outpost and
`blip-mcp` serve only their own machine (`127.0.0.1`), and the HTTP transport of
`blip-mcp` needs a token. A way to get past these defaults, to read or change data
across a connection you did not open, or to run code through a recording, a presets
file or a message is in scope.
