# zellij-nav-passthrough

A Zellij plugin for seamless Ctrl+hjkl navigation between panes and tabs.

Works alongside [zellij-nav.nvim](https://github.com/swaits/zellij-nav.nvim) - passes navigation keys through to vim/neovim (letting zellij-nav.nvim handle edge detection), while directly handling navigation for all other applications.

## The Problem

With zellij in locked mode (keys pass through to apps), you want:
- **Neovim**: Ctrl+hjkl navigates between vim windows, forwarding to zellij at edges (via zellij-nav.nvim)
- **Everything else**: Ctrl+hjkl navigates between zellij panes/tabs directly

Zellij's mode system can't handle this - you'd need different keybindings active depending on what's running in the focused pane.

## The Solution

This plugin intercepts Ctrl+h/j/k/l globally and:
- If focused pane is running `vim`/`nvim` → forwards the key (zellij-nav.nvim handles it)
- Otherwise → calls `move_focus_or_tab()` directly

All other keys pass through unchanged.

## Installation

### Download from releases

```kdl
// In your zellij config.kdl
plugins {
    nav-passthrough location="https://github.com/jbaldwin/zellij-nav-passthrough/releases/latest/download/zellij-nav-passthrough.wasm"
}

load_plugins {
    nav-passthrough
}
```

### Build from source

```bash
git clone https://github.com/jbaldwin/zellij-nav-passthrough
cd zellij-nav-passthrough
rustup target add wasm32-wasip1
cargo build --release
cp target/wasm32-wasip1/release/zellij-nav-passthrough.wasm ~/.config/zellij/plugins/
```

Then in your `config.kdl`:

```kdl
plugins {
    nav-passthrough location="file:~/.config/zellij/plugins/zellij-nav-passthrough.wasm"
}

load_plugins {
    nav-passthrough
}
```

## Permissions

On first load, grant the requested permissions:
- **ReadApplicationState** - to detect what command is running in focused pane
- **ChangeApplicationState** - to move focus between panes/tabs
- **WriteToStdin** - to forward keys to the focused pane
- **InterceptInput** - to intercept keypresses globally

## Usage with zellij-nav.nvim

This plugin is designed to complement zellij-nav.nvim. Set up neovim with:

```lua
-- lazy.nvim
{
    "swaits/zellij-nav.nvim",
    lazy = true,
    event = "VeryLazy",
    keys = {
        { "<c-h>", "<cmd>ZellijNavigateLeft<cr>", { silent = true, desc = "navigate left" } },
        { "<c-j>", "<cmd>ZellijNavigateDown<cr>", { silent = true, desc = "navigate down" } },
        { "<c-k>", "<cmd>ZellijNavigateUp<cr>", { silent = true, desc = "navigate up" } },
        { "<c-l>", "<cmd>ZellijNavigateRight<cr>", { silent = true, desc = "navigate right" } },
    },
    opts = {},
}
```

## License

MIT
