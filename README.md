# Facebook Messenger Desktop (Tauri)

A native desktop client for Facebook Messenger built with Tauri 2. This application wraps messenger.com in a native window with enhanced desktop integration features.

## ⚠️ Legal Notice & Disclaimer

**This is an unofficial, third-party application that is NOT affiliated with, endorsed by, or sponsored by Meta Platforms, Inc.**

This application:
- Loads the official Messenger web interface (messenger.com) in a native webview
- Depends entirely on Meta's upstream service availability
- Must comply with Meta's [Terms of Service](https://www.facebook.com/legal/terms) and [Messenger Terms](https://www.facebook.com/legal/messenger_terms)
- Is provided "as is" for personal use only
- May stop working if Meta changes their web interface or blocks embedded contexts

**Users are responsible for:**
- Reviewing and complying with Meta's current Terms of Service
- Understanding that this wrapper may be blocked or restricted at any time
- Using the application responsibly and respecting privacy/security policies

By using this application, you acknowledge these limitations and agree to use it at your own risk.

## Features

✨ **Native Desktop Experience**
- Full Messenger web interface in a native window
- System tray integration with quick access menu
- Native notifications for new messages
- Keyboard shortcuts:
  - `Cmd/Ctrl+R` - Reload
  - `Cmd/Ctrl+Shift+I` - Toggle DevTools
- Application menu with Reload, DevTools, and Reset Session options

🔒 **Privacy & Security**
- Isolated session storage
- Restricted content security policy
- Session reset via tray menu or app menu
- No tracking beyond what Messenger web provides

🚀 **Quality of Life**
- Clean, distraction-free Messenger interface
- Custom user agent to avoid "unsupported browser" warnings
- Auto-start on system boot (optional)
- macOS dock and Windows taskbar integration

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (v18 or later)
- [pnpm](https://pnpm.io/) (or npm/yarn)
- [Rust](https://www.rust-lang.org/) (for Tauri)

### Development

1. Install dependencies:
```bash
pnpm install
```

2. Run in development mode:
```bash
pnpm tauri dev
```

### Building

Build the application for your platform:

```bash
pnpm tauri build
```

This will create platform-specific installers in `src-tauri/target/release/bundle/`.

## Usage

- **System Tray**: Click the tray icon to show/hide the window, reset your session, or quit
- **Application Menu**: Access View menu for Reload, DevTools, and Reset Session
- **Keyboard Shortcuts**: Use Cmd+R to reload, Cmd+Shift+I for DevTools

## Troubleshooting

**Can't log in / Blank screen:**
- Make sure you have an active internet connection
- Try resetting your session from the tray menu or app menu
- Check the DevTools console (Cmd+Shift+I) for errors

**App won't start:**
- Rebuild the application: `pnpm tauri build`
- Check that all dependencies are installed: `pnpm install`

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## Prerequisites

- [Node.js](https://nodejs.org/) v18+ (with pnpm)
- [Rust](https://www.rust-lang.org/tools/install) (latest stable)
- macOS or Windows development environment

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd messenger
```

2. Install dependencies:
```bash
pnpm install
```

3. Run in development mode:
```bash
pnpm tauri dev
```

4. Build for production:
```bash
pnpm tauri build
```

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Cmd+R` / `Ctrl+R` | Reload page |
| `Cmd+[` / `Ctrl+[` | Navigate back |
| `Cmd+]` / `Ctrl+]` | Navigate forward |
| `Cmd+Shift+I` / `Ctrl+Shift+I` | Open DevTools |
| `Cmd+W` / `Ctrl+W` | Close window |

## Features Roadmap

### Implemented ✅
- [x] Custom window chrome and controls
- [x] System tray integration
- [x] Online/offline detection
- [x] Keyboard shortcuts
- [x] Session reset
- [x] Custom user agent
- [x] Security policy (CSP)

### Planned 🚧
- [ ] Badge count from unread messages
- [ ] Multi-account support
- [ ] Enhanced notification bridging
- [ ] Deep link support (messenger://)
- [ ] Auto-updater
- [ ] Custom themes

## Troubleshooting

### "Unsupported Browser" Warning
The app uses a modern user agent. If you still see warnings, try:
1. Clear session via the Reset Session button
2. Reload the page

### Notifications Not Working
1. Check system notification permissions
2. Grant permissions when prompted
3. Restart the application

### Can't Login / Stuck on Login Page
Meta may occasionally require additional verification:
1. Complete any CAPTCHA or verification
2. If blocked, try resetting your session
3. Consider opening messenger.com in your default browser first to verify your account

## Development

### Project Structure
```
messenger/
├── src/                    # Frontend (TypeScript/HTML/CSS)
│   ├── main.ts            # App initialization & logic
│   ├── styles.css         # UI styling
│   └── assets/            # Static assets
├── src-tauri/             # Backend (Rust)
│   ├── src/
│   │   ├── lib.rs         # Main Tauri app logic
│   │   └── main.rs        # Entry point
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
└── index.html             # App shell
```

### Tech Stack
- **Frontend**: TypeScript, Vite, HTML/CSS
- **Backend**: Rust, Tauri 2
- **Plugins**: notification, global-shortcut, autostart, clipboard-manager

## Contributing

Contributions are welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## License

This project is provided as-is for personal use. It is not affiliated with Meta Platforms, Inc.

## Acknowledgments

- Built with [Tauri](https://tauri.app/)
- Messenger web interface by Meta Platforms, Inc.
