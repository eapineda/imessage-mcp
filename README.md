<p align="center"><img src="assets/icon.svg" width="96" alt="imessage-mcp"></p>

# imessage-mcp

An MCP server for Apple Messages in one Rust binary. It reads
`~/Library/Messages/chat.db` and sends through Messages.app.

## Install

1. Download the binary or build it: `cargo install --git https://github.com/santissimoo/imessage-mcp`
2. Run `imessage-mcp install`. It serves MCP at `http://127.0.0.1:4321/mcp` at login and prints the bearer token file.
3. Add the binary under System Settings > Privacy & Security > Full Disk Access, then run `imessage-mcp install` again.

For a stdio client, use `{ "command": "imessage-mcp" }` instead. `imessage-mcp uninstall` removes it.

## Tools

`list_chats`, `get_chat`, `get_history`, `search_messages`, `get_new_messages` and
`send_message`. Sending only uses iMessage, never SMS, and `dry_run: true` sends nothing.
`executor-app/` is an [Executor](https://executor.sh) app that adds reply watches on top.

## Credit

Queries, `attributedBody` decoding and the send script are ported from
[imsg](https://github.com/steipete/imsg) by Peter Steinberger (MIT).

## License

MIT
