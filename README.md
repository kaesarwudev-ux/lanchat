# LocalFirst LanBasedChat

a decentralized chat app that runs entirely on your local network. no servers, no cloud, no internet needed. every copy of the app is both a client and a server.

## what it does

- discover other users on your LAN automatically
- create rooms with invite codes
- send direct messages
- message history is encrypted and stored locally
- works offline, syncs when peers reconnect

## requirements

- [Rust](https://rustup.rs/) (stable)
- that's it. no database server, no node.js, nothing else

## running it

```bash
cargo run
```

first time it runs, you'll get a setup screen where you pick a username, display name, and color.

## controls

| key | action |
|-----|--------|
| `Tab` | cycle through panels |
| `↑↓` | navigate lists / scroll messages |
| `←→` | switch between sidebar, chat, users |
| `Enter` | select / send message |
| `Esc` | go back / close popup |
| `Ctrl+K` | command palette |
| `Ctrl+C` | quit |

## commands

type `/` in the input box to see available commands. some highlights:

- `/create <name>` — make a new room
- `/join <code>` — join a room with an invite code
- `/dm <user>` — start a DM
- `/settings` — edit your profile
- `/help` — list all commands

## how discovery works

the app broadcasts its presence over UDP every 3 seconds on port 24890. when it sees another copy of itself, it connects via TCP. messages are sent directly peer-to-peer.

## architecture

```
src/
  app/          main app loop and event handling
  core/         types, protocol, events, sync engine
  network/      tcp + udp networking
  database/     sqlite queries and schema
  ui/           terminal UI (ratatui)
  security/     encryption and identity
  config/       app settings and themes
  rooms/        room management
  dms/          direct messages
  users/        profiles and presence
  storage/      message types and encryption
  sync/         synchronization logic
  commands/     slash command parser
  discovery/    LAN discovery constants
  files/        file transfer (WIP)
  utils/        misc helpers
```

## building

```bash
cargo build --release
```

the binary will be in `target/release/lanchat`.

## license

mit
