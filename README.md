# DRIFT ZERO

A standalone 3D drift-driving game prototype written in Rust with Bevy.

## Current prototype
- Third-person chase camera.
- Procedurally assembled mountain touge road and forest environment.
- Custom blockout coupe model with four visible wheels.
- Keyboard driving, steering, handbrake and a basic lateral-slip drift model.
- PBR materials and real-time directional lighting.

## Controls
| Key | Action |
|---|---|
| W | Throttle |
| S | Brake |
| A / D | Steer |
| Space | Handbrake |
| R | Reset car |

## Build locally
Install the stable Rust toolchain, then run:

```powershell
cargo run --release
```

## Windows build
GitHub Actions builds a Windows x64 executable on pushes to `main`. Download the `DRIFT-ZERO-Windows` artifact from the Actions run.

## Roadmap
1. Validate and tune vehicle dynamics (weight transfer, tire slip curves, suspension and collision).
2. Replace the geometric blockout with detailed original car and environment meshes.
3. Add tire smoke, skid marks, engine audio, lighting polish and custom shader effects.
4. Add menu, settings, camera modes and packaged Windows release.

This repository currently contains an early playable prototype, not a finished simulator.