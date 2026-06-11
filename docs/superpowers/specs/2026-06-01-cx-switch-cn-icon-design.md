# CX-SWITCH-CN Icon Design

## Goal

Replace all inherited `cc-switch` application icons with a new, independent icon system for `CX-SWITCH-CN` while preserving the established blue-and-white brand direction.

## Visual Direction

- Primary color: `#122E8A`
- Secondary colors: `#FFFFFF`, `#DCE8FF`, `#89A9FF`
- Form language: geometric, centered, high-contrast
- Metaphor: a central control node dispatching traffic to multiple endpoints

## Mark Construction

The icon is built from four parts:

1. A rounded-square dark blue base that keeps the mark distinct on Windows and macOS launch surfaces.
2. A large white center node that represents the control hub.
3. Two upper child nodes and two lower child nodes connected by symmetric routes, representing switching and orchestration.
4. A subtle inner blue diamond cut into the center node so the mark stays identifiable at smaller sizes and does not read as a generic network icon.

## Constraints

- Must be visibly different from the original `cc-switch` icon.
- Must remain legible at `32x32` and taskbar sizes.
- Must work as a source for Tauri-generated `png`, `ico`, `icns`, Windows tile icons, Android launcher icons, and iOS app icons.

## Delivery

- Keep a source SVG in the repository for future revisions.
- Generate platform icon assets from that SVG.
- Replace the frontend preview icon used by the About page.
