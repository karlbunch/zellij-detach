# Zellij Detach Plugin

A simple Zellij plugin that allows you to detach from the current session via command line using `zellij pipe detach`.

## Features

- Clean command-line detach without UI popups
- Pipe-based plugin (no visual interface)
- Auto-loads in background when configured
- Works like a built-in Zellij action

## Requirements

- Zellij 0.43.0 or compatible version
- Rust with `wasm32-wasip1` target for building

## Build

```bash
cargo build --release --target wasm32-wasip1
```

## Install

Add the plugin to your Zellij config (typically `~/.config/zellij/config.kdl`):

```kdl
plugins {
    // ... other plugins ...
    detach location="file:/path/to/zellij-detach/target/wasm32-wasip1/release/zellij-detach.wasm"
}

load_plugins {
    "detach"
}
```

Restart Zellij for the config changes to take effect.

## Usage

```bash
zellij pipe detach
```

### Optional: Shell Alias

Add to your `~/.bashrc` or `~/.zshrc`:

```bash
alias detach='zellij pipe detach'
```

Then simply use:
```bash
detach
```

## Use Case

Perfect for SSH workflows where you connect to hosts that auto-launch into a "well known" Zellij session. When done, just `detach` and the session detaches, SSH closes, but the session persists. Next SSH connection resumes right where you left off.

While you can use `Ctrl+O` then `d`, this provides a more convenient command-line approach that integrates better with shell aliases and muscle memory for typing `exit`.
