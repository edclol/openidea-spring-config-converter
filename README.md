# Spring Config Converter (OpenIDEA Plugin)

Convert Spring Boot configurations between three formats—YAML, Properties, and ENV—while adhering to "Relaxed Binding" rules. This implementation is inspired by the `SpringYamlToEnvConverter` plugin for IntelliJ IDEA.

## Features

- Select configuration text → Right-click menu "Spring Config Converter" → In-place replacement (supports undo).
- Converts the entire document if no text is selected.
- Right-click on a file or an editor tab → Generates a file in the target format within the same directory.
- Automatically detects the source format based on the file extension; skips conversion if the source and target formats are the same.
- Keyboard shortcuts: `Alt+Shift+Y` / `Alt+Shift+P` / `Alt+Shift+E`.

## Build and Artifacts

GitHub Actions automatically builds standard artifacts (`.oiplugin`) in a Linux environment:

- Builds and uploads artifacts for every push or pull request.
- Creates a GitHub Release when a `v*` tag is pushed.

Local Build:

```bash
cargo build --release --target wasm32-wasip2
mkdir -p dist
cp target/wasm32-wasip2/release/openidea_plugin_spring_config_converter.wasm dist/plugin.wasm
openidea-plugin build   # Official CLI (requires Linux/WSL) to build and validate
```

Compiled artifacts are excluded from version control (see `.gitignore`). 

## Installation

- **Marketplace**: Go to Settings → Plugins → Available; search for `Spring Config Converter` (available after publication).
- **Local**: Download the `.oiplugin` file from the Releases section and select "Install Plugin from Disk."
- **Development**: Run `openidea-plugin link` in the source code directory, then reload the IDE.


## Conversion Rules

- **ENV Keys**: Converted to uppercase, with `.` replaced by `_` and `-` removed (following Spring Boot's standard mapping); list indices are represented as `_0_`.
- **Properties Keys**: Lowercase with dot notation; list indices are represented as `key[0]`. Keys and values ​​are escaped according to Java Properties standards (handling line breaks, backslashes, etc.).
- **Sequential numeric keys** are automatically restored as lists; flat numeric or boolean values ​​are restored as native YAML scalars.
- **Full-file conversion** will not overwrite existing target files, preventing the loss of configurations that are maintained independently.