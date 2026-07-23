# website

Personal portfolio site. Leptos (CSR) + Rust, compiled to WASM, built with Trunk.

## Stack

- Rust / Leptos
- Trunk for build/dev-server
- Plain CSS per component under `styles/`

## Structure

```
src/
  main.rs            entry point, mounts App
  app.rs              root component, section layout, scroll-spy wiring
  effects.rs          typewriter effect, IntersectionObserver-based nav highlighting
  components/         one file per page section (nav, hero, about, projects, reading, sport, links, footer)
styles/
  main.css             imports every other stylesheet
  base.css              reset, global keyframes, shared section/eyebrow classes
  <component>.css       styles scoped to that component
index.html              Trunk entry point, font links
```

## Commands

```bash
trunk serve     # dev server with hot reload
trunk build     # production build to dist/
```

## Notes

- No inline styles in components - all styling lives in `styles/`.
- Nav active-section highlighting uses two IntersectionObservers: one for the mid-viewport band, one sentinel at the page bottom so the last section can still activate.
- Icons are Google Material Symbols, loaded via CDN, not self-hosted.
