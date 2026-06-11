# CX-SWITCH-CN Icon Refresh Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace inherited application icons with an original `CX-SWITCH-CN` blue-and-white icon system and verify that desktop and frontend assets update correctly.

**Architecture:** Keep one version-controlled SVG source of truth in the frontend branding assets, then generate the Tauri icon bundle from that source. Reuse a generated PNG for the frontend About view so the app preview and packaged desktop icon remain aligned.

**Tech Stack:** SVG, Tauri CLI icon generator, Python Pillow/CairoSVG for verification support

---

### Task 1: Create the icon source of truth

**Files:**
- Create: `src/assets/branding/cx-switch-cn-icon.svg`
- Create: `docs/superpowers/specs/2026-06-01-cx-switch-cn-icon-design.md`

- [ ] **Step 1: Write the icon design source**

Create a geometric SVG with a rounded-square dark blue base, center hub node, four satellite nodes, and symmetric route lines.

- [ ] **Step 2: Save the design rationale**

Document the visual metaphor, palette, and constraints in the design spec so future updates do not drift back toward the original `cc-switch` identity.

### Task 2: Generate and replace application icon assets

**Files:**
- Modify: `src/assets/icons/app-icon.png`
- Modify: `src-tauri/icons/*`

- [ ] **Step 1: Generate Tauri icon set from the SVG**

Run: `pnpm tauri icon src/assets/branding/cx-switch-cn-icon.svg`

Expected: regenerated PNG, ICO, ICNS, Windows tile, Android, and iOS icon files under `src-tauri/icons`.

- [ ] **Step 2: Reuse the generated master PNG for the frontend**

Copy the generated `src-tauri/icons/icon.png` to `src/assets/icons/app-icon.png` so the About page matches the packaged app icon.

### Task 3: Verify icon refresh

**Files:**
- Verify: `src/assets/icons/app-icon.png`
- Verify: `src-tauri/icons/icon.ico`
- Verify: `src-tauri/icons/icon.png`

- [ ] **Step 1: Run type verification**

Run: `pnpm run typecheck`

Expected: exit code `0`

- [ ] **Step 2: Confirm icon artifacts exist**

Run: `Get-Item src/assets/icons/app-icon.png, src-tauri/icons/icon.png, src-tauri/icons/icon.ico | Select-Object FullName,Length,LastWriteTime`

Expected: all files exist and have fresh timestamps

- [ ] **Step 3: Launch dev app if needed for visual confirmation**

Run: `pnpm run dev`

Expected: the isolated app launches with the refreshed icon resources
