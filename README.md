<h1 align="center">World Creator - Procedural Terrain Generation Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ea580c?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>World Creator - terrain generator, procedural landscapes, heightmap export, level design</i></p>

<p align="center"><img src="./assets/cover.png" alt="World Creator on Windows, reference page banner" width="100%"></p>

<h2 align="center">Download for Windows 10/11</h2>

<p align="center">
  <a href="https://blacksystems317.github.io/world-creator/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About World Creator

World Creator is a terrain and landscape generation tool by BiteTheBytes for worldbuilders and level designers. It combines procedural layering, erosion simulation, and sculpting to produce landscapes that export to game engines as heightmaps and meshes.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | 2 GB VRAM, DirectX 11 | 6 GB VRAM, DirectX 12 |
| Storage | 5 GB free space | SSD with 20 GB free |
| GPU compute | OpenCL 1.2 support | OpenCL 2.0 with modern drivers |

## Recipes

### Recipe N: 1: Build a mountain range from procedural layers

Start a new terrain and stack filters to shape a believable ridge line.
​
1. Choose File > New Terrain and set the terrain resolution to 2048.
2. Open the Layers panel and add a Mountains layer, then raise the ridge count.
3. Add an Erosion layer beneath it and set the simulation strength to a moderate value.
4. Press the Rebuild button and inspect the result in the 3D viewport.

**Gotcha:** Raising filter resolution above 4096 on the minimum GPU can stall the rebuild for several minutes.

### Recipe 2: Erode a sculpted heightmap for natural drainage

Apply hydraulic erosion so hand-sculpted slopes develop channels and sediment.

1. Load your heightmap through File > Import Heightmap and select the image file.
2. Insert a Hydraulic Erosion filter after the imported layer.
3. Set iteration count and sediment amount, then run the simulation.
4. Switch to the Erosion view mode to check channel depth before committing.

**Gotcha:** Erosion is destructive to the layer stack below it, so duplicate the imported layer first.

### Recipe 3: Export a heightmap for Unreal Engine
​
Produce a 16-bit heightmap that matches engine import expectations.

1. Open File > Export Heightmap and pick the PNG or RAW format.
2. Select 16-bit depth and confirm the resolution matches your landscape grid.
3. Set the export range so the terrain floor maps to zero and peaks to maximum.
4. Save the file and import it in Unreal as a landscape heightmap.

**Gotcha:** Unreal expects a specific height range in the RAW file, so verify the scale value matches your engine landscape settings.

### Recipe 4: Export terrain as a mesh for Unity

Send rock and cliff geometry to Unity as an OBJ mesh.

1. Open the Export dialog from File > Export Mesh.
2. Choose OBJ and set a decimation level suitable for your target poly count.
3. Enable texture and normal map baking if your material needs UVs.
4. Import the OBJ into Unity and assign your terrain material.

**Gotcha:** Without decimation, high-resolution meshes can exceed Unity's default asset import limits.

### Recipe 5: Blend a color map from procedural materials

Assign surface colors to slope and height zones before export.

1. Open the Materials panel and create a new color layer.
2. Add slope and height masks to confine each color band.
3. Adjust the blend falloff so transitions are gradual, then preview in the viewport.
4. Export the color map alongside your heightmap for use in the engine shader.

**Gotcha:** The color map resolution is set separately from the heightmap, so confirm both match before exporting.

### Recipe 6: Save and reuse a filter preset
​
Capture a working layer stack so it can be applied to new terrains.

1. Select the filters you want in the Layers panel.
2. Right-click the selection and choose Save as Preset.
3. Name the preset and store it in the preset library folder.
4. Load the preset later from the Presets menu on a fresh terrain.

**Gotcha:** Presets store filter parameters but not imported heightmap paths, so reimport those files manually.

## FAQ

### How does World Creator handle terrain resolution versus export size?

Terrain resolution set in the project defines the working grid, while export resolution is chosen separately in the Export dialog. Exporting larger than the project resolution will upsample and soften detail.

### Can I import a heightmap from another tool and keep editing it procedurally?

Yes, use File > Import Heightmap to bring in an image, then treat it as a base layer and stack procedural filters above it. Convert it to an editable layer if you also need manual sculpting.

### What file formats does the mesh export support?

The Export Mesh dialog supports OBJ and several common game engine formats, with optional normal and color map baking. Pick a decimation level to keep poly counts inside engine budgets.
​
### Does World Creator require a GPU for terrain generation?

Most procedural filters run on the CPU, but erosion and some viewport shading use OpenCL acceleration. A GPU with current drivers shortens rebuild times noticeably.

## Notes

World Creator is a product of BiteTheBytes GmbH. Windows, DirectX, Unity, and Unreal Engine are trademarks of their respective owners. Feature sets and export options may change between releases, so check the in-app documentation for your installed version.

<!-- m:cd16fdf49b -->

