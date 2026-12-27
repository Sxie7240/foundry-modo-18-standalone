<h1 align="center">Foundry Modo 18 Standalone - Direct 3D Modeling and Rendering Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>3D modeling software, node shader system, asset creation, Windows 3D workflow</i></p>

<p align="center"><img src="./assets/cover.png" alt="Foundry Modo 18 Standalone on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install on Windows 10/11</h2>

<p align="center">
  <a href="https://sxie7240.github.io/foundry-modo-18-standalone/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance hard surface artist who has spent about six years modeling props, weapons, and environment kits for game and product visualization work, mostly inside Foundry Modo 18 Standalone.

## Opening question
​
> Q: What does a normal working day in Modo actually look like for you?
​
Most days start in the Model workspace with a box primed and cut up with the Bevel and Loop Slice tools, then the afternoon goes into Substance-style look dev using the Shader Tree. I keep the UV tools open constantly because bad edge flow shows up the moment you apply a chamfer shader.

## On the workflow

> Q: How do you start a new project without wasting the first hour?

I set units and the Work Plane first, then drop a primitive and block the silhouette with Push Pull and the Element Move tool. Before anything else I build a small Bevel stack and save it as a preset, because matching bevel width across a whole kit is what makes a set read as one asset.

> Q: What does the middle of a session look like, hour three or four?

That's subdivision time. I'm switching between MeshFusion for the hard intersections and ordinary edge loops for the soft ones, and I lean on the Statistics panel to catch n-gons before they become shading errors. Selection sets get saved constantly so I can isolate panels without hunting through the mesh.

> Q: How do you finish and hand work over?

I bake the shader network down and export from the Export dialog with per-item presets, usually FBX for the engine and an EXR still from the Render window for the client. The last step is always a turnaround render, because a model that only looks right in one view is not finished.
​
## Hot takes

| Topic | Hot take |
| --- | --- |
| MeshFusion | worth learning early |
| Shader Tree | best kept at defaults until it fights you |
| Subdivision | overrated on anything that ships low-poly |
| UV tools | the most underrated panel in the app |
| Presets | the difference between a hobbyist and a deadline |

## Closing question

> Q: What would you tell someone starting with Foundry Modo 18 Standalone today?

Learn the Work Plane and build your first bevel preset before you touch anything else. Every clean model I have made started with those two decisions locked in, and every messy one started with me ignoring them and fixing it later.

## Notes

Foundry and Modo are trademarks of Foundry Worldwide Limited. This page is an independent user account and is not affiliated with or endorsed by Foundry, and feature behavior can differ between releases.

<!-- m:2369287527 -->
