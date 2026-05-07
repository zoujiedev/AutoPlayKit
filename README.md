# AutoPlayKit

AutoPlayKit is a Rust SDK skeleton for game automation workflows. The project currently focuses on reusable boundaries for window context, coordinate normalization, perception, action execution, scene navigation, task execution, trace recording, and game adapters.

## Workspace

- `crates/autoplaykit-core`: shared SDK contracts and data models.
- `crates/autoplaykit-windows`: Windows provider placeholders for window discovery, capture, and input.
- `crates/autoplaykit-vision-opencv`: OpenCV perception placeholder.
- `crates/autoplaykit-cli`: CLI entry point for future inspection, capture, and task execution commands.
- `docs`: product, architecture, detailed design, API, testing, and project plan documents.

## Validation

```powershell
cargo fmt --all -- --check
cargo test --workspace
```

On Windows MSVC targets, `cargo test --workspace` requires Visual Studio Build Tools with the C++ toolchain so `link.exe` is available.
