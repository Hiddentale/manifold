# Manifold

A from-scratch voxel engine built with **Rust** and **Vulkan**.

![Terrain preview](docs/images/preview.png)
![Terrain preview](docs/images/preview2.png)
![Terrain preview](docs/images/preview3.png)

## Features

**Rendering**

**Terrain generation**

**World**

## Architecture

```
crates/
  game/                 Game launcher
    src/
  client/
    src/
      app/              Client side application
      render/
        graphical_core/ Vulkan renderer, pipelines, GPU pools, command recording
        shaders/        GLSL mesh/task/vertex/fragment/compute shaders (SPIR-V)
      session/  
  server/             Server architecture
    src/
      storage/          Region files, world metadata, disk caching
  shared/             Player collision, server protocol, blocks, chunks
    src/

```

## Build

Requires the [Vulkan SDK](https://vulkan.lunarg.com/) and `glslc` on PATH.

```
cargo run --release
```

## Controls

| Key | Action |
|-----|--------|
| WASD | Move |
| Right Click | Place debug block |
| Mouse | Look |
| Space | Jump |
| Left Ctrl/ Double tap W | Sprint |
| Shift | Sneak |
| F | Toggle fly mode |
| Double tap Space | Fly |
| Space / Shift | Fly up / down |
| Esc | Exit to main menu |
