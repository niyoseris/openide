# OpenIDE

**AI-Powered IDE with Self-Modification & Real-Time Collaboration**

A next-generation IDE built with Rust and Tauri that features AI agents, real-time project building, file editing, console/terminal, and self-modification capabilities.

---

## ✨ Features

### 🤖 Multi-Provider AI Agent Support
- **OpenAI** (GPT-4, GPT-4o, GPT-3.5)
- **Anthropic** (Claude 3.5 Sonnet, Haiku)
- **Google Gemini** (Gemini Pro, 2.0 Flash)
- **Ollama** (Local models: Llama 3.1, Mistral, CodeLlama, DeepSeek)
- **Custom Endpoints** (Together AI, Groq, Fireworks, OpenRouter, DeepInfra)

### 🏗️ Project Building Workflow
- **Phase-based pipeline**: Setup → Describe → Q&A → Plan → Build → Run → Edit
- **Real-time build progress** with live terminal output
- **Auto-fix errors** with AI agent assistance
- **Project analysis** and intelligent run command detection

### 📝 Advanced File Editor
- **Click-to-open** files from the sidebar tree
- **Syntax-aware editing** with tab support
- **Save with Ctrl+S / Cmd+S**
- **Light/Dark theme** with proper contrast
- **Binary file filtering** (images, archives, etc.)

### 🖥️ Resizable UI Panels
- **Resizable sidebar** (140px–400px) with phase tracker and file tree
- **Resizable bottom panel** (80px–60vh) with Console & Terminal tabs
- **Drag-to-resize** with visual feedback
- **Console logging** with timestamps and color-coded output
- **Interactive terminal** with command history (arrow keys)

### 🔄 Edit Mode for Existing Projects
- **Open existing projects** with intelligent analysis
- **Chat-based editing**: "Fix this error", "Add feature X", "Debug this"
- **Agent directives**: `FILE:`, `CMD:`, `READ:` for automated operations
- **Follow-up reads** with recursion limits and context preservation
- **Auto-run** after fixes applied

### 🎨 Modern UI/UX
- **Tauri-based desktop app** (cross-platform)
- **Dark/Light theme** toggle
- **Responsive design** with proper layout
- **Status bar** with model info
- **Keyboard shortcuts** (Escape to close modals, etc.)

---

## 🚀 Quick Start

### Prerequisites
- **Rust** 1.70+ (for building from source)
- **Node.js** 18+ (optional, for some tools)
- **API keys** for AI providers (see configuration)

### Installation

#### Option 1: Download Binary (Recommended)
```bash
# Download latest release for your platform
# macOS, Linux, Windows binaries available
./openide-gui  # or openide-gui.exe on Windows
```

#### Option 2: Build from Source
```bash
git clone https://github.com/niyoseris/openide.git
cd openide

# Build the GUI app
cargo tauri build

# Or run in development mode
cargo tauri dev
```

### First Run

1. **Launch the app** - `cargo tauri dev` or run the binary
2. **Configure AI provider** - Select provider and enter API key
3. **Create a new project** - Describe what you want to build
4. **Let the AI build it** - Watch the agent create your project step by step
5. **Run and edit** - Use the built-in terminal and file editor

---

## 📖 Usage Guide

### Creating a New Project

1. **Setup Phase**: Configure your AI provider (OpenAI, Anthropic, etc.)
2. **Describe Phase**: Tell the AI what you want to build
   ```
   "Build a REST API with Express.js that manages a todo list with user authentication"
   ```
3. **Q&A Phase**: Answer the AI's clarification questions
4. **Plan Phase**: Review and approve the build plan
5. **Build Phase**: Watch the agent create files and install dependencies
6. **Run Phase**: Test your application with the built-in terminal
7. **Edit Phase**: Make changes, fix bugs, add features

### Opening Existing Projects

1. Click **"Open Existing Project"** in the describe phase
2. Select your project folder
3. The AI analyzes your codebase
4. Use chat commands:
   - `"Fix the error in routes.py"`
   - `"Add user authentication"`
   - `"Why is the server crashing?"`
   - `"Optimize this function"`

### Console & Terminal

- **Toggle Console**: Click the ◨ button in the header
- **Console Tab**: Shows real-time app activity, errors, and file operations
- **Terminal Tab**: Interactive terminal with command history
- **Resize Panels**: Drag edges to resize sidebar and bottom panel

### File Editor

- **Open Files**: Click any file in the sidebar tree
- **Edit**: Make changes in the modal editor
- **Save**: Ctrl+S / Cmd+S or click Save button
- **Close**: Escape key or Close button

---

## ⚙️ Configuration

### AI Provider Setup

The app supports multiple AI providers. Configure in the setup phase:

