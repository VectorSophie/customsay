## Creating Your Own Custom Version

Want to create your own version with a different character? You can easily convert any GIF into a custom CLI tool!

### Quick Start

1. **Clone this repository:**
   ```sh
   git clone https://github.com/VectorSophie/yisangsay-independent.git customsay
   cd customsay
   ```

2. **Place your GIF in the project root** (e.g., `mygif.gif`)

3. **Run the setup script:**

   **Linux/macOS:**
   ```sh
   chmod +x setup.sh
   ./setup.sh mygif.gif customsay 64
   ```

   **Windows (PowerShell):**
   ```powershell
   .\setup.ps1 mygif.gif customsay 64
   ```

   Parameters:
   - `mygif.gif` - Path to your GIF file
   - `customsay` - Name for your CLI tool (optional, default: customsay)
   - `64` - ASCII art width in characters (optional, default: 64)

4. **Test and build:**
   ```sh
   cargo run -- animate "Hello World"
   cargo build --release
   cargo install --path .
   ```

5. **Use your custom tool:**
   ```sh
   customsay animate "Your message here"
   ```

### Prerequisites

**Required for building and running:**
- **Rust & Cargo** - For compiling the tool
  - Windows: `choco install rustup.install` or download from https://rustup.rs/
  - macOS: `brew install rustup` or `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
  - Linux: `sudo apt install rustup` or `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
  - After installing rustup, run: `rustup default stable`

**Required for the setup script:**
- **ImageMagick** - For extracting GIF frames
  - Windows: `choco install imagemagick`
  - macOS: `brew install imagemagick`
  - Linux: `sudo apt install imagemagick`

- **ASCII Converter** - One of the following:
  - `jp2a` (recommended for Linux): `sudo apt install jp2a`
  - `ascii-image-converter` (cross-platform): `go install github.com/TheZoraiz/ascii-image-converter@latest`

### What the Setup Script Does

1. Extracts all frames from your GIF
2. Converts each frame to ASCII art
3. Saves them as `frames/frame_NNN.txt`, which `build.rs` compiles into the binary
4. Updates `Cargo.toml` with your tool name
5. Updates CLI configuration

### Tips for Best Results

- **ASCII Width:**
  - Small/compact: 40-50 characters
  - Medium (default): 64 characters
  - Large/detailed: 80-100 characters

- **GIF Quality:**
  - Simple, high-contrast GIFs work best
  - Avoid very detailed or noisy GIFs
  - Test different widths to find the best look

- **Frame Timing:**
  - Edit `src/frames.rs` after generation to adjust timing
  - Default: 100ms per frame
  - Fast: 50-75ms, Slow: 150-200ms

**Without the setup script:** a fresh clone builds as-is. When `frames/` does
not exist, `build.rs` compiles in the placeholder frames from `frames.default/`
(a small original robot) instead. Once `frames/` exists, its frames are used.
If you create `frames/` by hand rather than with the setup script, run
`touch build.rs` (or `cargo clean`) once so cargo notices it.

For manual setup and advanced customization, see [Custom.md](Custom.md)

## Presets

A preset is a named frame set with its display defaults. `custom` (the frames
compiled in by the setup script) is the default, so commands without
`--preset` behave as before.

```sh
customsay presets                       # list presets and whether they are available
customsay --preset yisang say "Hello"   # use a preset
customsay --frames ./frames animate     # load frame_NNN.txt files at runtime, no rebuild
```

Imported presets are read from `$CUSTOMSAY_PRESETS_DIR/<name>/`, falling back to
`$XDG_DATA_HOME/customsay/presets/<name>/`, `~/.local/share/customsay/presets/<name>/`
or `%APPDATA%\customsay\presets\<name>\`. Frames are `frame_NNN.txt` files;
`frame_000.txt` is skipped when later frames exist, as in the setup script.

The `yisang` preset does not ship any art: Yi Sang is a Limbus Company
character (Project Moon). To use it, copy `frames/frame_*.txt` from a
[yisangsay](https://github.com/VectorSophie/yisangsay-independent) checkout
into the `yisang` presets directory. customsay prints the expected path if the
frames are missing.

## Usage

```
Usage: customsay [OPTIONS] <COMMAND>

Commands:
  say      Display your character saying the provided text
  animate  Display an animated version of your character
  presets  List available presets and whether their frames are available
  help     Print this message or the help of the given subcommand(s)

Options:
      --preset <NAME>  Character preset to use (see `presets`); default: the frames built in by setup.sh
      --frames <DIR>   Load frame_NNN.txt files from DIR at runtime instead of a preset
  -h, --help           Print help
  -V, --version        Print version
```
