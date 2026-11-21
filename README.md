<p align="center"><img src="assets/icon.svg" width="96" alt="imessage-mcp"></p>

# imessage-mcp

An MCP server for Apple Messages in one self-contained Rust binary. It reads
`~/Library/Messages/chat.db` directly and sends through Messages.app, so there is
nothing else to install.

## Install

```sh
cargo install --git https://github.com/santissimoo/imessage-mcp
```

Then add it to your MCP client as a stdio server:

```json
{ "mcpServers": { "imessage": { "command": "imessage-mcp" } } }
```

## Tools

| Tool | What it does |
| --- | --- |
| `list_chats` | Recent chats with their participants |
| `get_chat` | One chat's name, service and participants |
| `get_history` | Messages in a chat, newest first, optionally with attachment metadata |
| `search_messages` | Case-insensitive search across all chats |
| `get_new_messages` | Messages after a cursor, for polling a chat for replies |
| `send_message` | Send an iMessage to a person (`to`) or an existing chat (`chat_id`) |

`send_message` only ever uses the iMessage service. It fails rather than fall
back to SMS, and `dry_run: true` resolves the target without sending. Nothing
here marks messages read, reacts, edits or deletes.

## Permissions

macOS decides these per launching app, not per binary:

- **Reading** needs Full Disk Access for the app that starts the server (your
  terminal, editor or agent host): System Settings > Privacy & Security > Full
  Disk Access. Without it every read tool returns an error that names the
  launching process.
- **Sending** needs that app's Automation permission for Messages. macOS asks
  the first time.

## Executor app

`executor-app/` is an [Executor](https://executor.sh) app on top of the binary.
It adds `watchConversation`, `unwatchConversation`, `listWatches`, `pollWatches`
and `watchHealth`: an agent subscribes to a chat with a webhook URL and is woken
when someone replies. Executor apps reach MCP servers over HTTP, so it expects a
local stdio-to-HTTP bridge in front of `imessage-mcp`.

## Development

```sh
cargo test
```

Tests run against a synthetic database built in a temp directory. Set
`IMESSAGE_MCP_DB` to point the server at another database file.

## Credit

The queries, `attributedBody` decoding, date handling and send script are ported
from [imsg](https://github.com/steipete/imsg) by Peter Steinberger (MIT).

## License

MIT