#### OpenAI
- **API URL**: `https://api.openai.com/v1/chat/completions`
- **Models**: `gpt-4o`, `gpt-4`, `gpt-3.5-turbo`
- **API Key**: Get from [platform.openai.com](https://platform.openai.com)

#### Anthropic Claude
- **API URL**: `https://api.anthropic.com/v1/messages`
- **Models**: `claude-3-5-sonnet-latest`, `claude-3-haiku-latest`
- **API Key**: Get from [console.anthropic.com](https://console.anthropic.com)

#### Google Gemini
- **API URL**: `https://generativelanguage.googleapis.com/v1beta/models`
- **Models**: `gemini-2.0-flash`, `gemini-1.5-pro`
- **API Key**: Get from [aistudio.google.com](https://aistudio.google.com)

#### Ollama (Local)
- **API URL**: `http://localhost:11434/api/chat`
- **Models**: `llama3.2`, `codellama`, `mistral`, `deepseek-coder`
- **Setup**: Install Ollama from [ollama.ai](https://ollama.ai)

#### Custom Endpoints
- **Together AI**: `https://api.together.xyz/v1/chat/completions`
- **Groq**: `https://api.groq.com/openai/v1/chat/completions`
- **OpenRouter**: `https://openrouter.ai/api/v1/chat/completions`

### Settings

Access settings via the ⚙️ button in the header:
- **API Configuration**: Change provider, URL, key, model
- **Appearance**: Toggle dark/light theme
- **Preferences**: Language, output format

---

## 🏗️ Architecture

```
openide/
├── src-tauri/              # Tauri Rust backend
│   ├── src/
│   │   ├── commands.rs      # Tauri commands (file ops, terminal)
│   │   └── main.rs         # Main application entry
│   └── Cargo.toml          # Rust dependencies
├── ui/                     # Frontend UI
│   ├── index.html          # Main HTML structure
│   ├── styles.css          # CSS with dark/light themes
│   └── app.js              # JavaScript application logic
├── crates/                 # Rust crates (modular architecture)
│   ├── openide-core/       # Core types and configuration
│   ├── openide-agent/      # AI agent implementations
│   ├── openide-memory/     # Memory and context system
│   ├── openide-mcp/        # Model Context Protocol server
│   ├── openide-selfmod/    # Self-modification engine
│   ├── openide-tools/      # Built-in tools (file, shell, web)
│   └── openide-lsp/        # Language Server Protocol client
└── README.md               # This file
```

### Key Components

- **Tauri Commands**: Bridge between frontend and Rust backend
- **AI Agent**: Handles chat, code generation, and project building
- **File Operations**: Read, write, list files via backend commands
- **Terminal**: Interactive shell with command execution
- **Memory System**: Persistent context across sessions
- **MCP Protocol**: Extensible tool and resource system

---

## 🎯 Development

### Prerequisites
- Rust 1.70+
- Node.js 18+ (for UI development)
- Tauri CLI: `cargo install tauri-cli`

### Running in Development
```bash
# Clone and navigate
git clone https://github.com/niyoseris/openide.git
cd openide

# Install dependencies
cargo install tauri-cli
npm install  # in ui/ directory if needed

# Run in development mode
cargo tauri dev

# Build for production
cargo tauri build
```

### Project Structure
- **Frontend**: `ui/` - HTML/CSS/JS with vanilla JS
- **Backend**: `src-tauri/` - Rust with Tauri framework
- **Commands**: Backend functions exposed to frontend
- **State Management**: JavaScript with localStorage for persistence

### Adding New Features
1. Add Tauri commands in `src-tauri/src/commands.rs`
2. Update frontend UI in `ui/app.js` and `ui/styles.css`
3. Test with `cargo tauri dev`
4. Build and test with `cargo tauri build`

---

## 🤝 Contributing

We welcome contributions! Here's how to get started:

1. **Fork the repository**
2. **Create a feature branch**: `git checkout -b feature/your-feature`
3. **Make your changes**:
   - Add new features via Tauri commands
   - Update UI components
   - Add tests if applicable
4. **Test thoroughly**: `cargo tauri dev`
5. **Commit changes**: `git commit -m 'Add your feature'`
6. **Push to fork**: `git push origin feature/your-feature`
7. **Open a Pull Request**

### Code Style
- **Rust**: Use `cargo fmt` and `cargo clippy`
- **JavaScript**: Standard style with clear comments
- **CSS**: Organized with CSS variables for theming

---

## 📋 Roadmap

### Near Term (v0.3)
- [ ] **Git Integration**: Commit, push, branch management
- [ ] **Plugin System**: Extension marketplace
- [ ] **Multi-language Support**: i18n for UI
- [ ] **Performance**: Faster file operations and indexing

### Medium Term (v0.4)
- [ ] **Collaborative Editing**: Real-time collaboration
- [ ] **Debugging**: Built-in debugger integration
- [ ] **Database Tools**: SQL editor and query builder
- [ ] **Deployment**: One-click deploy to various platforms

### Long Term (v1.0)
- [ ] **Advanced AI**: Code refactoring, optimization suggestions
- [ ] **Voice Commands**: Speech-to-text for hands-free coding
- [ ] **Mobile App**: iOS/Android companion app
- [ ] **Cloud Sync**: Project synchronization across devices

---

## 📄 License

This project is licensed under the **MIT License** - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- **Tauri** - For the amazing cross-platform app framework
- **Rust Community** - For excellent tooling and libraries
- **AI Providers** - OpenAI, Anthropic, Google, Ollama for powerful AI capabilities
- **Open Source Community** - For inspiration and feedback

---

## 📞 Support

- **Issues**: [GitHub Issues](https://github.com/niyoseris/openide/issues)
- **Discussions**: [GitHub Discussions](https://github.com/niyoseris/openide/discussions)
- **Documentation**: [Wiki](https://github.com/niyoseris/openide/wiki)

---

**Built with ❤️ by [Niyoseris](https://github.com/niyoseris)**

---

*OpenIDE - Where AI meets IDE*
