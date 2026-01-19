# Spotify Widget [![Status](https://img.shields.io/badge/status-active-success.svg)](https://github.com/SWORD-SAINT69/Ritsu)

A beautiful desktop widget that displays your current Spotify playback status, built with Tauri and React.

<p align="center">
  <img src="src-tauri/icons/Artboard 1.png" alt="Spotify Widget Logo" width="200" height="200">
</p>

<p align="center">
  <img src="docs/screenshot.png" alt="App Screenshot" width="300">
</p>

<div align="center">

| Dark Mode | Light Mode |
| --- | --- |
| ![Dark Mode Screenshot](docs/screenshot-dark.png) | ![Light Mode Screenshot](docs/screenshot-light.png) |

</div>

## Features

- Real-time display of currently playing Spotify track
- Shows song title, artist, and album art
- Minimal and elegant design
- Always stays on top of other windows
- Transparent background for seamless integration

## Prerequisites

- [Node.js](https://nodejs.org/) (v16 or higher)
- [Rust](https://www.rust-lang.org/) (latest stable)
- [Git](https://git-scm.com/) for version control
- npm or yarn

### GitHub Quick Setup

[![Open in GitHub Codespaces](https://github.com/codespaces/badge.svg)](https://codespaces.new/SWORD-SAINT69/Ritsu) <!-- Add this badge after creating the repo -->

[![Use this template](https://img.shields.io/badge/-Use%20this%20template-brightgreen)](https://github.com/SWORD-SAINT69/Ritsu/generate)

## Installation

### Direct Clone

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd Ritsu
   ```

### GitHub CLI Method

Alternatively, you can use GitHub CLI:

```bash
gh repo clone SWORD-SAINT69/Ritsu
cd ritsu
```

### As a Template

You can also use this repository as a template by clicking the "Use this template" button above.

2. Install JavaScript dependencies:
   ```bash
   npm install
   ```

3. Install Rust dependencies:
   ```bash
   cd src-tauri
   cargo build
   cd ..
   ```

## Development

To run the application in development mode:

```bash
npm run dev
```

This will start the Vite development server and launch the Tauri application.

## Building

To build the application for production:

```bash
npm run build
```

To create distributable packages:

```bash
cd src-tauri
cargo tauri build
```

This will generate platform-specific installers in the `src-tauri/target/release/bundle/` directory.

## Customization

The application uses a custom icon based on your design. To update the icon:

1. Replace `src-tauri/icons/Artboard 1.png` with your new icon
2. Regenerate the icons using:
   ```bash
   npx tauri icon "src-tauri/icons/Artboard 1.png"
   ```
3. Rebuild the application

## Architecture

- **Frontend**: React with TypeScript and Vite
- **Backend**: Rust with Tauri framework
- **UI**: Tailwind CSS for styling
- **Platform**: Cross-platform desktop application

## Configuration

The application window settings are configured in `src-tauri/tauri.conf.json`:

- Window size: 320x320 pixels
- Transparent background: Enabled
- Always on top: Enabled
- Decorations: Disabled (borderless window)

## Contributing

We welcome contributions from the community! Here's how you can contribute:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Add tests if applicable
5. Ensure the project builds and runs correctly
6. Commit your changes (`git commit -m 'Add some amazing feature'`)
7. Push to the branch (`git push origin feature/amazing-feature`)
8. Open a Pull Request

### Repository Structure

```
Ritsu/
├── src/                    # Frontend source code (React/TypeScript)
├── src-tauri/             # Backend source code (Rust)
│   ├── src/
│   ├── icons/             # App icons (including Artboard 1.png)
│   └── tauri.conf.json    # Tauri configuration
├── public/                # Static assets
├── docs/                  # Documentation and screenshots
├── README.md              # This file
├── package.json           # Node.js dependencies
└── Cargo.toml             # Rust dependencies
```

### Development Workflow

1. Create an issue for major changes
2. Fork the repository and create a feature branch
3. Follow the existing code style
4. Test your changes thoroughly
5. Update documentation if needed
6. Submit a pull request with a clear description

Please make sure to follow our code of conduct.

## License

This project is licensed under the MIT License - see the [LICENSE](./LICENSE) file for details.

[![License](https://img.shields.io/github/license/SWORD-SAINT69/Ritsu.svg)](./LICENSE)

The MIT License is a permissive open-source license that allows for commercial use, modification, distribution, and private use.

## Acknowledgments

- Built with [Tauri](https://tauri.app/) - Secure, native, and lightweight desktop apps
- Uses [React](https://react.dev/) - A JavaScript library for building user interfaces
- Icons generated with [Tauri CLI](https://github.com/tauri-apps/tauri-cli)
- Developed with ❤️ using [GitHub](https://github.com/)

## GitHub Integration

This project is designed for seamless GitHub integration:

- Issues: Track bugs and feature requests
- Pull Requests: Collaborate on code changes
- Actions: CI/CD workflows (to be configured)
- Releases: Automated release builds

## Screenshots

To add screenshots to the project:

1. Create the following images in the `docs/` folder:
   - `screenshot.png` - Main screenshot for README
   - `screenshot-dark.png` - Dark mode view
   - `screenshot-light.png` - Light mode view
2. Images should be in PNG or JPG format
3. Recommended resolution is 800x600 pixels

## Support

If you encounter any issues, please file a [GitHub Issue](../../issues).